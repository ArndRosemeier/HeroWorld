//! What heroes bump into: the city's buildings as stacks of boxes (one per
//! run of floors with the same outline, so towers keep their setbacks).
//!
//! Server and client use the same code and the same city, so a predicted
//! hero lands exactly where the server's does.

use glam::{DVec2, DVec3};
use hw_gen::building::BuildingPlan;
use hw_gen::building::BuildingSite;
use hw_gen::city::CityPlan;
use hw_gen::doors::DoorKind;
use hw_gen::geom::Rect;
use hw_gen::urban::footprint::Footprint;
use hw_gen::urban::greenery::Greenery;
use hw_gen::urban::quarter::{DetailId, Quarter, UnitKind, PIECE_ROADS};
use hw_gen::urban::underground::Underground;
use hw_gen::urban::world::{TownWorld, WATER_LEVEL};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock, RwLock, Weak};

/// Ground grid cell for lookups (m).
const CELL: f64 = 32.0;
/// A town's solids are loaded in square tiles of this side (m), where
/// something comes near, and forgotten when nothing has for a while.
const TILE: f64 = 128.0;
/// How many tiles stay loaded (about four square kilometres).
pub const KEEP_TILES: usize = 256;

/// Names a collider: a town building by its [`DetailId`], a town prop by its
/// id with [`PROP_BIT`], a side street's bridge with [`BRIDGE_BIT`], and
/// everything else (fixed colliders) by [`FIXED`] and its number.
pub type ColliderId = u64;
/// Set in the ids of props' colliders.
pub const PROP_BIT: u64 = 1 << 31;
/// Set in the ids of bridge decks of side streets and district roads.
pub const BRIDGE_BIT: u64 = 1 << 30;
/// The ids of the bridges' parapets and piers, one collider a
/// square of [`PARAPET_CELL`]: this, [`BRIDGE_BIT`] and the square's place.
const PARAPETS: u64 = 0xFFFF_FFFD << 32;
/// Edge of a square of parapets that make one collider (m).
const PARAPET_CELL: f64 = 32.0;
/// The ids of fixed colliders: this, plus their number.
pub const FIXED: u64 = 0xFFFF_FFFE << 32;

/// The collider of a town prop.
pub fn prop_collider(prop: DetailId) -> ColliderId {
    prop.0 | PROP_BIT
}
/// A moving solid reaches at most this far from its origin (m).
const MOVER_REACH: f64 = 3.5;

/// One solid box: a rectangle in a building's frame, from `y0` to `y1`.
#[derive(Clone, Debug, PartialEq)]
pub struct Solid {
    pub origin: DVec2,
    pub along: DVec2,
    pub inward: DVec2,
    /// Rectangle in building coordinates (x along, z inward).
    pub min: DVec2,
    pub max: DVec2,
    pub y0: f64,
    pub y1: f64,
}

impl Solid {
    fn to_local(&self, p: DVec2) -> DVec2 {
        let d = p - self.origin;
        DVec2::new(d.dot(self.along), d.dot(self.inward))
    }

    pub fn to_world(&self, l: DVec2) -> DVec2 {
        self.origin + self.along * l.x + self.inward * l.y
    }

    /// Does the segment from `a` to `b` pass through the inside of this box?
    fn crosses(&self, a: DVec3, b: DVec3) -> bool {
        // The heights first: they need no turning into the box's frame, and
        // most boxes near a line (floors, other storeys, low things) are
        // out by them alone.
        let (mut t0, mut t1) = (0.0f64, 1.0f64);
        if !clip(a.y, b.y, self.y0, self.y1, &mut t0, &mut t1) {
            return false;
        }
        let la = self.to_local(DVec2::new(a.x, a.z));
        let lb = self.to_local(DVec2::new(b.x, b.z));
        clip(la.x, lb.x, self.min.x, self.max.x, &mut t0, &mut t1)
            && clip(la.y, lb.y, self.min.y, self.max.y, &mut t0, &mut t1)
    }

    fn corners(&self) -> [DVec2; 4] {
        [
            self.to_world(self.min),
            self.to_world(DVec2::new(self.max.x, self.min.y)),
            self.to_world(self.max),
            self.to_world(DVec2::new(self.min.x, self.max.y)),
        ]
    }
}

/// Narrows `t0..t1`, the part of a segment (0 at its start, 1 at its end)
/// still inside a box, to where it runs strictly between `lo` and `hi`
/// along one axis, on which it goes from `s` to `e`. False once nothing
/// is left.
fn clip(s: f64, e: f64, lo: f64, hi: f64, t0: &mut f64, t1: &mut f64) -> bool {
    let d = e - s;
    if d.abs() < 1e-12 {
        return s > lo && s < hi;
    }
    let (u0, u1) = ((lo - s) / d, (hi - s) / d);
    *t0 = t0.max(u0.min(u1));
    *t1 = t1.min(u0.max(u1));
    *t0 < *t1
}

/// One building for collision: its plan, and its solids made on first use
/// (walls with door gaps, floor slabs, terraces, the roof). Only buildings
/// something comes near ever get built, on the server and every client alike.
#[derive(Debug)]
struct Collider {
    /// The building's plan, made from its site on first use.
    plan: OnceLock<Option<Arc<BuildingPlan>>>,
    site: Option<BuildingSite>,
    base: f64,
    /// Bottom of the plinth under a building on a slope.
    plinth: Option<f64>,
    /// The town's ground, for the stoops at its street doors (a landing
    /// and a flight where a door stands high over the pavement).
    ground: Option<Terrain>,
    stoop: OnceLock<Arc<[Solid]>>,
    lo: DVec2,
    hi: DVec2,
    /// How far `lo` and `hi` lie outside the ground corners, so a roof
    /// that overhangs the site is found.
    margin: f64,
    /// How far `lo` and `hi` lie outside the ground corners in all
    /// (`margin` and the reach of the stairs up to its doors).
    ext: f64,
    solids: OnceLock<Arc<[Solid]>>,
    /// A damaged building's solids instead of the plan's (see
    /// [`crate::destruction`]).
    damage: RwLock<Option<Damaged>>,
    /// Goes up whenever the damage changes, so copies (physics) know to rebuild.
    version: AtomicU64,
    /// Its doors as solids, made on first use.
    doors: OnceLock<Arc<[DoorSolids]>>,
    /// Its solids with its doors as they stand now, and the door version
    /// they were made for (see [`Obstacles::door_version`]).
    with_doors: RwLock<Option<(u64, Arc<[Solid]>)>>,
    /// Its solids with fixed glass but no door leaves (where people may
    /// walk: a closed door opens for them).
    walkable: OnceLock<Arc<[Solid]>>,
}

/// One door of a building as solids.
#[derive(Debug)]
struct DoorSolids {
    key: u32,
    /// The doorway filled (shut), floor to ceiling.
    shut: Solid,
    /// The leaves standing open.
    open: Vec<Solid>,
    /// What stays whatever the door does: glass beside and above it.
    fixed: Vec<Solid>,
}

/// What is left of a damaged building, for collision.
#[derive(Clone, Debug)]
struct Damaged {
    solids: Arc<[Solid]>,
}

/// The solids of one collider: its own, or a damaged building's shared copy.
pub enum SolidSet<'a> {
    Plain(&'a [Solid]),
    Shared(Arc<[Solid]>),
}

impl std::ops::Deref for SolidSet<'_> {
    type Target = [Solid];
    fn deref(&self) -> &[Solid] {
        match self {
            SolidSet::Plain(s) => s,
            SolidSet::Shared(s) => s,
        }
    }
}

/// A set with at least this many solids gets a [`SetIndex`].
const INDEX_FROM: usize = 48;
/// The side of an index's cells (m) on the map, for a set no wider than
/// [`INDEX_SIDE`] of them, and their height (a storey), up to
/// [`INDEX_HIGH`] of them.
const INDEX_CELL: f64 = 4.0;
const INDEX_SIDE: usize = 32;
const INDEX_HIGH: usize = 48;
/// So many sets keep their index (a set is a building as it stands now:
/// one with other doors open, or damaged, is another set).
const INDEXES_KEPT: usize = 512;

/// Where a big set's solids lie, by cell: a building's set holds every wall
/// and desk of every storey, and a body beside it asks about the few at its
/// feet many times a tick.
struct SetIndex {
    lo: DVec3,
    /// A cell's side on the map, and its height.
    cell: DVec2,
    n: [usize; 3],
    /// Cell `c`'s solids are `numbers[from[c]..from[c + 1]]`, ascending.
    from: Vec<u32>,
    numbers: Vec<u32>,
}

impl SetIndex {
    /// The box round a solid, a millimetre wider (the tests against a solid
    /// are made in its own frame, and round differently).
    fn span(s: &Solid) -> (DVec3, DVec3) {
        let c = s.corners();
        let (a, b) = (lo_of(&c), hi_of(&c));
        (
            DVec3::new(a.x, s.y0, a.y) - DVec3::splat(1e-3),
            DVec3::new(b.x, s.y1, b.y) + DVec3::splat(1e-3),
        )
    }

    fn new(set: &[Solid]) -> Option<Self> {
        let (mut lo, mut hi) = (DVec3::MAX, DVec3::MIN);
        for s in set {
            let (a, b) = Self::span(s);
            lo = lo.min(a);
            hi = hi.max(b);
        }
        let size = hi - lo;
        if !(size.x.is_finite() && size.z.is_finite()) {
            return None;
        }
        // Heights without end: one layer.
        let layered = size.y.is_finite();
        if !layered {
            lo.y = 0.0;
        }
        let cell = DVec2::new(
            INDEX_CELL.max(size.x.max(size.z) / INDEX_SIDE as f64),
            if layered {
                INDEX_CELL.max(size.y / INDEX_HIGH as f64)
            } else {
                f64::INFINITY
            },
        );
        let count = |v: f64, c: f64| (v / c).floor().max(0.0) as usize + 1;
        let n = [
            count(size.x, cell.x),
            if layered { count(size.y, cell.y) } else { 1 },
            count(size.z, cell.x),
        ];
        let mut index = Self {
            lo,
            cell,
            n,
            from: vec![0; n[0] * n[1] * n[2] + 1],
            numbers: Vec::new(),
        };
        // How many in each cell, then where each cell begins, then the
        // numbers, in the solids' order.
        let spans: Vec<([usize; 3], [usize; 3])> = set
            .iter()
            .map(|s| {
                let (a, b) = Self::span(s);
                (index.at(a), index.at(b))
            })
            .collect();
        for (a, b) in &spans {
            index.each_cell(*a, *b, |c, from| from[c + 1] += 1);
        }
        for c in 1..index.from.len() {
            index.from[c] += index.from[c - 1];
        }
        let mut next = index.from.clone();
        let mut numbers = vec![0u32; *index.from.last().expect("a cell") as usize];
        for (i, (a, b)) in spans.iter().enumerate() {
            index.each_cell(*a, *b, |c, _| {
                numbers[next[c] as usize] = i as u32;
                next[c] += 1;
            });
        }
        index.numbers = numbers;
        Some(index)
    }

    /// The cell holding `p`, or the nearest one.
    fn at(&self, p: DVec3) -> [usize; 3] {
        let l = p - self.lo;
        let at = |v: f64, c: f64, n: usize| ((v / c).max(0.0) as usize).min(n - 1);
        [
            at(l.x, self.cell.x, self.n[0]),
            at(l.y, self.cell.y, self.n[1]),
            at(l.z, self.cell.x, self.n[2]),
        ]
    }

    /// Calls `f` with the number of every cell from `a` to `b` (and the
    /// cells' starts).
    fn each_cell(&mut self, a: [usize; 3], b: [usize; 3], mut f: impl FnMut(usize, &mut [u32])) {
        for y in a[1]..=b[1] {
            for z in a[2]..=b[2] {
                for x in a[0]..=b[0] {
                    f((y * self.n[2] + z) * self.n[0] + x, &mut self.from);
                }
            }
        }
    }

    /// The numbers of every solid that reaches into the box from `lo` to
    /// `hi` (and of some that do not), ascending, into `out`.
    fn within(&self, lo: DVec3, hi: DVec3, out: &mut Vec<u32>) {
        out.clear();
        let (a, b) = (self.at(lo), self.at(hi));
        for y in a[1]..=b[1] {
            for z in a[2]..=b[2] {
                for x in a[0]..=b[0] {
                    let c = (y * self.n[2] + z) * self.n[0] + x;
                    let (from, to) = (self.from[c] as usize, self.from[c + 1] as usize);
                    out.extend_from_slice(&self.numbers[from..to]);
                }
            }
        }
        if a != b {
            out.sort_unstable();
            out.dedup();
        }
    }
}

/// A set and its index (none for a set without bounds).
type Indexed = (Arc<[Solid]>, Option<Arc<SetIndex>>);

/// The indexes of the big sets met lately, each with its set (kept, so its
/// address stays its own).
#[derive(Default)]
struct SetIndexes {
    by_set: RwLock<HashMap<(usize, usize), Indexed>>,
    /// For tests that compare: go through every solid, as without indexes.
    off: std::sync::atomic::AtomicBool,
}

impl std::fmt::Debug for SetIndexes {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SetIndexes").finish_non_exhaustive()
    }
}

impl SetIndexes {
    fn of(&self, set: &SolidSet<'_>) -> Option<Arc<SetIndex>> {
        let SolidSet::Shared(set) = set else {
            return None;
        };
        if set.len() < INDEX_FROM || self.off.load(Ordering::Relaxed) {
            return None;
        }
        let key = (set.as_ptr() as usize, set.len());
        if let Some((_, index)) = self.by_set.read().expect("indexes lock").get(&key) {
            return index.clone();
        }
        let index = SetIndex::new(set).map(Arc::new);
        let mut by_set = self.by_set.write().expect("indexes lock");
        if by_set.len() >= INDEXES_KEPT {
            by_set.clear();
        }
        by_set.insert(key, (set.clone(), index.clone()));
        index
    }
}

impl Collider {
    fn new(site: Option<BuildingSite>, base: f64, lo: DVec2, hi: DVec2) -> Self {
        // A roof reaches past the walls; the box where bodies look for the
        // building holds it too.
        let margin = site
            .as_ref()
            .map_or(0.0, |s| hw_gen::roofsolid::overhang(&s.look()));
        // The stairs up to a high door reach out along the facade
        // (`hw_gen::stoop`) further than a roof.
        let ext = if site.is_some() {
            margin.max(hw_gen::stoop::REACH)
        } else {
            margin
        };
        Self {
            plan: OnceLock::new(),
            site,
            base,
            plinth: None,
            ground: None,
            stoop: OnceLock::new(),
            lo: lo - DVec2::splat(ext),
            hi: hi + DVec2::splat(ext),
            margin,
            ext,
            solids: OnceLock::new(),
            damage: RwLock::new(None),
            version: AtomicU64::new(0),
            doors: OnceLock::new(),
            with_doors: RwLock::new(None),
            walkable: OnceLock::new(),
        }
    }

    /// Its solids: a damaged building's remains (its doors gone with the
    /// walls), else its own with its doors open or shut as `open` has them
    /// (made for door version `v`), or, without `doors`, with no leaves at
    /// all.
    fn set(&self, doors: bool, open: impl FnOnce() -> (BTreeSet<u32>, u64)) -> SolidSet<'static> {
        if let Some(d) = self.damage.read().expect("damage lock").as_ref() {
            return SolidSet::Shared(d.solids.clone());
        }
        let ds = self.door_solids();
        if ds.is_empty() {
            return SolidSet::Shared(self.solids().clone());
        }
        if !doors {
            let w = self.walkable.get_or_init(|| {
                let mut out = self.solids().to_vec();
                out.extend(ds.iter().flat_map(|d| d.fixed.iter().cloned()));
                out.into()
            });
            return SolidSet::Shared(w.clone());
        }
        let (open, v) = open();
        if let Some((cv, set)) = self.with_doors.read().expect("doors lock").as_ref() {
            if *cv == v {
                return SolidSet::Shared(set.clone());
            }
        }
        let mut out = self.solids().to_vec();
        for d in ds.iter() {
            out.extend(d.fixed.iter().cloned());
            if open.contains(&d.key) {
                out.extend(d.open.iter().cloned());
            } else {
                out.push(d.shut.clone());
            }
        }
        let set: Arc<[Solid]> = out.into();
        *self.with_doors.write().expect("doors lock") = Some((v, set.clone()));
        SolidSet::Shared(set)
    }

    fn door_solids(&self) -> &Arc<[DoorSolids]> {
        self.doors.get_or_init(|| match self.plan() {
            Some(p) => door_solids(p, self.base).into(),
            None => Vec::new().into(),
        })
    }

    fn plinth_solid(&self) -> Option<Solid> {
        let y0 = self.plinth?;
        let s = &self.plan()?.site;
        Some(Solid {
            origin: s.origin,
            along: s.along,
            inward: s.inward,
            min: DVec2::ZERO,
            max: s.size,
            y0,
            y1: self.base,
        })
    }

    /// The stairs up to its street doors: landings, treads and railings.
    fn stoop_solids(&self) -> &Arc<[Solid]> {
        self.stoop.get_or_init(|| {
            let (Some(w), Some(p)) = (&self.ground, self.plan()) else {
                return Vec::new().into();
            };
            let site = &p.site;
            hw_gen::stoop::stoops(p, self.base, &|q| (w.0)(q))
                .iter()
                .flat_map(|s| s.blocks())
                .map(|b| Solid {
                    origin: site.origin,
                    along: site.along,
                    inward: site.inward,
                    min: b.rect.min,
                    max: b.rect.max,
                    y0: b.y0,
                    y1: b.y1,
                })
                .collect()
        })
    }

    /// What stays of a building whatever happens to it: its plinth and the
    /// stoops at its doors.
    fn base_solids(&self) -> Vec<Solid> {
        let mut out: Vec<Solid> = self.plinth_solid().into_iter().collect();
        out.extend(self.stoop_solids().iter().cloned());
        out
    }

    fn plan(&self) -> Option<&Arc<BuildingPlan>> {
        self.plan
            .get_or_init(|| {
                self.site
                    .as_ref()
                    .map(|s| Arc::new(BuildingPlan::generate(s)))
            })
            .as_ref()
    }

    fn solids(&self) -> &Arc<[Solid]> {
        self.solids.get_or_init(|| match self.plan() {
            Some(p) => {
                let mut out = building_solids(p, self.base);
                out.extend(self.base_solids());
                out.into()
            }
            None => Vec::new().into(),
        })
    }
}

/// Ground height by position, for worlds with terrain.
#[derive(Clone)]
pub struct Terrain(pub Arc<dyn Fn(DVec2) -> f64 + Send + Sync>);

impl std::fmt::Debug for Terrain {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Terrain")
    }
}

/// All solids of a city with a grid to find nearby ones fast.
#[derive(Debug, Default)]
pub struct Obstacles {
    colliders: Vec<Collider>,
    grid: BTreeMap<(i64, i64), Vec<u32>>,
    /// Height of open ground.
    pub ground: f64,
    /// Rivers and sea: open ground there is the water surface.
    water: Option<Arc<WaterMap>>,
    /// Hills and valleys (open ground is then the terrain, or the water
    /// surface at `ground` where the terrain dips below it).
    terrain: Option<Terrain>,
    /// Tunnels, lift shafts and caverns below the ground.
    under: Option<Arc<Underground>>,
    /// A town's buildings, props and bridges, loaded tile by tile.
    town: Option<TownSolids>,
    /// Things that move: the street cars near the heroes, set each tick
    /// (see [`Self::set_movers`]).
    movers: RwLock<Arc<[Solid]>>,
    /// Landmarks, whose paved plinths are raised ground.
    plinths: Vec<hw_gen::urban::landmarks::Landmark>,
    /// The harbour, whose mole, breakwater and pontoons are raised ground.
    harbour: Option<Arc<hw_gen::urban::harbour::Harbour>>,
    /// The country's woods, made cell by cell where bodies go.
    woods: Option<Woods>,
    /// The deep underground (tube, lab, ruins, the Deeps) and the solid
    /// parts of what stands down there, by deep tile.
    deep: Option<DeepSolids>,
    /// Doors standing open, by building, with a version per building.
    /// Every door is shut unless it is here, so only what changed is kept
    /// (a building nobody is near costs nothing).
    doors: RwLock<BTreeMap<ColliderId, (BTreeSet<u32>, u64)>>,
    /// Door versions come from this counter, so they never repeat.
    door_tick: AtomicU64,
    /// Where the solids of big sets lie, so a body looks at those by it.
    indexes: SetIndexes,
}

/// The deep underground's fixtures as solids, made for a tile the first
/// time something moves there.
struct DeepSolids {
    town: Arc<TownWorld>,
    tiles: RwLock<BTreeMap<hw_gen::urban::deep::TileKey, Arc<[Solid]>>>,
}

impl std::fmt::Debug for DeepSolids {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DeepSolids").finish_non_exhaustive()
    }
}

impl DeepSolids {
    fn near(&self, p: DVec2, r: f64) -> Vec<Arc<[Solid]>> {
        let mut out = Vec::new();
        for t in self.town.deep_near(p, r) {
            if let Some(s) = self.tiles.read().expect("deep lock").get(&t.key) {
                if !s.is_empty() {
                    out.push(s.clone());
                }
                continue;
            }
            let solids: Arc<[Solid]> = t.solids().iter().flat_map(solids_of).collect();
            let mut tiles = self.tiles.write().expect("deep lock");
            // Cheap to make again: forget them now and then, so travelling
            // far does not pile them up.
            if tiles.len() > 256 {
                tiles.clear();
            }
            tiles.insert(t.key, solids.clone());
            if !solids.is_empty() {
                out.push(solids);
            }
        }
        out
    }
}

/// The trunks of each wood cell made so far.
type WoodCells = BTreeMap<(i64, i64), Arc<[Solid]>>;

/// Tree trunks of the open country ([`Greenery::wild_trees`]), worked out
/// for a cell the first time something moves there: nothing is made for
/// land nobody visits.
struct Woods {
    town: Arc<TownWorld>,
    green: Greenery,
    cells: RwLock<WoodCells>,
}

impl std::fmt::Debug for Woods {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Woods").finish_non_exhaustive()
    }
}

/// Edge of a cell of woods (m).
const WOOD_CELL: f64 = 64.0;

impl Woods {
    fn cell(&self, k: (i64, i64)) -> Arc<[Solid]> {
        if let Some(c) = self.cells.read().expect("woods lock").get(&k) {
            return c.clone();
        }
        let lo = DVec2::new(k.0 as f64, k.1 as f64) * WOOD_CELL;
        let solids: Arc<[Solid]> = self
            .green
            .wild_trees(&self.town, lo, lo + DVec2::splat(WOOD_CELL))
            .iter()
            .flat_map(|t| t.footprints())
            .flat_map(|f| solids_of(&f))
            .collect();
        let mut cells = self.cells.write().expect("woods lock");
        // Cheap to make again: forget them all now and then, so travelling
        // far does not pile them up.
        if cells.len() > 1024 {
            cells.clear();
        }
        cells.insert(k, solids.clone());
        solids
    }

    fn near(&self, p: DVec2, r: f64) -> Vec<Arc<[Solid]>> {
        // A rock as big as a house reaches out of the cell its middle is in.
        let r = r + 8.0;
        let (x0, z0) = (
            ((p.x - r) / WOOD_CELL).floor() as i64,
            ((p.y - r) / WOOD_CELL).floor() as i64,
        );
        let (x1, z1) = (
            ((p.x + r) / WOOD_CELL).floor() as i64,
            ((p.y + r) / WOOD_CELL).floor() as i64,
        );
        let mut out = Vec::new();
        for x in x0..=x1 {
            for z in z0..=z1 {
                let c = self.cell((x, z));
                if !c.is_empty() {
                    out.push(c);
                }
            }
        }
        out
    }
}

/// A town's solids, loaded where needed. What changed (damaged buildings,
/// broken props) is kept by id, so it outlives its tile.
struct TownSolids {
    world: Arc<TownWorld>,
    tiles: RwLock<BTreeMap<(i64, i64), Arc<Tile>>>,
    /// Colliders alive in some tile, by id (a building on two tiles is one
    /// collider).
    live: Mutex<BTreeMap<ColliderId, Weak<Collider>>>,
    /// Damage and its version, by id.
    changed: RwLock<BTreeMap<ColliderId, (Option<Damaged>, u64)>>,
    tick: AtomicU64,
}

impl std::fmt::Debug for TownSolids {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("TownSolids")
    }
}

/// One loaded tile: its colliders and a grid over them.
struct Tile {
    colliders: Vec<(ColliderId, Arc<Collider>)>,
    grid: BTreeMap<(i64, i64), Vec<u32>>,
    used: AtomicU64,
}

fn tile_of(p: DVec2) -> (i64, i64) {
    hw_core::grid::cell(p, TILE)
}

impl TownSolids {
    /// The town's ground height, for the stoops at its doors.
    fn ground_fn(&self) -> Terrain {
        let w = self.world.clone();
        Terrain(Arc::new(move |p| w.ground(p)))
    }

    /// The tile at `k`, loading it if needed.
    fn tile(&self, k: (i64, i64)) -> Arc<Tile> {
        let t = self.tick.fetch_add(1, Ordering::Relaxed);
        if let Some(tile) = self.tiles.read().expect("tiles lock").get(&k) {
            tile.used.store(t, Ordering::Relaxed);
            return tile.clone();
        }
        let tile = Arc::new(self.load(k, t));
        let mut tiles = self.tiles.write().expect("tiles lock");
        let tile = tiles.entry(k).or_insert(tile).clone();
        if tiles.len() > KEEP_TILES {
            let mut by_use: Vec<((i64, i64), u64)> = tiles
                .iter()
                .map(|(k, v)| (*k, v.used.load(Ordering::Relaxed)))
                .collect();
            by_use.sort_by_key(|e| e.1);
            for (old, _) in by_use.iter().take(tiles.len() - KEEP_TILES * 3 / 4) {
                if *old != k {
                    tiles.remove(old);
                }
            }
            drop(tiles);
            self.live
                .lock()
                .expect("live lock")
                .retain(|_, w| w.strong_count() > 0);
        }
        tile
    }

    /// The collider `id`, alive already or made now.
    fn collider(&self, id: ColliderId, make: impl FnOnce() -> Collider) -> Arc<Collider> {
        let mut live = self.live.lock().expect("live lock");
        if let Some(c) = live.get(&id).and_then(|w| w.upgrade()) {
            return c;
        }
        let c = make();
        if let Some((d, v)) = self.changed.read().expect("changed lock").get(&id) {
            *c.damage.write().expect("damage lock") = d.clone();
            c.version.store(*v, Ordering::Relaxed);
        }
        let c = Arc::new(c);
        live.insert(id, Arc::downgrade(&c));
        c
    }

    fn load(&self, k: (i64, i64), t: u64) -> Tile {
        let lo = DVec2::new(k.0 as f64, k.1 as f64) * TILE;
        let hi = lo + DVec2::splat(TILE);
        let inside = |a: DVec2, b: DVec2| a.x <= hi.x && b.x >= lo.x && a.y <= hi.y && b.y >= lo.y;
        let mut colliders: Vec<(ColliderId, Arc<Collider>)> = Vec::new();
        let quarters: Vec<Arc<Quarter>> = self.world.quarters_in(lo, hi);
        for q in &quarters {
            for (id, b) in q.buildings_with_ids() {
                let corners = b.site.corners();
                let (a, z) = (lo_of(&corners), hi_of(&corners));
                let m = DVec2::splat(
                    hw_gen::roofsolid::overhang(&b.site.look()).max(hw_gen::stoop::REACH),
                );
                if !inside(a - m, z + m) {
                    continue;
                }
                colliders.push((
                    id.0,
                    self.collider(id.0, || {
                        let mut c = Collider::new(Some(b.site.clone()), b.base, a, z);
                        c.plinth = (b.base - b.low > 0.05).then_some(b.low - 1.0);
                        c.ground = Some(self.ground_fn());
                        c
                    }),
                ));
            }
            // Street props, one collider each while it stands: lamp posts,
            // tree trunks, benches, kiosks, statues, fountains, parked cars,
            // barricades.
            for (id, p) in q.props_with_ids() {
                let solids: Vec<Solid> = p.footprints().iter().flat_map(solids_of).collect();
                if solids.is_empty() {
                    continue;
                }
                let c = fixed_collider(solids);
                if !inside(c.lo, c.hi) {
                    continue;
                }
                let id = prop_collider(id);
                colliders.push((id, self.collider(id, || c)));
            }
            // Bridge decks of the side streets and district roads.
            let mut decks: Vec<(ColliderId, &hw_gen::urban::world::Bridge)> = q
                .bridges()
                .iter()
                .enumerate()
                .map(|(n, b)| (DetailId::new(q.unit, n).0 | BRIDGE_BIT, b))
                .collect();
            let split;
            if let UnitKind::District { piece, .. } = q.unit.kind() {
                split = self.world.split(piece);
                let u = hw_gen::urban::quarter::Unit::district(piece, PIECE_ROADS as usize);
                decks.extend(
                    split
                        .bridges
                        .iter()
                        .enumerate()
                        .map(|(n, b)| (DetailId::new(u, n).0 | BRIDGE_BIT, b)),
                );
            }
            for (id, br) in decks {
                if let Some(s) = deck(br) {
                    let c = fixed_collider(vec![s]);
                    if inside(c.lo, c.hi) {
                        colliders.push((id, self.collider(id, || c)));
                    }
                }
            }
        }
        // Parapets and piers, by the square their middle stands in. The
        // planning looks a square and a deck's width further out, so a
        // square on two tiles is the same collider for both.
        let m = DVec2::splat(PARAPET_CELL + 24.0);
        let mut squares: BTreeMap<(i64, i64), Vec<Solid>> = BTreeMap::new();
        for f in self.world.bridge_parts_in(lo - m, hi + m).footprints() {
            let c = (f.at() / PARAPET_CELL).floor();
            let key = (c.x as i64, c.y as i64);
            squares.entry(key).or_default().extend(solids_of(&f));
        }
        for ((x, z), solids) in squares {
            let near = DVec2::new(x as f64, z as f64) * PARAPET_CELL;
            if !inside(near - DVec2::splat(24.0), near + m) {
                continue;
            }
            let c = fixed_collider(solids);
            if inside(c.lo, c.hi) {
                let place = ((x & 0x7FFF) << 15 | (z & 0x7FFF)) as u64;
                let id = PARAPETS | BRIDGE_BIT | place;
                colliders.push((id, self.collider(id, || c)));
            }
        }
        colliders.sort_by_key(|c| c.0);
        colliders.dedup_by_key(|c| c.0);
        let mut grid: BTreeMap<(i64, i64), Vec<u32>> = BTreeMap::new();
        for (i, (_, c)) in colliders.iter().enumerate() {
            for key in cells_of(c.lo.max(lo), c.hi.min(hi)) {
                grid.entry(key).or_default().push(i as u32);
            }
        }
        Tile {
            colliders,
            grid,
            used: AtomicU64::new(t),
        }
    }
}

/// The grid cells a box covers.
fn cells_of(lo: DVec2, hi: DVec2) -> impl Iterator<Item = (i64, i64)> {
    let (x0, z0) = hw_core::grid::cell(lo, CELL);
    let (x1, z1) = hw_core::grid::cell(hi, CELL);
    (x0..=x1).flat_map(move |x| (z0..=z1).map(move |z| (x, z)))
}

/// A collider of fixed boxes.
fn fixed_collider(solids: Vec<Solid>) -> Collider {
    let (mut lo, mut hi) = (DVec2::splat(f64::MAX), DVec2::splat(f64::MIN));
    for c in solids.iter().flat_map(|s| s.corners()) {
        lo = lo.min(c);
        hi = hi.max(c);
    }
    let mut c = Collider::new(None, 0.0, lo, hi);
    c.plan = OnceLock::from(None);
    c.solids = OnceLock::from(Arc::from(solids));
    c
}

/// A bridge deck's box.
fn deck(br: &hw_gen::urban::world::Bridge) -> Option<Solid> {
    let d = br.b - br.a;
    let len = d.length();
    if len < 1e-6 {
        return None;
    }
    let along = d / len;
    let inward = along.perp();
    Some(Solid {
        origin: br.a - inward * br.half,
        along,
        inward,
        min: DVec2::ZERO,
        max: DVec2::new(len, br.half * 2.0),
        y0: br.deck - 0.6,
        y1: br.deck,
    })
}

/// A collider found near a point: one of the fixed ones, or a town's.
enum Found<'a> {
    Fixed(&'a Collider),
    Town(Arc<Collider>),
}

impl std::ops::Deref for Found<'_> {
    type Target = Collider;
    fn deref(&self) -> &Collider {
        match self {
            Found::Fixed(c) => c,
            Found::Town(c) => c,
        }
    }
}

/// Where the open ground is water, and the bridges over it.
#[derive(Debug)]
struct WaterMap {
    water: hw_gen::water::CityWater,
    /// Deck centre line ends and half width.
    bridges: Vec<(DVec2, DVec2, f64)>,
}

impl WaterMap {
    fn is_water(&self, p: DVec2) -> bool {
        self.water.is_water(p)
            && !self
                .bridges
                .iter()
                .any(|(a, b, w)| hw_gen::water::segment_distance(p, *a, *b) <= *w)
    }
}

/// A body that moves through the city: feet position, velocity.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Body {
    pub pos: DVec3,
    pub vel: DVec3,
    pub grounded: bool,
}

/// Eight directions to look for a bank in (a fixed table: no trigonometry
/// in the server's rules).
const BANK_PROBES: [DVec2; 8] = {
    const H: f64 = std::f64::consts::FRAC_1_SQRT_2;
    [
        DVec2::new(1.0, 0.0),
        DVec2::new(H, H),
        DVec2::new(0.0, 1.0),
        DVec2::new(-H, H),
        DVec2::new(-1.0, 0.0),
        DVec2::new(-H, -H),
        DVec2::new(0.0, -1.0),
        DVec2::new(H, -H),
    ]
};

/// Radius and height of a person.
pub const BODY_RADIUS: f64 = 0.4;
pub const BODY_HEIGHT: f64 = 1.8;
/// Ledges lower than this are stepped onto.
pub const STEP: f64 = 0.45;
/// Ledges up to this high are climbed by a body that walks into them
/// ([`Obstacles::walk_body`]): a raised doorway's sill, a plinth, a low wall.
pub const STEP_UP: f64 = 1.0;
/// How fast a body climbs onto such a ledge (m/s): a quick scramble, not a
/// jump and not a teleport.
pub const CLIMB_SPEED: f64 = 6.0;
/// Rises smaller than this (kerbs, stair treads) are taken in one tick.
const CLIMB_FROM: f64 = 0.2;
/// Thickness of floor slabs, outside walls and inside walls.
pub const SLAB: f64 = 0.3;
pub const OUTER_WALL: f64 = 0.3;
pub const INNER_WALL: f64 = 0.2;

/// Where a point is inside a building.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Inside {
    /// The building's collider id (a town building's [`DetailId`]).
    pub building: ColliderId,
    pub level: u32,
}

impl Obstacles {
    /// Open ground only.
    pub fn flat(ground: f64) -> Self {
        Self {
            ground,
            ..Default::default()
        }
    }

    /// Every building of a city (one plan per `city.buildings`, same order),
    /// standing on `base`.
    pub fn from_city(city: &CityPlan, plans: &[BuildingPlan], ground: f64, base: f64) -> Self {
        let mut out = Self::flat(ground);
        out.water = Some(Arc::new(WaterMap {
            water: city.water.clone(),
            bridges: city
                .bridges
                .iter()
                .map(|b| (b.a, b.b, city.streets[b.street as usize].reach()))
                .collect(),
        }));
        for (_, p) in city.buildings.iter().zip(plans) {
            let corners = p.site.corners();
            let mut c = Collider::new(None, base, lo_of(&corners), hi_of(&corners));
            c.plan = OnceLock::from(Some(Arc::new(p.clone())));
            out.insert(c);
        }
        out
    }

    /// A town on its terrain: open ground follows `terrain` (water stands at
    /// `water`), each building stands at its own base on a plinth, bridge
    /// decks span the water. The town's buildings, props and side bridges
    /// are loaded tile by tile where something comes near, its country's
    /// woods cell by cell ([`Woods`]); building plans are made when first
    /// needed.
    pub fn from_town(world: &Arc<TownWorld>, terrain: Terrain) -> Self {
        let mut out = Self::flat(WATER_LEVEL);
        out.woods = Some(Woods {
            town: world.clone(),
            green: Greenery::new(world),
            cells: RwLock::new(BTreeMap::new()),
        });
        out.terrain = Some(terrain);
        out.under = Some(Arc::new(world.underground().clone()));
        // The stairs down from the street: pillars, steps, rails.
        for e in &world.underground().entrances {
            out.add_all(e.spiral.solids(true).iter().flat_map(solids_of).collect());
            if e.molehaven {
                out.add_all(
                    hw_gen::urban::molehaven::gate_footprints(e)
                        .iter()
                        .flat_map(solids_of)
                        .collect(),
                );
            }
        }
        // Molehaven's signposts, the sign over its ramp, and everything
        // standing in the cavern, in cells so a body tests only what is near.
        {
            let u = world.underground();
            let mut parts: Vec<hw_gen::urban::footprint::Footprint> =
                u.signs.iter().flat_map(|s| s.footprints()).collect();
            if let Some(c) = &u.cavern {
                parts.extend(c.ramp_sign.iter().flat_map(|s| s.footprints()));
            }
            if let Some(l) = hw_gen::urban::underground::molehaven_layout(u) {
                parts.extend(l.footprints());
            }
            parts.extend(u.rooms.iter().flat_map(|r| r.footprints()));
            let mut cells: BTreeMap<(i64, i64), Vec<Solid>> = BTreeMap::new();
            for f in &parts {
                let c = f.at();
                let key = hw_core::grid::cell(c, 12.0);
                cells.entry(key).or_default().extend(solids_of(f));
            }
            for (_, solids) in cells {
                out.add_all(solids);
            }
        }
        out.deep = Some(DeepSolids {
            town: world.clone(),
            tiles: RwLock::new(BTreeMap::new()),
        });
        for br in &world.main_bridges {
            if let Some(s) = deck(br) {
                out.add(s);
            }
        }
        // Landmarks: the plinth is raised ground; the tower, its base, the
        // statue and the stairs are solid.
        for l in &world.landmarks {
            out.plinths.push(l.clone());
            let mut parts = l.footprints();
            parts.extend(l.stairs.iter().flat_map(|s| s.treads()));
            if l.kind == hw_gen::urban::landmarks::LandmarkKind::CometBuilding {
                // A whole building's walls, floors and steps: thousands of
                // boxes. In one collider every body near it would test them
                // all, so they go in by where they stand.
                let mut cells: BTreeMap<(i64, i64), Vec<Solid>> = BTreeMap::new();
                for f in &parts {
                    let c = f.at();
                    let key = hw_core::grid::cell(c, 12.0);
                    cells.entry(key).or_default().extend(solids_of(f));
                }
                for (_, solids) in cells {
                    out.add_all(solids);
                }
                continue;
            }
            out.add_all(parts.iter().flat_map(solids_of).collect());
        }
        // The Aether springs and the waystones out in the country: their
        // terraces, crystals, stones and altars, from the same numbers
        // they are drawn from.
        let sights = world.wild_sights();
        for s in &sights.springs {
            out.add_all(s.footprints().iter().flat_map(solids_of).collect());
        }
        for s in &sights.stones {
            out.add_all(
                s.footprints(|p| world.ground(p))
                    .iter()
                    .flat_map(solids_of)
                    .collect(),
            );
        }
        // The harbour: its decks are raised ground; cranes, the tower, the
        // light, bollards and the ships that never leave are solid, in
        // cells so a body tests only what is near it. (Its sheds are
        // buildings; the ships that come and go are movers.)
        if let Some(h) = &world.harbour {
            out.harbour = Some(Arc::new(h.clone()));
            let mut cells: BTreeMap<(i64, i64), Vec<Solid>> = BTreeMap::new();
            for f in &h.footprints() {
                let c = f.at();
                let key = hw_core::grid::cell(c, 12.0);
                cells.entry(key).or_default().extend(solids_of(f));
            }
            for (_, solids) in cells {
                out.add_all(solids);
            }
        }
        out.town = Some(TownSolids {
            world: world.clone(),
            tiles: RwLock::new(BTreeMap::new()),
            live: Mutex::new(BTreeMap::new()),
            changed: RwLock::new(BTreeMap::new()),
            tick: AtomicU64::new(0),
        });
        out
    }

    /// A blocking street prop broken (its box gone) or whole again.
    /// Has the town plan its detail within `r` of each point in the
    /// background (nothing for a city or flat ground).
    pub fn prefetch(&self, points: &[DVec3], r: f64) {
        if let Some(t) = &self.town {
            let at: Vec<DVec2> = points.iter().map(|p| DVec2::new(p.x, p.z)).collect();
            t.world.prefetch(&at, r);
        }
    }

    /// What the town's collision holds now: (tiles, live colliders,
    /// changed buildings); for the memory tests.
    pub fn kept(&self) -> (usize, usize, usize) {
        self.town.as_ref().map_or((0, 0, 0), |t| {
            (
                t.tiles.read().expect("tiles lock").len(),
                t.live.lock().expect("live lock").len(),
                t.changed.read().expect("changed lock").len(),
            )
        })
    }

    pub fn set_prop_broken(&self, prop: DetailId, broken: bool) {
        self.set_damage(prop_collider(prop), broken.then(Vec::new));
    }

    /// Adds a free-standing box (tests, props).
    pub fn add(&mut self, solid: Solid) {
        self.add_all(vec![solid]);
    }

    /// Adds boxes that stand and fall together as one collider.
    pub fn add_all(&mut self, solids: Vec<Solid>) {
        let c = fixed_collider(solids);
        self.insert(c);
    }

    fn insert(&mut self, c: Collider) {
        let idx = self.colliders.len() as u32;
        let (x0, z0) = hw_core::grid::cell(c.lo, CELL);
        let (x1, z1) = hw_core::grid::cell(c.hi, CELL);
        for x in x0..=x1 {
            for z in z0..=z1 {
                self.grid.entry((x, z)).or_default().push(idx);
            }
        }
        self.colliders.push(c);
    }

    /// Colliders whose boxes come within `r` of `p`, by id (sorted).
    fn near_colliders(&self, p: DVec2, r: f64) -> Vec<(ColliderId, Found<'_>)> {
        let mut out = Vec::new();
        let close = |c: &Collider| {
            p.x + r >= c.lo.x && p.x - r <= c.hi.x && p.y + r >= c.lo.y && p.y - r <= c.hi.y
        };
        for key in cells_of(p - DVec2::splat(r), p + DVec2::splat(r)) {
            if let Some(v) = self.grid.get(&key) {
                out.extend(
                    v.iter()
                        .filter(|&&i| close(&self.colliders[i as usize]))
                        .map(|&i| (FIXED | i as u64, Found::Fixed(&self.colliders[i as usize]))),
                );
            }
        }
        if let Some(town) = &self.town {
            let (a, b) = (tile_of(p - DVec2::splat(r)), tile_of(p + DVec2::splat(r)));
            for tx in a.0..=b.0 {
                for tz in a.1..=b.1 {
                    let tile = town.tile((tx, tz));
                    for key in cells_of(p - DVec2::splat(r), p + DVec2::splat(r)) {
                        if let Some(v) = tile.grid.get(&key) {
                            for &i in v {
                                let (id, c) = &tile.colliders[i as usize];
                                if close(c) {
                                    out.push((*id, Found::Town(c.clone())));
                                }
                            }
                        }
                    }
                }
            }
        }
        out.sort_unstable_by_key(|e| e.0);
        out.dedup_by_key(|e| e.0);
        out
    }

    /// The solids near a point, a set per collider (builds colliders on
    /// first touch). Without `doors`, buildings come without their door leaves (open or
    /// shut).
    fn near_with(&self, p: DVec2, r: f64, doors: bool) -> Vec<SolidSet<'_>> {
        let mut sets: Vec<SolidSet<'_>> = self
            .near_colliders(p, r)
            .into_iter()
            .map(|(i, c)| self.set_of(i, &c, doors))
            .collect();
        let movers = self.movers.read().expect("movers lock").clone();
        if movers
            .iter()
            .any(|m| m.origin.distance(p) < r + MOVER_REACH)
        {
            sets.push(SolidSet::Shared(movers));
        }
        if let Some(w) = &self.woods {
            sets.extend(w.near(p, r).into_iter().map(SolidSet::Shared));
        }
        sets
    }

    /// [`Self::near`] for something at height `y`: with the deep
    /// underground's fixtures when it is down there (or by a street lift).
    fn near_at(&self, p: DVec2, r: f64, y: f64) -> Vec<SolidSet<'_>> {
        self.near_at_with(p, r, y, true)
    }

    fn near_at_with(&self, p: DVec2, r: f64, y: f64, doors: bool) -> Vec<SolidSet<'_>> {
        let mut sets = self.near_with(p, r, doors);
        if let Some(d) = &self.deep {
            if d.town.deep_matters(p, y) {
                sets.extend(d.near(p, r).into_iter().map(SolidSet::Shared));
            }
        }
        sets
    }

    /// The town, when the deep underground is part of these solids.
    fn deep_town(&self, p: DVec2, y: f64) -> Option<&TownWorld> {
        self.deep
            .as_ref()
            .filter(|d| d.town.deep_matters(p, y))
            .map(|d| &*d.town)
    }

    /// The moving solids now (street cars and airships near the heroes): heroes bump
    /// into them and can stand on them. Replaces the last set.
    pub fn set_movers(&self, solids: Vec<Solid>) {
        *self.movers.write().expect("movers lock") = solids.into();
    }

    /// The solids of every collider within `r` of `p`, by collider id
    /// (building colliders are made on first touch). For the physics world.
    pub fn solids_near(&self, p: DVec2, r: f64) -> Vec<(ColliderId, SolidSet<'_>)> {
        self.near_colliders(p, r)
            .into_iter()
            .map(|(i, c)| (i, self.set_of(i, &c, true)))
            .collect()
    }

    /// Collider `i`'s solids with its doors as they stand (see
    /// [`Collider::set`]).
    fn set_of(&self, i: ColliderId, c: &Collider, doors: bool) -> SolidSet<'static> {
        c.set(doors, || {
            self.doors
                .read()
                .expect("doors lock")
                .get(&i)
                .cloned()
                .unwrap_or_default()
        })
    }

    /// Buildings (by collider id, as [`Inside::building`] names them) whose
    /// ground boxes come within `r` of `p`.
    pub fn buildings_near(&self, p: DVec2, r: f64) -> Vec<ColliderId> {
        self.near_colliders(p, r)
            .into_iter()
            .filter(|(_, c)| c.site.is_some() || c.plan.get().is_some_and(|p| p.is_some()))
            // (Its box and roof: not the reach of its stairs.)
            .filter(|(_, c)| {
                let k = c.ext - c.margin;
                p.x >= c.lo.x + k - r
                    && p.x <= c.hi.x - k + r
                    && p.y >= c.lo.y + k - r
                    && p.y <= c.hi.y - k + r
            })
            .map(|(i, _)| i)
            .collect()
    }

    /// Building `i`'s ground box (lowest and highest x, z corners), without
    /// making its plan.
    pub fn building_bounds(&self, i: ColliderId) -> Option<(DVec2, DVec2)> {
        self.find(i)
            .map(|c| (c.lo + DVec2::splat(c.ext), c.hi - DVec2::splat(c.ext)))
    }

    /// A fixed collider by id.
    fn fixed(&self, i: ColliderId) -> Option<&Collider> {
        if i & FIXED != FIXED {
            return None;
        }
        self.colliders.get((i & 0xFFFF_FFFF) as usize)
    }

    /// The collider `i`: a fixed one, a loaded town one, or (for a town
    /// building nobody is near) one made for the asking.
    fn find(&self, i: ColliderId) -> Option<Found<'_>> {
        if let Some(c) = self.fixed(i) {
            return Some(Found::Fixed(c));
        }
        let town = self.town.as_ref()?;
        if let Some(c) = town
            .live
            .lock()
            .expect("live lock")
            .get(&i)
            .and_then(|w| w.upgrade())
        {
            return Some(Found::Town(c));
        }
        if i & (PROP_BIT | BRIDGE_BIT) != 0 {
            return None;
        }
        let b = town.world.building(DetailId(i))?;
        let corners = b.site.corners();
        let mut c = Collider::new(
            Some(b.site.clone()),
            b.base,
            lo_of(&corners),
            hi_of(&corners),
        );
        c.plinth = (b.base - b.low > 0.05).then_some(b.low - 1.0);
        c.ground = Some(town.ground_fn());
        Some(Found::Town(town.collider(i, || c)))
    }

    /// Replaces building `i`'s solids with what is left of it after damage
    /// (`None`: whole again). Its plinth stays.
    pub fn set_damage(&self, i: ColliderId, solids: Option<Vec<Solid>>) {
        let c = self.find(i);
        let d = solids.map(|mut s| {
            if let Some(c) = &c {
                s.extend(c.base_solids());
            }
            Damaged { solids: s.into() }
        });
        if let Some(town) = self.town.as_ref().filter(|_| i & FIXED != FIXED) {
            let mut changed = town.changed.write().expect("changed lock");
            if d.is_none() {
                // Whole again: nothing to remember (a version going back to
                // 0 still reads as a change to whoever saw it damaged).
                changed.remove(&i);
            } else {
                // Versions come from one counter, so a building damaged,
                // repaired and damaged again never repeats one.
                let v = town.tick.fetch_add(1, Ordering::Relaxed) + 1;
                changed.insert(i, (d.clone(), v));
            }
        }
        if let Some(c) = c {
            *c.damage.write().expect("damage lock") = d;
            c.version.fetch_add(1, Ordering::Relaxed);
        }
    }

    /// Is building `i` damaged?
    pub fn is_damaged(&self, i: ColliderId) -> bool {
        if let Some(c) = self.fixed(i) {
            return c.damage.read().expect("damage lock").is_some();
        }
        self.town.as_ref().is_some_and(|t| {
            t.changed
                .read()
                .expect("changed lock")
                .get(&i)
                .is_some_and(|e| e.0.is_some())
        })
    }

    /// Changes whenever collider `i`'s solids change.
    pub fn version(&self, i: ColliderId) -> u64 {
        (self.damage_version(i) << 32) ^ self.door_version(i)
    }

    fn damage_version(&self, i: ColliderId) -> u64 {
        if let Some(c) = self.fixed(i) {
            return c.version.load(Ordering::Relaxed);
        }
        self.town.as_ref().map_or(0, |t| {
            t.changed
                .read()
                .expect("changed lock")
                .get(&i)
                .map_or(0, |e| e.1)
        })
    }

    /// Changes whenever a door of building `i` opens or shuts (0: all shut).
    pub fn door_version(&self, i: ColliderId) -> u64 {
        self.doors
            .read()
            .expect("doors lock")
            .get(&i)
            .map_or(0, |e| e.1)
    }

    /// Is door `key` of building `i` open?
    pub fn door_open(&self, i: ColliderId, key: u32) -> bool {
        self.doors
            .read()
            .expect("doors lock")
            .get(&i)
            .is_some_and(|e| e.0.contains(&key))
    }

    /// Opens or shuts door `key` of building `i`. False if nothing changed:
    /// no such door, a damaged building (its doors went with the walls),
    /// or the door stands so already.
    pub fn set_door(&self, i: ColliderId, key: u32, open: bool) -> bool {
        if self.is_damaged(i) || self.door_open(i, key) == open {
            return false;
        }
        let Some(c) = self.find(i) else { return false };
        if !c.door_solids().iter().any(|d| d.key == key) {
            return false;
        }
        let mut doors = self.doors.write().expect("doors lock");
        let v = self.door_tick.fetch_add(1, Ordering::Relaxed) + 1;
        let e = doors.entry(i).or_default();
        if open {
            e.0.insert(key);
        } else {
            e.0.remove(&key);
        }
        e.1 = v;
        if e.0.is_empty() {
            // All shut again: nothing to remember (version 0 is "all shut").
            doors.remove(&i);
        }
        true
    }

    /// Every door standing open: (building, door key), in order.
    pub fn open_doors(&self) -> Vec<(ColliderId, u32)> {
        self.doors
            .read()
            .expect("doors lock")
            .iter()
            .flat_map(|(i, (keys, _))| keys.iter().map(move |k| (*i, *k)))
            .collect()
    }

    /// Shuts every door (a world loaded from a save, or a fresh one).
    pub fn shut_all_doors(&self) {
        self.doors.write().expect("doors lock").clear();
    }

    /// The doors of whole buildings whose doorway centre is within `r` of
    /// `p` (and on the floor `p` is on, give or take a step), nearest first.
    pub fn doors_near(&self, p: DVec3, r: f64) -> Vec<DoorAt> {
        let q = DVec2::new(p.x, p.z);
        let mut out = Vec::new();
        for (i, c) in self.near_colliders(q, r) {
            if c.damage.read().expect("damage lock").is_some() {
                continue;
            }
            let Some(plan) = c.plan() else { continue };
            for d in c.door_solids().iter() {
                let Some(door) = plan.door(d.key) else {
                    continue;
                };
                let Some(f) = plan.floors.iter().find(|f| f.level == door.level) else {
                    continue;
                };
                let floor = c.base + f.elevation;
                if p.y < floor - 1.0 || p.y > floor + 2.0 {
                    continue;
                }
                let at = plan
                    .site
                    .to_city(glam::DVec3::new(door.at.x, floor, door.at.y));
                let dist = DVec2::new(at.x, at.z).distance(q);
                if dist > r {
                    continue;
                }
                let into = plan.site.along * door.into.x + plan.site.inward * door.into.y;
                out.push(DoorAt {
                    building: i,
                    key: d.key,
                    kind: door.kind,
                    at,
                    into,
                    half: door.half,
                    open: self.door_open(i, d.key),
                    distance: dist,
                });
            }
        }
        out.sort_by(|a, b| a.distance.total_cmp(&b.distance));
        out
    }

    /// Would door `key` of building `i`, shutting, close on something at
    /// one of `feet` (people's feet)?
    pub fn door_in_the_way(&self, i: ColliderId, key: u32, feet: &[DVec3]) -> bool {
        let Some(c) = self.find(i) else { return false };
        let Some(d) = c
            .door_solids()
            .iter()
            .find(|d| d.key == key)
            .map(|d| d.shut.clone())
        else {
            return false;
        };
        feet.iter().any(|f| {
            let l = d.to_local(DVec2::new(f.x, f.z));
            f.y + BODY_HEIGHT > d.y0
                && f.y < d.y1
                && l.x > d.min.x - BODY_RADIUS
                && l.x < d.max.x + BODY_RADIUS
                && l.y > d.min.y - BODY_RADIUS
                && l.y < d.max.y + BODY_RADIUS
        })
    }

    /// Does open ground follow terrain or water (not one flat height)?
    pub fn has_relief(&self) -> bool {
        self.terrain.is_some() || self.water.is_some()
    }

    /// Is `p` inside any solid?
    pub fn solid_at(&self, p: DVec3) -> bool {
        self.solid_at_with(p, true)
    }

    /// [`Self::solid_at`] with every door taken as open and out of the
    /// way: where people may walk (a closed door opens for them).
    pub fn passable_at(&self, p: DVec3) -> bool {
        !self.solid_at_with(p, false)
    }

    /// [`Self::passable_at`] for every one of `points`, all within `r` of
    /// `centre` on the map: the same answer as asking point by point, but
    /// what stands near is looked up once. A point costs microseconds to
    /// look up and next to nothing to test, and the villains' path search
    /// asks eighteen points per cell (`nav::standable`): asked one by one,
    /// a search took 17 ms on average and up to 80.
    pub fn all_passable(&self, centre: DVec2, r: f64, points: &[DVec3]) -> bool {
        // Points come one above the other (knee and head): the ground under
        // a point, and whether a way down opens by it, are asked once per
        // place, not once per point.
        if self.under.is_some() {
            let mut last: Option<(DVec2, f64)> = None;
            for &q in points {
                let at = DVec2::new(q.x, q.z);
                let ground = match last {
                    Some((p, g)) if p == at => g,
                    _ => self.ground_at(at),
                };
                last = Some((at, ground));
                if self.rock_under(q, ground) {
                    return false;
                }
            }
        }
        let mut sets = self.near_with(centre, r, false);
        if let Some(d) = &self.deep {
            let mut last: Option<(DVec2, f64, bool)> = None;
            let matters = points.iter().any(|q| {
                let at = DVec2::new(q.x, q.z);
                let (ground, opening) = match last {
                    Some((p, g, o)) if p == at => (g, o),
                    _ => (d.town.ground(at), d.town.deep_opening_near(at)),
                };
                last = Some((at, ground, opening));
                opening || q.y < ground - 0.5
            });
            if matters {
                sets.extend(d.near(centre, r).into_iter().map(SolidSet::Shared));
            }
        }
        // A building's set holds every wall and desk in it: only what
        // reaches into the circle (and the points' heights) is tested
        // against each point.
        let (lo, hi) = points
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), q| {
                (lo.min(q.y), hi.max(q.y))
            });
        let mut close: Vec<&Solid> = Vec::new();
        // (A solid within `r` of the centre along both of its own sides
        // lies within `r` times the square root of two of it on the map.)
        let reach = r * 1.5;
        let low = DVec3::new(centre.x - reach, lo, centre.y - reach);
        let high = DVec3::new(centre.x + reach, hi, centre.y + reach);
        self.each_near(&sets, low, high, |s| {
            let l = s.to_local(centre);
            if hi > s.y0
                && lo < s.y1
                && l.x > s.min.x - r
                && l.x < s.max.x + r
                && l.y > s.min.y - r
                && l.y < s.max.y + r
            {
                close.push(s);
            }
        });
        !points.iter().any(|&q| {
            close.iter().any(|s| {
                let l = s.to_local(DVec2::new(q.x, q.z));
                q.y > s.y0
                    && q.y < s.y1
                    && l.x > s.min.x
                    && l.x < s.max.x
                    && l.y > s.min.y
                    && l.y < s.max.y
            })
        })
    }

    fn solid_at_with(&self, p: DVec3, doors: bool) -> bool {
        if self.rock_at(p) {
            return true;
        }
        let sets = self.near_at_with(DVec2::new(p.x, p.z), 0.0, p.y, doors);
        let found = sets.iter().flat_map(|x| x.iter()).any(|s| {
            let l = s.to_local(DVec2::new(p.x, p.z));
            p.y > s.y0
                && p.y < s.y1
                && l.x > s.min.x
                && l.x < s.max.x
                && l.y > s.min.y
                && l.y < s.max.y
        });
        found
    }

    /// Rock round the underground's open spaces.
    fn rock_at(&self, p: DVec3) -> bool {
        if self.under.is_none() {
            return false;
        }
        let q = DVec2::new(p.x, p.z);
        self.rock_under(p, self.ground_at(q))
    }

    /// [`Self::rock_at`] for a point whose open ground (`ground_at`) the
    /// caller already has: points one above the other share it.
    fn rock_under(&self, p: DVec3, ground: f64) -> bool {
        let Some(u) = &self.under else {
            return false;
        };
        let q = DVec2::new(p.x, p.z);
        if p.y >= ground - 0.2 {
            return false;
        }
        let deep = self.deep_town(q, p.y);
        let near = !u.near(q, 4.0).is_empty() || deep.is_some_and(|t| t.deep_voids_near(q, 4.0));
        let open = u.open_at(p) || deep.is_some_and(|t| t.deep_open_at(p));
        near && !open
    }

    /// Does anything solid stand on the straight line from `a` to `b`?
    /// Exact for walls however thin (points half a metre apart step over a
    /// 0.2 m inner wall); rock underground, being thick, is sampled.
    pub fn line_blocked(&self, a: DVec3, b: DVec3) -> bool {
        /// The line is looked at in pieces this long (m), each against the
        /// solids near it.
        const PIECE: f64 = 2.0;
        let d = b - a;
        let len = d.length();
        if len < 1e-9 {
            return self.solid_at(a);
        }
        if self.under.is_some() {
            let n = (len / 0.5).ceil() as usize;
            if (1..n).any(|i| self.rock_at(a + d * (i as f64 / n as f64))) {
                return true;
            }
        }
        let pieces = (len / PIECE).ceil().max(1.0) as usize;
        (0..pieces).any(|k| {
            let p0 = a + d * (k as f64 / pieces as f64);
            let p1 = a + d * ((k + 1) as f64 / pieces as f64);
            let mid = (p0 + p1) * 0.5;
            let r = DVec2::new(p1.x - p0.x, p1.z - p0.z).length() * 0.5 + 0.01;
            let sets = self.near_at(DVec2::new(mid.x, mid.z), r, mid.y);
            let mut crossed = false;
            self.each_near(&sets, p0.min(p1), p0.max(p1), |s| {
                crossed = crossed || s.crosses(p0, p1);
            });
            crossed
        })
    }

    /// Is a ground point within `margin` of a building of halls' footprint?
    /// (Their ground floors never break: nothing ploughs through them.)
    pub fn in_halls(&self, q: DVec2, margin: f64) -> bool {
        self.near_colliders(q, margin).into_iter().any(|(_, c)| {
            let Some(plan) = c.plan() else { return false };
            if plan.layout.is_none() {
                return false;
            }
            let s = &plan.site;
            let d = q - s.origin;
            let l = DVec2::new(d.dot(s.along), d.dot(s.inward));
            l.x >= -margin && l.y >= -margin && l.x <= s.size.x + margin && l.y <= s.size.y + margin
        })
    }

    /// The building and floor a point is in, if any.
    pub fn inside(&self, p: DVec3) -> Option<Inside> {
        let q = DVec2::new(p.x, p.z);
        for (i, c) in self.near_colliders(q, 0.0) {
            let Some(plan) = c.plan() else { continue };
            let s = &plan.site;
            let d = q - s.origin;
            let l = DVec2::new(d.dot(s.along), d.dot(s.inward));
            if l.x < 0.0 || l.y < 0.0 || l.x > s.size.x || l.y > s.size.y {
                continue;
            }
            let y = p.y - c.base;
            if let Some(f) = plan
                .floors
                .iter()
                .find(|f| y >= f.elevation - 0.05 && y < f.elevation + f.height)
            {
                if f.outline.min.x <= l.x
                    && l.x <= f.outline.max.x
                    && f.outline.min.y <= l.y
                    && l.y <= f.outline.max.y
                {
                    return Some(Inside {
                        building: i,
                        level: f.level,
                    });
                }
            }
        }
        None
    }

    /// The plan of building `i` (as [`Inside::building`] counts), made on
    /// first use, and the height it stands at.
    pub fn building(&self, i: ColliderId) -> Option<(Arc<BuildingPlan>, f64)> {
        let c = self.find(i)?;
        c.plan().map(|p| (p.clone(), c.base))
    }

    /// Height of the open ground at `p`: the water surface over rivers and
    /// the sea (bridges excepted).
    pub fn ground_at(&self, p: DVec2) -> f64 {
        if let Some(top) = self.plinths.iter().find_map(|l| l.on_plinth(p)) {
            return top;
        }
        if let Some(top) = self.harbour.as_ref().and_then(|h| h.deck_at(p)) {
            return top;
        }
        if let Some(t) = &self.terrain {
            return (t.0)(p).max(self.ground);
        }
        match &self.water {
            Some(w) if w.is_water(p) => hw_gen::water::WATER_LEVEL,
            _ => self.ground,
        }
    }

    /// Height of the open ground for something at height `y` over `p`:
    /// a tunnel's or cavern's floor when it is down in one, else the
    /// ground (or water) surface.
    pub fn ground_for(&self, p: DVec2, y: f64) -> f64 {
        let shallow = self.under.as_ref().and_then(|u| u.floor_for(p, y));
        let deep = self.deep_town(p, y).and_then(|t| t.deep_floor_for(p, y));
        match (shallow, deep) {
            (Some(a), Some(b)) => a.max(b),
            (a, b) => a.or(b).unwrap_or_else(|| self.ground_at(p)),
        }
    }

    /// The lowest underground ceiling above `y` at `p`, if `y` is down in
    /// the underground.
    fn ceiling_for(&self, p: DVec2, y: f64) -> Option<f64> {
        let shallow = self.under.as_ref().and_then(|u| u.ceiling_for(p, y));
        let deep = self.deep_town(p, y).and_then(|t| t.deep_ceiling_for(p, y));
        match (shallow, deep) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        }
    }

    /// The underground, if the town has one.
    pub fn underground(&self) -> Option<&Underground> {
        self.under.as_deref()
    }

    /// Calls `f` with every solid of `sets` that reaches into the box from
    /// `lo` to `hi` (and with some that do not), set by set and in each
    /// set's order.
    fn each_near<'s>(
        &self,
        sets: &'s [SolidSet<'_>],
        lo: DVec3,
        hi: DVec3,
        mut f: impl FnMut(&'s Solid),
    ) {
        let mut some = Vec::new();
        for set in sets {
            match self.indexes.of(set) {
                Some(index) => {
                    index.within(lo, hi, &mut some);
                    some.iter().for_each(|&i| f(&set[i as usize]));
                }
                None => set.iter().for_each(&mut f),
            }
        }
    }

    /// For tests that compare: with `on`, every query goes through every
    /// solid of the sets near it, as it did before big sets had an index.
    pub fn scan_every_solid(&self, on: bool) {
        self.indexes.off.store(on, Ordering::Relaxed);
    }

    /// Height of whatever is under `p` (x, z) no higher than `max_y`.
    pub fn floor_under(&self, p: DVec2, max_y: f64) -> f64 {
        self.floor_under_by(p, max_y, STEP)
    }

    /// [`Obstacles::floor_under`] with `step` as the ledge height that
    /// counts as stepped onto (`max_y` is the highest floor reached).
    fn floor_under_by(&self, p: DVec2, max_y: f64, step: f64) -> f64 {
        // Whether the deep underground matters here is asked once, for the
        // ground and for what stands on it.
        let y = max_y - step;
        let deep = self.deep_at(p, y);
        let ground = self.ground_under(p, y, deep);
        self.floor_over(p, max_y, deep, ground)
    }

    /// The deep underground's solids, when they matter for something at
    /// height `y` over `p`.
    fn deep_at(&self, p: DVec2, y: f64) -> Option<&DeepSolids> {
        self.deep.as_ref().filter(|d| d.town.deep_matters(p, y))
    }

    /// [`Self::ground_for`], for a caller that has asked [`Self::deep_at`].
    fn ground_under(&self, p: DVec2, y: f64, deep: Option<&DeepSolids>) -> f64 {
        let shallow = self.under.as_ref().and_then(|u| u.floor_for(p, y));
        let low = deep.and_then(|d| d.town.deep_floor_for(p, y));
        match (shallow, low) {
            (Some(a), Some(b)) => a.max(b),
            (a, b) => a.or(b).unwrap_or_else(|| self.ground_at(p)),
        }
    }

    /// The floor under `p` no higher than `max_y`: the open `ground` there
    /// ([`Self::ground_under`]) or the top of something standing on it.
    fn floor_over(&self, p: DVec2, max_y: f64, deep: Option<&DeepSolids>, ground: f64) -> f64 {
        let mut best = ground;
        let mut sets = self.near_with(p, 0.0, true);
        if let Some(d) = deep {
            sets.extend(d.near(p, 0.0).into_iter().map(SolidSet::Shared));
        }
        // A floor is a top above the open ground and no higher than `max_y`.
        let low = DVec3::new(p.x, ground.min(max_y), p.y);
        self.each_near(&sets, low, DVec3::new(p.x, max_y, p.y), |s| {
            // Heights first: one that is above, or no higher than what
            // was found, changes nothing.
            if s.y1 > max_y || s.y1 <= best {
                return;
            }
            let l = s.to_local(p);
            if l.x >= s.min.x && l.x <= s.max.x && l.y >= s.min.y && l.y <= s.max.y {
                best = s.y1;
            }
        });
        best
    }

    /// Pushes a body standing at `pos` out of every wall it overlaps; returns
    /// the corrected position and the outward normals of walls it touched.
    fn push_out(&self, mut pos: DVec3, step: f64) -> (DVec3, Vec<DVec2>) {
        /// A pass looks at the solids within the body's radius and this far
        /// of where it began (m); pushed further, it looks at all of them.
        const SLACK: f64 = 1.0;
        let mut normals = Vec::new();
        // A few passes settle corners between neighbouring boxes.
        for _ in 0..3 {
            let mut moved = false;
            let start = DVec2::new(pos.x, pos.z);
            let sets = self.near_at(start, BODY_RADIUS, pos.y);
            let mut push = |s: &Solid, pos: &mut DVec3| {
                // Only walls: the body overlaps the box vertically, is not
                // standing on top of it (or stepping up onto it), and it is not a
                // ceiling just above the head (handled in move_body).
                if pos.y + BODY_HEIGHT <= s.y0
                    || pos.y >= s.y1 - step
                    || s.y0 > pos.y + BODY_HEIGHT - 0.6
                {
                    return;
                }
                let l = s.to_local(DVec2::new(pos.x, pos.z));
                let closest = l.clamp(s.min, s.max);
                let d = l - closest;
                let dist = d.length();
                let push_local = if dist > 1e-9 {
                    if dist >= BODY_RADIUS {
                        return;
                    }
                    d / dist * (BODY_RADIUS - dist)
                } else {
                    // Centre inside the box: leave by the nearest side.
                    let exits = [
                        (l.x - s.min.x, DVec2::new(-1.0, 0.0)),
                        (s.max.x - l.x, DVec2::new(1.0, 0.0)),
                        (l.y - s.min.y, DVec2::new(0.0, -1.0)),
                        (s.max.y - l.y, DVec2::new(0.0, 1.0)),
                    ];
                    let (depth, dir) = exits
                        .iter()
                        .copied()
                        .min_by(|a, b| a.0.total_cmp(&b.0))
                        .expect("four sides");
                    dir * (depth + BODY_RADIUS)
                };
                let push = s.along * push_local.x + s.inward * push_local.y;
                pos.x += push.x;
                pos.z += push.y;
                normals.push(push.normalize_or_zero());
                moved = true;
            };
            // The solids are met in their order, as each push moves the
            // body for the next. A big set's index gives those by where
            // the pass began; once the body is pushed out of that reach,
            // the rest are gone through one by one.
            let reach = BODY_RADIUS + SLACK;
            let low = DVec3::new(start.x - reach, pos.y, start.y - reach);
            let high = DVec3::new(start.x + reach, pos.y + BODY_HEIGHT, start.y + reach);
            let mut near = Vec::new();
            let mut far = false;
            for set in &sets {
                let Some(index) = (!far).then(|| self.indexes.of(set)).flatten() else {
                    set.iter().for_each(|s| push(s, &mut pos));
                    continue;
                };
                index.within(low, high, &mut near);
                for &i in &near {
                    push(&set[i as usize], &mut pos);
                    let gone = (DVec2::new(pos.x, pos.z) - start).abs().max_element();
                    if gone > SLACK {
                        far = true;
                        set[i as usize + 1..].iter().for_each(|s| push(s, &mut pos));
                        break;
                    }
                }
            }
            if !moved {
                break;
            }
        }
        (pos, normals)
    }

    /// Moves a body by its velocity for `dt` seconds: walls stop it, roofs
    /// and ledges catch it, gravity is the caller's business.
    ///
    /// A body that stands on something and is not rising keeps its feet on
    /// the ground going down a slope, a kerb or a stair (down to [`STEP`]),
    /// as it steps up the same height: it only leaves the ground where the
    /// ground really drops away. Clear `grounded` first to move freely (flight).
    pub fn move_body(&self, body: &mut Body, dt: f64) {
        self.advance(body, dt, false);
    }

    /// [`Obstacles::move_body`] for a person on foot (a hero): walking into
    /// a ledge up to [`STEP_UP`] high climbs onto it at [`CLIMB_SPEED`]
    /// instead of stopping there, so a doorway raised off the street can be
    /// entered. Only a body that stands on something and is not rising
    /// climbs: a falling or jumping one meets walls as before, and a ledge
    /// is only climbed where the body's own spot stands on it, so a facade
    /// with a ledge higher than [`STEP_UP`] above the next one is no ladder.
    pub fn walk_body(&self, body: &mut Body, dt: f64) {
        self.advance(body, dt, true);
    }

    fn advance(&self, body: &mut Body, dt: f64, can_climb: bool) {
        // Sub-steps keep fast bodies from passing through thin walls.
        let travel = body.vel.length() * dt;
        let steps = ((travel / (BODY_RADIUS * 0.8)).ceil() as usize).clamp(1, 32);
        let h = dt / steps as f64;
        let mut on_ground = body.grounded;
        body.grounded = false;
        for _ in 0..steps {
            let mut next = body.pos + body.vel * h;
            let climbing = can_climb && on_ground && body.vel.y <= 0.0;
            let step = if climbing { STEP_UP } else { STEP };
            let (pushed, normals) = self.push_out(next, step);
            next = pushed;
            for n in normals {
                let n3 = DVec3::new(n.x, 0.0, n.y);
                let into = body.vel.dot(n3);
                if into < 0.0 {
                    body.vel -= n3 * into;
                }
            }
            // Quay walls: the bank stands too high to step onto from the water.
            let q = DVec2::new(next.x, next.z);
            let ref_y = body.pos.y.max(next.y);
            let bank = |at: DVec2| self.ground_for(at, ref_y) > ref_y + step;
            // The ground at the spot is asked once: for the bank here, and
            // for the floor below when nothing moved the body since.
            let deep = self.deep_at(q, ref_y);
            let ground = self.ground_under(q, ref_y, deep);
            if ground > ref_y + step {
                // The bank is a wall: slide along it (the move less its
                // part into the wall, the wall's direction found from
                // which way the bank lies round the spot) instead of
                // stopping dead, or a body pressed to a tunnel's side
                // could never walk along it.
                let (from, mv) = (
                    DVec2::new(body.pos.x, body.pos.z),
                    q - DVec2::new(body.pos.x, body.pos.z),
                );
                let mut n = DVec2::ZERO;
                for d in BANK_PROBES {
                    if bank(from + d * 0.3) || bank(q + d * 0.3) {
                        n += d;
                    }
                }
                let n = n.normalize_or_zero();
                let slid = mv - n * mv.dot(n).max(0.0);
                // A body at the wall's very edge slides along it with a
                // little room to spare (the edge itself is the bank's
                // side, so a move exactly along it would still end on it).
                let to = [0.0, 0.03, 0.1]
                    .into_iter()
                    .map(|back| from + slid - n * back)
                    .find(|t| n != DVec2::ZERO && slid.length() > 1e-9 && !bank(*t));
                if let Some(to) = to {
                    next.x = to.x;
                    next.z = to.y;
                    let into = body.vel.x * n.x + body.vel.z * n.y;
                    if into > 0.0 {
                        body.vel.x -= n.x * into;
                        body.vel.z -= n.y * into;
                    }
                } else {
                    next.x = body.pos.x;
                    next.z = body.pos.z;
                    body.vel.x = 0.0;
                    body.vel.z = 0.0;
                }
            }
            // Ceilings stop a rising body.
            if body.vel.y > 0.0 {
                let head = next.y + BODY_HEIGHT;
                let q = DVec2::new(next.x, next.z);
                for s in self
                    .near_at(q, 0.0, body.pos.y)
                    .iter()
                    .flat_map(|x| x.iter())
                {
                    let l = s.to_local(q);
                    let over = l.x >= s.min.x && l.x <= s.max.x && l.y >= s.min.y && l.y <= s.max.y;
                    if over && s.y0 >= body.pos.y + BODY_HEIGHT - 0.6 && head > s.y0 {
                        next.y = s.y0 - BODY_HEIGHT;
                        body.vel.y = 0.0;
                    }
                }
                // And so do tunnel and cavern roofs.
                if let Some(c) = self.ceiling_for(q, body.pos.y) {
                    if head > c {
                        next.y = (c - BODY_HEIGHT).max(body.pos.y);
                        body.vel.y = 0.0;
                    }
                }
            }
            // Land on whatever is below, stepping up small ledges.
            let (at, max_y) = (DVec2::new(next.x, next.z), next.y.max(body.pos.y) + step);
            let floor = if at == q && max_y - step == ref_y {
                self.floor_over(at, max_y, deep, ground)
            } else {
                self.floor_under_by(at, max_y, step)
            };
            // Stepping down: still on the ground if it is no more than a
            // step below the feet.
            let step_down = on_ground && body.vel.y <= 0.0 && next.y - floor <= STEP;
            on_ground = next.y <= floor || step_down;
            if on_ground {
                next.y = floor;
                // A real ledge is climbed, not jumped: rise at a set speed
                // (the feet stay on the ground for the prediction and
                // animation; walls still push the body out meanwhile).
                if climbing && floor - body.pos.y > CLIMB_FROM {
                    next.y = (body.pos.y + CLIMB_SPEED * h).min(floor);
                }
                body.vel.y = body.vel.y.max(0.0);
                body.grounded = true;
            }
            body.pos = next;
        }
    }
}

/// The boxes for one solid part: a box as it is, a disc as a few
/// rectangles inside its circle (their union reaches 98% of the radius
/// every way round).
pub fn solids_of(f: &Footprint) -> Vec<Solid> {
    match *f {
        Footprint::Box {
            at,
            dir,
            half,
            y0,
            y1,
        } => {
            let inward = dir;
            let along = DVec2::new(dir.y, -dir.x);
            vec![Solid {
                origin: at - along * half.x - inward * half.y,
                along,
                inward,
                min: DVec2::ZERO,
                max: half * 2.0,
                y0,
                y1,
            }]
        }
        Footprint::Disc { at, r, y0, y1 } => (0..4)
            .map(|k| {
                let a = (k as f64 + 0.5) * std::f64::consts::FRAC_PI_8;
                let (hx, hz) = (r * hw_core::det::cos(a), r * hw_core::det::sin(a));
                Solid {
                    origin: at - DVec2::new(hx, hz),
                    along: DVec2::X,
                    inward: DVec2::Y,
                    min: DVec2::ZERO,
                    max: DVec2::new(hx, hz) * 2.0,
                    y0,
                    y1,
                }
            })
            .collect(),
    }
}

fn lo_of(c: &[DVec2]) -> DVec2 {
    c.iter().fold(DVec2::splat(f64::MAX), |a, c| a.min(*c))
}

fn hi_of(c: &[DVec2]) -> DVec2 {
    c.iter().fold(DVec2::splat(f64::MIN), |a, c| a.max(*c))
}

/// The solids of one building, from its plan.
pub fn building_solids(plan: &BuildingPlan, base: f64) -> Vec<Solid> {
    let site = &plan.site;
    let mut out = Vec::new();
    let mut push = |r: Rect, y0: f64, y1: f64| {
        if r.size().x > 1e-6 && r.size().y > 1e-6 && y1 > y0 {
            out.push(Solid {
                origin: site.origin,
                along: site.along,
                inward: site.inward,
                min: r.min,
                max: r.max,
                y0,
                y1,
            });
        }
    };
    // From building (x, z) into the town's frame; spiral steps stand at
    // their own angles.
    let in_town = |shape: &Footprint| -> Vec<Solid> {
        let turn = |v: DVec2| site.along * v.x + site.inward * v.y;
        solids_of(shape)
            .into_iter()
            .map(|s| Solid {
                origin: site.origin + turn(s.origin),
                along: turn(s.along),
                inward: turn(s.inward),
                y0: base + s.y0,
                y1: base + s.y1,
                ..s
            })
            .collect()
    };
    // A building of halls: the very parts it is drawn from (floors, walls
    // round their doorways, stairs step by step, rails, columns, shafts),
    // and the roof on top of them.
    if let Some(parts) = plan.solids() {
        // But the lifts' landing doors, which open and shut with their
        // cars (`crate::lifts`).
        let furniture = plan.furniture();
        let shapes = parts
            .iter()
            .filter(|p| p.part != hw_gen::layout::solid::Part::LiftDoor)
            .map(|p| p.shape)
            .chain(furniture.iter().filter_map(|i| i.footprint()))
            .chain(plan.roof_footprints());
        for shape in shapes {
            out.extend(in_town(&shape));
        }
        return out;
    }
    let n = plan.floors.len();
    for (k, f) in plan.floors.iter().enumerate() {
        let y = base + f.elevation;
        let top = if k + 1 < n {
            y + f.height - SLAB
        } else {
            y + f.height
        };
        // The slab under this floor covers the floor below (its terrace too).
        // (No hole for a lift: nothing floats a body up a shaft. The floors
        // of these old-style buildings are sealed like a house's; every
        // building people can go up in is one of halls, with real stairs.)
        if k > 0 {
            push(plan.floors[k - 1].outline, y - SLAB, y);
        } else {
            // The ground floor stands on its own slab at the building's
            // base, as drawn, not on the ground under it.
            push(f.outline, y - SLAB, y);
        }
        // Walls: every room edge, minus the doors on it. Shared edges come
        // twice; that is harmless for collision.
        for (ri, room) in f.rooms.iter().enumerate() {
            let r = room.rect;
            let edges = [
                (true, r.min.y, r.min.x, r.max.x),
                (true, r.max.y, r.min.x, r.max.x),
                (false, r.min.x, r.min.y, r.max.y),
                (false, r.max.x, r.min.y, r.max.y),
            ];
            for (along_x, fixed, t0, t1) in edges {
                let outer = if along_x {
                    (fixed - f.outline.min.y).abs() < 1e-6 || (fixed - f.outline.max.y).abs() < 1e-6
                } else {
                    (fixed - f.outline.min.x).abs() < 1e-6 || (fixed - f.outline.max.x).abs() < 1e-6
                };
                let mut gaps: Vec<(f64, f64)> = f
                    .doors
                    .iter()
                    .filter(|d| (d.a == ri || d.b == Some(ri)) && d.along_x == along_x)
                    .filter(|d| (if along_x { d.at.y } else { d.at.x } - fixed).abs() < 1e-6)
                    .map(|d| {
                        let c = if along_x { d.at.x } else { d.at.y };
                        (c - d.size.x * 0.5, c + d.size.x * 0.5)
                    })
                    .collect();
                gaps.sort_by(|a, b| a.0.total_cmp(&b.0));
                let half = if outer { OUTER_WALL } else { INNER_WALL } * 0.5;
                let mut t = t0;
                let mut pieces = Vec::new();
                for (g0, g1) in gaps {
                    if g0 > t {
                        pieces.push((t, g0.min(t1)));
                    }
                    t = t.max(g1);
                }
                if t < t1 {
                    pieces.push((t, t1));
                }
                for (a, b) in pieces {
                    if b - a < 0.05 {
                        continue;
                    }
                    let rect = if along_x {
                        Rect::from_xz(a, fixed - half, b, fixed + half)
                    } else {
                        Rect::from_xz(fixed - half, a, fixed + half, b)
                    };
                    push(rect, y, top);
                }
            }
        }
        if k + 1 == n {
            push(f.outline, y + f.height - SLAB, y + f.height);
        }
    }
    // The roof: decks, parapets and whatever the look puts on top.
    for shape in plan.roof_footprints() {
        out.extend(in_town(&shape));
    }
    out
}

/// A door near a point (see [`Obstacles::doors_near`]).
#[derive(Clone, Debug, PartialEq)]
pub struct DoorAt {
    pub building: ColliderId,
    pub key: u32,
    pub kind: DoorKind,
    /// The doorway's centre on the wall line, at its floor.
    pub at: DVec3,
    /// Into the room its leaves swing into (unit, x and z).
    pub into: DVec2,
    /// Half its width.
    pub half: f64,
    pub open: bool,
    /// From the point asked about, across the ground.
    pub distance: f64,
}

/// Half a door leaf's thickness, for collision (m).
const LEAF_HALF: f64 = 0.03;

/// A building's doors as solids (see [`DoorSolids`]).
fn door_solids(plan: &BuildingPlan, base: f64) -> Vec<DoorSolids> {
    let site = &plan.site;
    let n = plan.floors.len();
    let solid = |a: DVec2, b: DVec2, y0: f64, y1: f64| Solid {
        origin: site.origin,
        along: site.along,
        inward: site.inward,
        min: a.min(b),
        max: a.max(b),
        y0,
        y1,
    };
    plan.door_leaves()
        .into_iter()
        .filter_map(|d| {
            let k = plan.floors.iter().position(|f| f.level == d.level)?;
            let f = &plan.floors[k];
            let y = base + f.elevation;
            let top = if k + 1 < n {
                y + f.height - SLAB
            } else {
                y + f.height
            };
            let back = -d.wall_half;
            let front = d.plane + LEAF_HALF;
            let shut = solid(d.point(-d.half, back), d.point(d.half, front), y, top);
            let open = d
                .leaves
                .iter()
                .map(|l| {
                    solid(
                        l.hinge - d.along * LEAF_HALF,
                        l.hinge + l.open * l.width + d.along * LEAF_HALF,
                        y,
                        y + d.height,
                    )
                })
                .collect();
            let mut fixed: Vec<Solid> = d
                .panes
                .iter()
                .map(|&(a, b)| solid(d.point(a, back), d.point(b, front), y, top))
                .collect();
            // Over the leaves: glass or the wall's lintel.
            if top - (y + d.height) > 0.02 {
                fixed.push(solid(
                    d.point(-d.half, back),
                    d.point(d.half, front),
                    y + d.height,
                    top,
                ));
            }
            Some(DoorSolids {
                key: d.key,
                shut,
                open,
                fixed,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "daily (gameplay): scripts/check.sh --daily, and CI's first run of the day"]
    fn rivers_are_water_and_their_banks_too_high_to_step_onto() {
        let city = CityPlan::generate(hw_core::Seed(1), &hw_gen::city::CityParams::default());
        let o = Obstacles::from_city(&city, &[], 0.0, 0.0);
        let river = &city.water.rivers[0];
        let (a, b) = (
            river.pts[river.pts.len() / 2],
            river.pts[river.pts.len() / 2 + 1],
        );
        let dir = (b - a).normalize();
        let side = dir.perp();
        // Mid-river, away from any bridge.
        let mut mid = a.lerp(b, 0.5);
        for k in 0..40 {
            let p = a.lerp(b, k as f64 / 40.0);
            if o.ground_at(p) < 0.0 {
                mid = p;
                break;
            }
        }
        assert_eq!(o.ground_at(mid), hw_gen::water::WATER_LEVEL);
        let bank = mid + side * (river.width * 0.5 + 5.0);
        assert_eq!(o.ground_at(bank), 0.0);
        // Swim towards the bank: the quay wall stops the body.
        let mut body = Body {
            pos: DVec3::new(mid.x, hw_gen::water::WATER_LEVEL, mid.y),
            vel: DVec3::new(side.x, 0.0, side.y) * 5.0,
            grounded: true,
        };
        for _ in 0..200 {
            body.vel = DVec3::new(side.x, body.vel.y - 9.8 / 30.0, side.y) * 1.0;
            body.vel.x *= 5.0;
            body.vel.z *= 5.0;
            o.move_body(&mut body, 1.0 / 30.0);
        }
        assert!(body.pos.y < -3.0, "climbed the quay: {:?}", body.pos);
        let reached = DVec2::new(body.pos.x, body.pos.z).distance(mid);
        assert!(reached < river.width * 0.5 + 1.0, "went {reached} m");
    }

    /// Runs east for `ticks` ticks with the hero's own movement code;
    /// returns the ticks it was off the ground and where it ended.
    fn run_east(o: &Obstacles, moves: crate::Moves, boost: bool, ticks: usize) -> (usize, DVec3) {
        let x0 = -2.0;
        let mut b = Body {
            pos: DVec3::new(x0, o.floor_under(DVec2::new(x0, 0.0), 50.0), 0.0),
            vel: DVec3::ZERO,
            grounded: true,
        };
        let input = hw_net::InputState {
            move_x: 1.0,
            boost,
            ..Default::default()
        };
        let mut air = 0;
        for _ in 0..ticks {
            crate::step_moving(&mut b, input, o, moves);
            if !b.grounded {
                air += 1;
            }
        }
        (air, b.pos)
    }

    const SPEEDSTER: crate::Moves = crate::Moves {
        speed: true,
        ..crate::Moves::ON_FOOT
    };

    /// A downhill run, a kerb, a flight of stairs down: the hero never
    /// leaves the ground (the client would show a fall).
    #[test]
    fn running_down_slopes_kerbs_and_stairs_stays_grounded() {
        // Slopes, from a gentle street to a steep hill, on foot and at super speed.
        for grade in [0.02, 0.05, 0.1, 0.2, 0.35] {
            let mut o = Obstacles::flat(-1000.0);
            o.terrain = Some(Terrain(Arc::new(move |p: DVec2| -p.x * grade)));
            for (moves, boost) in [
                (crate::Moves::ON_FOOT, false),
                (SPEEDSTER, false),
                (SPEEDSTER, true),
            ] {
                let (air, end) = run_east(&o, moves, boost, 90);
                assert_eq!(
                    air, 0,
                    "grade {grade}, {moves:?} boost {boost}: {air} ticks off the ground"
                );
                assert!(end.x > 15.0, "did not run: {end}");
                assert!((end.y - o.ground_at(DVec2::new(end.x, end.z))).abs() < 1e-9);
            }
        }
        // A pavement with a kerb down to the road, and a flight of stairs
        // down from a terrace: 15 cm, then twelve 18 cm steps.
        let mut o = Obstacles::flat(0.0);
        let mut slab = |x0: f64, x1: f64, top: f64| {
            o.add(Solid {
                origin: DVec2::new(x0, -20.0),
                along: DVec2::X,
                inward: DVec2::Y,
                min: DVec2::ZERO,
                max: DVec2::new(x1 - x0, 40.0),
                y0: -1.0,
                y1: top,
            })
        };
        let top = 12.0 * 0.18;
        slab(-10.0, 2.0, top);
        for k in 0..12 {
            let x = 2.0 + k as f64 * 0.3;
            slab(x, x + 0.3, top - (k + 1) as f64 * 0.18 + 0.15);
        }
        slab(5.6, 10.0, 0.15);
        for (moves, boost) in [
            (crate::Moves::ON_FOOT, false),
            (SPEEDSTER, false),
            (SPEEDSTER, true),
        ] {
            let (air, end) = run_east(&o, moves, boost, 90);
            assert_eq!(
                air, 0,
                "{moves:?} boost {boost}: {air} ticks off the ground"
            );
            assert!(
                end.x > 12.0 && end.y == 0.0,
                "did not reach the road: {end}"
            );
        }
    }

    /// Stepping down is only for small drops: off a real ledge the hero
    /// falls, and a jump downhill still leaves the ground.
    #[test]
    fn a_ledge_or_a_jump_still_leaves_the_ground() {
        let mut o = Obstacles::flat(0.0);
        o.add(Solid {
            origin: DVec2::new(-10.0, -20.0),
            along: DVec2::X,
            inward: DVec2::Y,
            min: DVec2::ZERO,
            max: DVec2::new(10.0, 40.0),
            y0: 0.0,
            y1: 2.0,
        });
        let (air, end) = run_east(&o, crate::Moves::ON_FOOT, false, 30);
        assert!(
            air >= 5,
            "stuck to the ground off a 2 m ledge ({air} ticks in the air)"
        );
        assert_eq!(end.y, 0.0);

        let mut o = Obstacles::flat(-1000.0);
        o.terrain = Some(Terrain(Arc::new(|p: DVec2| -p.x * 0.1)));
        let mut b = Body {
            pos: DVec3::new(0.0, 0.0, 0.0),
            vel: DVec3::new(7.0, 0.0, 0.0),
            grounded: true,
        };
        let jump = hw_net::InputState {
            move_x: 1.0,
            jump: true,
            ..Default::default()
        };
        crate::step_moving(&mut b, jump, &o, crate::Moves::ON_FOOT);
        assert!(
            !b.grounded && b.vel.y > 0.0,
            "the jump did not leave the ground"
        );
    }

    fn one_box() -> Obstacles {
        let mut o = Obstacles::flat(0.0);
        o.add(Solid {
            origin: DVec2::ZERO,
            along: DVec2::X,
            inward: DVec2::Y,
            min: DVec2::new(0.0, 0.0),
            max: DVec2::new(10.0, 10.0),
            y0: 0.0,
            y1: 12.0,
        });
        o
    }

    #[test]
    fn walls_stop_a_runner() {
        let o = one_box();
        let mut b = Body {
            pos: DVec3::new(-3.0, 0.0, 5.0),
            vel: DVec3::new(7.0, 0.0, 0.0),
            grounded: true,
        };
        for _ in 0..60 {
            o.move_body(&mut b, 1.0 / 30.0);
        }
        assert!(b.pos.x <= -BODY_RADIUS + 1e-6, "went through: {}", b.pos);
        assert!(b.vel.x.abs() < 1e-9);
    }

    #[test]
    #[ignore = "daily (gameplay): scripts/check.sh --daily, and CI's first run of the day"]
    fn sliding_along_a_wall_keeps_the_sideways_part() {
        let o = one_box();
        let mut b = Body {
            pos: DVec3::new(-1.0, 0.0, 2.0),
            vel: DVec3::new(5.0, 0.0, 3.0),
            grounded: true,
        };
        for _ in 0..10 {
            o.move_body(&mut b, 1.0 / 30.0);
        }
        assert!(b.pos.z > 2.5, "no slide: {}", b.pos);
    }

    #[test]
    fn falling_onto_a_roof_lands_on_it() {
        let o = one_box();
        let mut b = Body {
            pos: DVec3::new(5.0, 20.0, 5.0),
            vel: DVec3::new(0.0, -10.0, 0.0),
            grounded: false,
        };
        for _ in 0..60 {
            o.move_body(&mut b, 1.0 / 30.0);
        }
        assert_eq!(b.pos.y, 12.0);
        assert!(b.grounded);
    }

    #[test]
    fn a_fast_body_does_not_tunnel() {
        let mut o = Obstacles::flat(0.0);
        o.add(Solid {
            origin: DVec2::ZERO,
            along: DVec2::X,
            inward: DVec2::Y,
            min: DVec2::new(0.0, -50.0),
            max: DVec2::new(0.3, 50.0),
            y0: 0.0,
            y1: 30.0,
        });
        let mut b = Body {
            pos: DVec3::new(-2.0, 1.0, 0.0),
            vel: DVec3::new(300.0, 0.0, 0.0),
            grounded: false,
        };
        o.move_body(&mut b, 1.0 / 30.0);
        assert!(b.pos.x < 0.0, "tunnelled to {}", b.pos);
    }

    /// The new interiors hold a body: in at the entrance, and up every
    /// flight of every stair onto the floor it leads to.
    #[test]
    fn a_body_walks_into_an_office_and_up_its_stairs() {
        use hw_core::Seed;
        use hw_gen::layout::office::plan_scheme;
        use hw_gen::layout::solid::pieces;
        use hw_gen::layout::{Flight, LinkKind, Scheme};
        fn walk(o: &Obstacles, b: &mut Body, to: DVec2, secs: f64) {
            for _ in 0..(secs * 30.0) as usize {
                let d = to - DVec2::new(b.pos.x, b.pos.z);
                if d.length() < 0.15 {
                    break;
                }
                let v = d.normalize() * 4.0;
                let fall = if b.grounded {
                    0.0
                } else {
                    b.vel.y - 9.8 / 30.0
                };
                b.vel = DVec3::new(v.x, fall, v.y);
                o.move_body(b, 1.0 / 30.0);
            }
        }
        let mut flights = 0;
        for (k, scheme) in [Scheme::Atrium, Scheme::GrandHall, Scheme::SplitLevel]
            .into_iter()
            .enumerate()
        {
            for seed in 0..4u64 {
                let Some(l) =
                    plan_scheme(Seed(seed * 7 + k as u64), DVec2::new(56.0, 52.0), 5, scheme)
                else {
                    continue;
                };
                let mut o = Obstacles::flat(0.0);
                o.add_all(
                    pieces(&l)
                        .iter()
                        .flat_map(|p| solids_of(&p.shape))
                        .collect(),
                );
                // In at the front door.
                let door = l
                    .links
                    .iter()
                    .find(|k| k.kind == LinkKind::Entrance)
                    .expect("an entrance");
                let mut b = Body {
                    pos: DVec3::new(door.at.x, 0.0, door.at.y - 3.0),
                    grounded: true,
                    ..Body::default()
                };
                walk(&o, &mut b, door.at + DVec2::Y * 3.0, 3.0);
                assert!(b.pos.z > door.at.y + 2.5, "{scheme:?}: stopped at the door");
                assert!(
                    b.pos.y.abs() < 0.1,
                    "{scheme:?}: the lobby floor is at {}",
                    b.pos.y
                );
                for st in &l.stairs {
                    for f in &st.flights {
                        // Points up the middle of the flight, from a step
                        // before its foot to a step past its head.
                        let path: Vec<DVec2> = match *f {
                            Flight::Straight {
                                from, dir, risers, ..
                            } => {
                                let a = DVec2::new(from.x, from.z);
                                vec![a - dir * 0.7, a + dir * (Flight::run(risers) + 0.7)]
                            }
                            Flight::Arc {
                                centre,
                                r_in,
                                r_out,
                                a0,
                                sweep,
                                ..
                            } => {
                                let r = (r_in + r_out) * 0.5;
                                let over = 0.7 / r * sweep.signum();
                                (0..=24)
                                    .map(|i| {
                                        let a = a0 - over + (sweep + 2.0 * over) * i as f64 / 24.0;
                                        centre + hw_core::det::dir2(a) * r
                                    })
                                    .collect()
                            }
                        };
                        let mut b = Body {
                            pos: DVec3::new(path[0].x, f.y0(), path[0].y),
                            grounded: true,
                            ..Body::default()
                        };
                        for p in &path[1..] {
                            walk(&o, &mut b, *p, 20.0);
                        }
                        let end = *path.last().expect("a path");
                        assert!(
                            DVec2::new(b.pos.x, b.pos.z).distance(end) < 0.3
                                && (b.pos.y - f.y1()).abs() < 0.05,
                            "{scheme:?} {:?}: a flight from {:.1} to {:.1} left the body at {:?}, wanted {end:?}, flight {f:?}",
                            st.kind,
                            f.y0(),
                            f.y1(),
                            b.pos
                        );
                        flights += 1;
                    }
                }
            }
        }
        assert!(flights > 40, "{flights} flights climbed");
    }

    /// A hero on foot holding `move_x` for `ticks` ticks (the movement code the
    /// game runs).
    fn walk_east(o: &Obstacles, b: &mut Body, ticks: usize) -> f64 {
        let input = hw_net::InputState {
            move_x: 1.0,
            ..Default::default()
        };
        let mut top = b.pos.y;
        for _ in 0..ticks {
            crate::step_moving(b, input, o, crate::Moves::ON_FOOT);
            top = top.max(b.pos.y);
        }
        top
    }

    fn sill_world(sill: f64) -> Obstacles {
        // A floor slab `sill` high with a wall on it: a doorway in the wall,
        // a wall along the same line elsewhere.
        let mut o = Obstacles::flat(0.0);
        let solid = |min: DVec2, max: DVec2, y0: f64, y1: f64| Solid {
            origin: DVec2::ZERO,
            along: DVec2::X,
            inward: DVec2::Y,
            min,
            max,
            y0,
            y1,
        };
        o.add(solid(
            DVec2::new(0.0, -10.0),
            DVec2::new(10.0, 10.0),
            0.0,
            sill,
        ));
        for (z0, z1) in [(-10.0, -1.0), (1.0, 10.0)] {
            o.add(solid(
                DVec2::new(0.0, z0),
                DVec2::new(0.3, z1),
                sill,
                sill + 3.0,
            ));
        }
        o
    }

    /// A doorway whose sill stands up to a metre off the street can be
    /// walked into: the hero climbs it, not in one jump.
    #[test]
    fn a_hero_walks_up_into_a_raised_doorway() {
        for sill in [0.2, 0.5, 0.8, 0.95] {
            let o = sill_world(sill);
            let mut b = Body {
                pos: DVec3::new(-3.0, 0.0, 0.0),
                grounded: true,
                ..Body::default()
            };
            let input = hw_net::InputState {
                move_x: 1.0,
                ..Default::default()
            };
            let mut worst_rise = 0.0f64;
            for _ in 0..40 {
                let y = b.pos.y;
                crate::step_moving(&mut b, input, &o, crate::Moves::ON_FOOT);
                worst_rise = worst_rise.max(b.pos.y - y);
                assert!(b.grounded || b.pos.y == y, "left the ground at the sill");
            }
            assert!(b.pos.x > 4.0, "sill {sill}: stopped at x {}", b.pos.x);
            assert!((b.pos.y - sill).abs() < 1e-9, "sill {sill}: y {}", b.pos.y);
            if sill > 0.5 {
                // A scramble, not a teleport.
                assert!(
                    worst_rise <= CLIMB_SPEED * crate::DT + 1e-6,
                    "sill {sill}: rose {worst_rise} m in a tick"
                );
            }
        }
    }

    /// Higher than a metre is still a wall, and a body in the air, or the
    /// world's own `move_body`, does not step up.
    #[test]
    fn a_ledge_higher_than_a_metre_stays_a_wall() {
        let o = sill_world(1.3);
        let mut b = Body {
            pos: DVec3::new(-3.0, 0.0, 0.0),
            grounded: true,
            ..Body::default()
        };
        let top = walk_east(&o, &mut b, 90);
        assert!(b.pos.x < 0.0 && top < 0.01, "climbed 1.3 m: {:?}", b.pos);
    }

    /// Every street door can be reached on foot from the street: where it
    /// stands high over the pavement, up the stairs along the facade
    /// (`hw_gen::stoop`); where it does not, straight in.
    #[test]
    fn every_street_door_can_be_reached_on_foot_from_the_street() {
        use hw_core::Seed;
        use hw_gen::urban::world::TownWorld;
        use hw_gen::urban::TownParams;
        let w = Arc::new(TownWorld::generate(
            Seed(1),
            TownParams::sample(Seed(1), 20_000.0),
        ));
        let ground = w.clone();
        let o = Obstacles::from_town(&w, Terrain(Arc::new(move |p| ground.ground(p))));
        let (mut tried, mut stairs, mut worst) = (0, 0, 0.0f64);
        let mut failures: Vec<String> = Vec::new();
        for (id, b) in w.everything().buildings.into_iter().step_by(3).take(400) {
            let s = &b.site;
            let plan = BuildingPlan::generate(s);
            let to_world = |p: DVec2| s.origin + s.along * p.x + s.inward * p.y;
            let list = hw_gen::stoop::stoops(&plan, b.base, &|q| w.ground(q));
            let Some(floor) = plan.floors.first() else {
                continue;
            };
            let mid = floor.outline.center();
            let doors: Vec<(usize, &hw_gen::building::Door)> = floor
                .doors
                .iter()
                .enumerate()
                .filter(|(_, d)| d.b.is_none())
                .collect();
            if doors.is_empty() {
                continue;
            }
            o.prefetch(&[DVec3::new(s.origin.x, b.base, s.origin.y)], 80.0);
            for (i, d) in doors {
                // A closed door opens for people who walk up to it.
                o.set_door(id.0, hw_gen::doors::door_key(0, i), true);
                let out = if d.along_x {
                    if d.at.y < mid.y {
                        -DVec2::Y
                    } else {
                        DVec2::Y
                    }
                } else if d.at.x < mid.x {
                    -DVec2::X
                } else {
                    DVec2::X
                };
                // From the pavement in front, or from the foot of the flight.
                let (start, mut path) = match list.iter().find(|st| st.at == d.at) {
                    Some(st) => {
                        stairs += 1;
                        // Up the way the stairs lead, then to the door.
                        let mut up: Vec<DVec2> = st.path.iter().rev().copied().collect();
                        let start = up.remove(0);
                        up.push(st.at + out * 0.8);
                        (start, up)
                    }
                    None => (d.at + out * 2.6, vec![d.at + out * 0.8]),
                };
                // And in through the doorway.
                path.push(d.at - out * 1.2);
                let p0 = to_world(start);
                let mut body = Body {
                    pos: DVec3::new(p0.x, w.ground(p0), p0.y),
                    grounded: true,
                    ..Body::default()
                };
                if o.solid_at(body.pos + DVec3::Y) {
                    continue;
                }
                tried += 1;
                for wp in &path {
                    let to = to_world(*wp);
                    for _ in 0..400 {
                        let dv = to - DVec2::new(body.pos.x, body.pos.z);
                        if dv.length() < 0.2 {
                            break;
                        }
                        let v = dv.normalize() * 4.0;
                        let fall = if body.grounded {
                            0.0
                        } else {
                            body.vel.y - 9.8 / 30.0
                        };
                        body.vel = DVec3::new(v.x, fall, v.y);
                        o.move_body(&mut body, 1.0 / 30.0);
                    }
                }
                let goal = to_world(d.at - out * 1.2);
                let miss = DVec2::new(body.pos.x, body.pos.z).distance(goal);
                let height = (body.pos.y - b.base).abs();
                worst = worst.max(miss);
                if miss > 0.6 || height > 0.5 {
                    let loc = DVec2::new(body.pos.x, body.pos.z) - s.origin;
                    let st = list.iter().find(|st| st.at == d.at);
                    failures.push(format!(
                        "building at {:?}: stopped {miss:.1} m short at {:.2} m (floor {:.2}, ground {:.2}); at local ({:.1}, {:.1}), door {:?} size {:?}, out {out:?}, stoop {:?}, treads {}, size {:?}",
                        s.origin,
                        body.pos.y,
                        b.base,
                        w.ground(to_world(d.at + out)),
                        loc.dot(s.along),
                        loc.dot(s.inward),
                        d.at,
                        d.size,
                        st.map(|x| x.down),
                        st.map_or(0, |x| x.treads.len()),
                        s.size
                    ));
                }
            }
        }
        eprintln!("{tried} doors tried, {stairs} with stairs, worst miss {worst:.2} m");
        assert!(tried > 60, "{tried} doors");
        assert!(
            failures.is_empty(),
            "{} doors unreachable: {:?}",
            failures.len(),
            &failures[..failures.len().min(8)]
        );
    }

    /// Stepping up a ledge must not make a facade a ladder. From every side
    /// of a good number of buildings (on slopes too, on their plinths), a
    /// hero who runs at the wall is never higher, while outside its walls,
    /// than the plinth or one step (what a doorway needs). Inside, the hero
    /// may climb the building's own stairs.
    #[test]
    fn walking_at_facades_does_not_climb_them() {
        use hw_core::Seed;
        use hw_gen::urban::world::TownWorld;
        use hw_gen::urban::TownParams;
        let w = Arc::new(TownWorld::generate(
            Seed(2),
            TownParams::sample(Seed(2), 20_000.0),
        ));
        let (mut tried, mut raised) = (0, 0);
        let mut worst = (0.0f64, String::new());
        for (_, b) in w.everything().buildings.into_iter().step_by(7).take(40) {
            let s = &b.site;
            let plan = BuildingPlan::generate(s);
            let mut o = Obstacles::flat(b.low);
            o.add_all(building_solids(&plan, b.base));
            if b.base > b.low {
                o.add(Solid {
                    origin: s.origin,
                    along: s.along,
                    inward: s.inward,
                    min: DVec2::ZERO,
                    max: s.size,
                    y0: b.low,
                    y1: b.base,
                });
            }
            let centre = s.origin + s.along * (s.size.x * 0.5) + s.inward * (s.size.y * 0.5);
            let half = s.size.x.hypot(s.size.y) * 0.5;
            // Outside the walls: no higher than the plinth, or one step up
            // from the ground where there is none (or it is too high).
            let limit = b.base.max(b.low + STEP_UP) + 0.05;
            let outside = |p: DVec3| {
                let d = DVec2::new(p.x, p.z) - s.origin;
                let (x, z) = (d.dot(s.along), d.dot(s.inward));
                !(0.0..=s.size.x).contains(&x) || !(0.0..=s.size.y).contains(&z)
            };
            for k in 0..24 {
                let dir = hw_core::det::dir2(std::f64::consts::TAU * k as f64 / 24.0);
                // Start well outside, on the ground, facing the middle.
                let from = centre + dir * (half + 2.5);
                let mut body = Body {
                    pos: DVec3::new(from.x, b.low, from.y),
                    grounded: true,
                    ..Body::default()
                };
                if o.solid_at(body.pos + DVec3::Y) {
                    continue;
                }
                let go = -dir;
                let input = hw_net::InputState {
                    move_x: go.x as f32,
                    move_z: go.y as f32,
                    ..Default::default()
                };
                let mut top = body.pos.y;
                for _ in 0..120 {
                    crate::step_moving(&mut body, input, &o, crate::Moves::ON_FOOT);
                    if outside(body.pos) {
                        top = top.max(body.pos.y);
                    }
                    if body.pos.y > b.low + 0.05 {
                        raised += 1;
                        break;
                    }
                }
                tried += 1;
                let over = top - limit;
                if over > worst.0 {
                    worst = (
                        over,
                        format!(
                            "building at {:?}: reached {top:.2} m outside its walls, limit {limit:.2} m, ground {:.2}",
                            s.origin, b.low
                        ),
                    );
                }
            }
        }
        eprintln!("tried {tried}, raised {raised}, worst over entry {worst:?}");
        assert!(tried > 200, "{tried} runs");
        assert!(worst.0 <= 0.0, "a facade was climbed: {}", worst.1);
    }

    /// What the town draws is what stops a body: every prop's solid parts,
    /// the landmarks' towers and stairs, and the plinths as raised ground
    /// that a runner from the low side cannot walk into.
    #[test]
    #[ignore = "daily (gameplay): scripts/check.sh --daily, and CI's first run of the day"]
    fn parapets_are_solid() {
        use hw_core::Seed;
        use hw_gen::urban::world::TownWorld;
        use hw_gen::urban::TownParams;
        let w = Arc::new(TownWorld::generate(
            Seed(3),
            TownParams::sample(Seed(3), 20_000.0),
        ));
        let ground = w.clone();
        let o = Obstacles::from_town(&w, Terrain(Arc::new(move |p| ground.ground(p))));
        let h = DVec2::splat(w.half());
        let parts = w.bridge_parts(&w.everything().roads, -h, h);
        assert!(!parts.bays.is_empty(), "no parapets");
        for b in &parts.bays {
            let c = b.footprint().at();
            assert!(
                o.solid_at(DVec3::new(c.x, b.deck + 0.5, c.y)),
                "the parapet at {c} can be walked through"
            );
        }
        for f in parts.slabs.iter().filter_map(|s| s.pier_footprint()) {
            let c = f.at();
            let y = f.span().1 - 0.2;
            assert!(o.solid_at(DVec3::new(c.x, y, c.y)), "the pier at {c}");
        }
    }

    #[test]
    fn visible_things_are_solid() {
        use hw_core::Seed;
        use hw_gen::urban::world::TownWorld;
        use hw_gen::urban::TownParams;
        let w = Arc::new(TownWorld::generate(
            Seed(1),
            TownParams::sample(Seed(1), 20_000.0),
        ));
        let ground = w.clone();
        let o = Obstacles::from_town(&w, Terrain(Arc::new(move |p| ground.ground(p))));
        let mut solid = 0;
        for (_, p) in &w.everything().props {
            for f in p.footprints() {
                // Each part at its own height (at most 0.3 m up): a
                // shelter's roof is solid up there, not on the pavement
                // under it.
                let c = f.at();
                let (y0, y1) = f.span();
                let y = y0.max(p.y) + (0.5 * (y1 - y0)).min(0.3);
                assert!(
                    o.solid_at(DVec3::new(c.x, y, c.y)),
                    "{:?} at {:?} can be walked through",
                    p.kind,
                    c
                );
                solid += 1;
            }
        }
        assert!(solid > 1000, "{solid} solid parts");
        let l = w.landmarks.first().expect("a landmark");
        for f in l.footprints() {
            let c = f.at();
            let (y0, _) = f.span();
            assert!(o.solid_at(DVec3::new(c.x, y0 + 0.3, c.y)), "{:?}", l.kind);
        }
        // The hospital's walls, roof, tower, pods, desk and couches too.
        let hospital = w
            .landmarks
            .iter()
            .find(|l| l.ward().is_some())
            .expect("a hospital");
        for f in hospital.footprints() {
            let c = f.at();
            let (y0, _) = f.span();
            assert!(
                o.solid_at(DVec3::new(c.x, y0 + 0.1, c.y)),
                "a hospital part at {c:?}, {y0:.1} m up, can be walked through"
            );
        }
        // Molehaven: its gate and signposts on the street, the sign over its
        // ramp, and everything standing in the cavern.
        let u = w.underground();
        let mut mole: Vec<Footprint> = u.signs.iter().flat_map(|s| s.footprints()).collect();
        for e in u.entrances.iter().filter(|e| e.molehaven) {
            mole.extend(hw_gen::urban::molehaven::gate_footprints(e));
        }
        if let Some(c) = &u.cavern {
            mole.extend(c.ramp_sign.iter().flat_map(|s| s.footprints()));
        }
        let layout = hw_gen::urban::underground::molehaven_layout(u).expect("Molehaven");
        mole.extend(layout.footprints());
        // The pump halls, workers' rooms and dens off the tunnels.
        mole.extend(u.rooms.iter().flat_map(|r| r.footprints()));
        assert!(mole.len() > 100, "{} Molehaven parts", mole.len());
        for f in &mole {
            let c = f.at();
            let (y0, y1) = f.span();
            let y = y0 + (0.5 * (y1 - y0)).min(0.3);
            assert!(
                o.solid_at(DVec3::new(c.x, y, c.y)),
                "a Molehaven part at {c:?}, {y:.1} m up, can be walked through"
            );
        }
        // On the plinth the ground is its top.
        let on = l.pos + l.dir * (l.plaza - 0.5);
        assert_eq!(o.ground_at(on), l.base);
        // A runner at the foot of its highest wall stays outside.
        let (out, drop) = (0..32)
            .map(|k| {
                let d = hw_core::det::dir2(std::f64::consts::TAU * k as f64 / 32.0);
                let p = l.pos + d * (l.plaza + 0.6);
                (p, l.base - w.ground(p))
            })
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .unwrap();
        if drop > STEP + 0.1 {
            let inward = (l.pos - out).normalize();
            let mut b = Body {
                pos: DVec3::new(out.x, w.ground(out), out.y),
                vel: DVec3::new(inward.x, 0.0, inward.y) * 6.0,
                grounded: true,
            };
            for _ in 0..30 {
                o.move_body(&mut b, 1.0 / 30.0);
            }
            let p = DVec2::new(b.pos.x, b.pos.z);
            assert!(
                p.distance(l.pos) > l.plaza - 0.01 || b.pos.y >= l.base - 0.01,
                "walked into the plinth's side: {:?}",
                b.pos
            );
        }
    }
}
