//! A town in the game: Engine streams its ground and water from the town's
//! heights ([`TownGround`]), and [`TownView`] keeps the roads and buildings
//! around the camera built, in square cells, full detail close by.

use crate::buildingmesh::Detail;
use crate::citymesh::{add_building_with, Look, MeshBuilder, BLOCK_TOP};
use engine::prelude::*;
use engine::stream::WorldGenerator;
use engine::texgen::GroundLayer;
use glam::{DVec2, DVec3, Vec3};
use hw_gen::building::BuildingPlan;
use hw_gen::urban::greenery::{Greenery, Sward};
use hw_gen::urban::props::PropKind;
use hw_gen::urban::surface::within_strip;
use hw_gen::urban::world::{TownWorld, WorldBuilding, WorldRoad, WATER_LEVEL};
use hw_sim::collision::Inside;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// Edge of one cell of roads and buildings (m).
pub const CELL: f64 = 192.0;
/// Cells are built out to this distance from the camera, and dropped a bit
/// beyond it.
pub const LOAD: f64 = 1300.0;
const UNLOAD: f64 = LOAD + 250.0;
/// Buildings within about this distance of the camera get full detail.
pub const NEAR_DETAIL: f64 = 220.0;
/// Beyond about this distance windows merge into bands.
pub const DISTANT_DETAIL: f64 = 620.0;
/// Buildings within this distance of the cut focus are cut open.
pub const CUT_RADIUS: f64 = 110.0;
/// Faces per mesh, well inside a GPU buffer.
const MESH_FACES: usize = 250_000;
/// A full-detail cell draws its buildings in blocks of this edge (m), a
/// few per cell side, each block twice: in full detail and in far detail.
/// Engine culls (view, hidden behind facades, shadow maps) mesh by mesh, so
/// a block is also what a facade can hide.
const BLOCK: f64 = CELL / BLOCKS_PER_SIDE as f64;
const BLOCKS_PER_SIDE: usize = 3;
/// A block shows its full detail (window frames, sills, piers) while the
/// camera is within this distance of its ground (m), and its far detail
/// (a tenth of the triangles) beyond [`BLOCK_FAR`]. Window frames past
/// that are a pixel or two; the full detail cost two million triangles a
/// frame across the cells around the camera.
const BLOCK_NEAR: f64 = 150.0;
const BLOCK_FAR: f64 = BLOCK_NEAR + 25.0;

/// The town's ground and water for Engine's world streaming, and the woods
/// of the open country, streamed in tiles around the camera.
pub struct TownGround {
    pub town: Arc<TownWorld>,
    pub green: Arc<Greenery>,
    /// The LOD set each tree kind is drawn with (templates the tiles copy).
    pub trees: BTreeMap<PropKind, LodId>,
    /// What each tree kind's crowns look like from afar.
    pub crowns: Crowns,
}

/// The far look of the wild's trees, by kind ([`crate::propview::crowns`]).
pub type Crowns = Arc<BTreeMap<PropKind, engine::stream::FarFoliage>>;

impl TownGround {
    fn world(&self) -> &TownWorld {
        &self.town
    }

    /// True if `p` lies within the town's planned extent (plus a small margin
    /// for edge roads and yards); open countryside outside fast-skips clearance
    /// and sward lookups.
    fn in_town_bounds(&self, p: DVec2) -> bool {
        let bound = self.town.half() + 40.0;
        p.x.abs() <= bound && p.y.abs() <= bound
    }

    /// 0 on roads/pavements/buildings (`clear < 0.35 m`), smoothstepped over
    /// `0.35..0.85 m` to 1 on open grass. Applied to both `ground_cover` and
    /// `wild` since Engine's grass shader computes `max(green, wild)`.
    fn clearance_mask(&self, p: DVec2) -> f32 {
        let (road, other) = self.green.clearances(&self.town, p);
        let clear = road.min(other);
        if clear < 0.35 {
            0.0
        } else if clear < 0.85 {
            let t = ((clear - 0.35) / 0.5) as f32;
            t * t * (3.0 - 2.0 * t)
        } else {
            1.0
        }
    }
}

impl WorldGenerator for TownGround {
    fn height(&self, x: f32, z: f32) -> f32 {
        self.town.ground(DVec2::new(x as f64, z as f64)) as f32
    }

    /// The planet's cover, masked clear of roads, pavements and buildings
    /// inside the town so streamed GPU grass blades never poke through kerbs
    /// or walls.
    fn ground_cover(&self, x: f32, z: f32) -> Option<engine::voxel_terrain::GroundCover> {
        let p = DVec2::new(x as f64, z as f64);
        // The height matters only far above the town: the planet's own
        // ground is near enough there, and cheaper than the town's.
        let (mut green, snow_line) = match self.town.planet() {
            Some(planet) => {
                let c = planet.cover(p, planet.ground(p));
                (c.green as f32, c.snow_line as f32)
            }
            None => (1.0, 2000.0),
        };
        if green > 0.0 && self.in_town_bounds(p) {
            green *= self.clearance_mask(p);
        }
        Some(engine::voxel_terrain::GroundCover {
            green,
            snow_line,
            soil: 0.0,
        })
    }

    /// How wild the grass grows (0 mown lawn .. 1 tall wildflower meadow),
    /// masked clear of roads and buildings inside the town.
    fn wild(&self, x: f32, z: f32) -> f32 {
        let p = DVec2::new(x as f64, z as f64);
        if !self.in_town_bounds(p) {
            return 0.7;
        }
        let base = match self.green.sward_at(&self.town, p) {
            Sward::Lawn => 0.0,
            Sward::Park => 0.25,
            Sward::Rough => 0.45,
            Sward::Meadow => 0.9,
        };
        if base <= 0.0 {
            return 0.0;
        }
        base * self.clearance_mask(p)
    }

    /// The woods beyond the trees drawn one by one, to the horizon.
    fn far_foliage(
        &self,
        x: f32,
        z: f32,
        height: f32,
        _green: f32,
    ) -> Option<engine::stream::FarFoliage> {
        let p = DVec2::new(x as f64, z as f64);
        let stand = self.green.far_stand(&self.town, p, height as f64)?;
        let crown = *self.crowns.get(&stand.kind)?;
        Some(engine::stream::FarFoliage {
            coverage: crown.coverage * stand.cover as f32,
            ..crown
        })
    }

    /// Woods and field trees outside the town.
    fn populate(&self, tile: &mut engine::stream::Tile) -> EngineResult<()> {
        let (lo, hi) = (tile.min(), tile.max());
        let trees = self.green.wild_trees(
            &self.town,
            DVec2::new(lo.x as f64, lo.y as f64),
            DVec2::new(hi.x as f64, hi.y as f64),
        );
        for t in trees {
            if let Some(&model) = self.trees.get(&t.kind) {
                tile.place(model, crate::propview::prop_place(&t));
            }
        }
        Ok(())
    }

    /// The utility tunnels, lift shafts and Molehaven carved out of the rock.
    fn density(&self, p: glam::Vec3, ground: f32) -> f32 {
        crate::deepview::density(self.world(), p, ground)
    }

    /// How far down the underground reaches here: Engine makes the rock
    /// that deep, whatever the land above does.
    fn carved_below(&self, min: glam::Vec2, max: glam::Vec2) -> Option<f32> {
        self.town
            .carved_below(min.as_dvec2(), max.as_dvec2())
            .map(|y| y as f32)
    }

    /// The sea, the town's own water and the lowest reach of its rivers stand
    /// at [`WATER_LEVEL`]: Engine's far sea at that height is all of it to the
    /// horizon, wherever the ground dips below it.
    fn sea(&self) -> Option<engine::water::Sea> {
        // Swell out at sea and waves that break on the open beaches.
        // Harbours, rivers and lakes stay calm: Engine tells them apart.
        Some(
            engine::water::Sea::calm(WATER_LEVEL as f32)
                .with_swell(engine::water::Swell {
                    height: 0.35,
                    period: 7.0,
                    direction_deg: 70.0,
                })
                .with_surf(engine::water::Surf {
                    height: 0.7,
                    period: 7.0,
                }),
        )
    }

    /// Beyond the town a river climbs in pools, each at its own level
    /// (`TownWorld::water_level`); everything else is at the sea's. Only
    /// where water really stands: on dry land there is none, so nothing
    /// below the sea's level fills up (stair wells, shafts, the tunnels and
    /// Molehaven under them).
    fn water_level(&self, x: f32, z: f32) -> Option<f32> {
        self.town
            .water_at(DVec2::new(x as f64, z as f64))
            .map(|l| l as f32)
    }

    /// The springs at the heads of the rivers, so their falls keep running.
    fn water_sources(&self, min: glam::Vec2, max: glam::Vec2) -> Vec<engine::water::WaterSource> {
        let Some(outer) = self.town.outer_rivers() else {
            return Vec::new();
        };
        outer
            .springs(min.as_dvec2(), max.as_dvec2())
            .into_iter()
            .map(|s| engine::water::WaterSource {
                position: glam::Vec3::new(s.at.x as f32, s.level as f32 + 0.5, s.at.y as f32),
                rate: s.flow as f32,
            })
            .collect()
    }

    /// Engine's water fills a window around the camera (simulated, with
    /// flow, waves, foam and refraction) and draws the rest to the horizon:
    /// all the town's water, rivers and lakes included.
    fn has_water(&self) -> bool {
        true
    }
}

type CellKey = (i64, i64);

fn cell_of(p: DVec2) -> CellKey {
    ((p.x / CELL).floor() as i64, (p.y / CELL).floor() as i64)
}

fn cell_centre(k: CellKey) -> DVec2 {
    DVec2::new((k.0 as f64 + 0.5) * CELL, (k.1 as f64 + 0.5) * CELL)
}

fn cell_box(k: CellKey) -> (DVec2, DVec2) {
    (
        DVec2::new(k.0 as f64, k.1 as f64) * CELL,
        DVec2::new(k.0 as f64 + 1.0, k.1 as f64 + 1.0) * CELL,
    )
}

/// How far a building's centre can lie from its district's box (m).
const BUILDING_MARGIN: f64 = 60.0;

/// Is `id` a building of the town's streamed detail (not a landmark or
/// another fixed thing)?
fn town_building(id: u64) -> bool {
    id >> 32 < hw_sim::collision::FIXED >> 32
}

/// The roads and buildings around the camera. Nothing is kept for the
/// whole town: each cell asks the town for the detail on its ground when it
/// comes into range (the town plans it then, or has it ready), and forgets
/// it when it leaves.
pub struct TownView {
    pub world: Arc<TownWorld>,
    /// The buildings of each built cell, by id.
    buildings: BTreeMap<CellKey, Vec<(u64, WorldBuilding)>>,
    /// Plans of the buildings in built cells (they take a moment each).
    plans: BTreeMap<u64, Arc<BuildingPlan>>,
    entities: BTreeMap<CellKey, Vec<EntityId>>,
    /// Detail each built cell was drawn in.
    built: BTreeMap<CellKey, Detail>,
    pub cut_on: bool,
    pub cut_focus: DVec2,
    pub cut_level: u32,
    /// The building and floor our hero is in: drawn open at that floor.
    pub inside: Option<Inside>,
    /// Damaged buildings: Engine draws them breakable instead (see
    /// `damageview`), so the cells leave them out.
    hidden: BTreeSet<u64>,
    /// The lit rooms of the floors drawn open, and what they were for
    /// (see [`Self::room_lamps`]).
    rooms: (Option<RoomsKey>, Vec<engine::lamps::Lamp>),
    /// Places to stand indoors, by the cell that drew them.
    spots: BTreeMap<CellKey, Vec<IndoorSpots>>,
    /// Doors and fixed entrance glass each cell shows (see `doorview`).
    doors: BTreeMap<CellKey, CellDoors>,
    /// Goes up whenever a cell's doors come or go.
    door_generation: u64,
    /// Where grass grows (the lawns drawn in each cell).
    pub green: Arc<Greenery>,
    /// Worker threads drawing cells off the main thread, so a frame never
    /// waits for a cell (one took 40 to 800 ms on the main thread).
    workers: Option<Workers>,
    /// The newest job handed out for each cell: an older one coming back
    /// late (the cut moved again meanwhile) is thrown away.
    stamps: BTreeMap<CellKey, u64>,
    next_stamp: u64,
    /// The buildings each cell's drawing in the world leaves out.
    left_out: BTreeMap<CellKey, Vec<u64>>,
    /// Buildings whose broken copy is still being made: a drawing that
    /// leaves one out waits for it (see [`TownView::hold_for`]).
    held: BTreeSet<u64>,
    /// A finished cell going into the world a few meshes per frame (see
    /// [`Placing`]).
    placing: Option<Placing>,
    /// The blocks of the cells drawn in full detail, each showing its full
    /// or far drawing by the camera's distance (see [`BLOCK_NEAR`]).
    blocks: BTreeMap<CellKey, Vec<Block>>,
    /// Where the camera was at the last update (none yet: blocks show full
    /// detail, for checks and tools that build a piece of the town).
    eyes: Vec<DVec2>,
    /// Every building past the built cells, out to the edge of the view.
    pub skyline: crate::skyline::SkylineView,
}

/// One block of a full-detail cell in the world: both drawings, one of
/// them parked out of sight.
struct Block {
    lo: DVec2,
    hi: DVec2,
    near: Vec<EntityId>,
    far: Vec<EntityId>,
    near_shown: bool,
}

impl Block {
    /// Shows the drawing `near` asks for.
    fn show(&mut self, world: &mut World, near: bool) {
        self.near_shown = near;
        let (on, off) = if near {
            (&self.near, &self.far)
        } else {
            (&self.far, &self.near)
        };
        for &id in on {
            let _ = world.set_place(id, Place::new(0.0, 0.0, 0.0));
        }
        for &id in off {
            let _ = world.set_place(id, Place::new(0.0, PARKED_Y, 0.0));
        }
    }

    /// Whether the full drawing should show with the camera at `eyes`
    /// (keeping what shows now between [`BLOCK_NEAR`] and [`BLOCK_FAR`]).
    fn wants_near(&self, eyes: &[DVec2]) -> bool {
        if eyes.is_empty() {
            return true;
        }
        let d = eyes
            .iter()
            .map(|e| e.clamp(self.lo, self.hi).distance(*e))
            .fold(f64::INFINITY, f64::min);
        d < BLOCK_NEAR || (self.near_shown && d < BLOCK_FAR)
    }
}

/// What a spawned mesh of a cell is.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Part {
    /// Roads, plinths, water, and the buildings of a cell not in full detail.
    Solid,
    /// Lawns: flat, no shadow.
    Flat,
    /// Block `i`'s full drawing.
    Near(usize),
    /// Block `i`'s far drawing.
    Far(usize),
}

/// Meshes of one cell put into the world per frame. Engine uploads each new
/// mesh in the frame after its spawn (about a millisecond each); a whole
/// cell (25 to 40 meshes) at once stopped a frame for 30 to 250 ms.
const MESHES_PER_FRAME: usize = 10;

/// Where a cell's meshes wait, out of sight, until all of them are uploaded:
/// then they move into place together and the old drawing goes in the same
/// frame, so a cell never shows half drawn or twice.
const PARKED_Y: f32 = -100_000.0;

/// A finished cell going into the world over several frames.
struct Placing {
    key: CellKey,
    detail: Detail,
    /// Still to spawn, and what each mesh is.
    meshes: Vec<(PreparedMesh, Part)>,
    /// Spawned so far, parked at [`PARKED_Y`].
    ids: Vec<(EntityId, Part)>,
    /// The blocks' boxes (full-detail cells).
    blocks: Vec<(DVec2, DVec2)>,
    plans: Vec<(u64, Arc<BuildingPlan>)>,
    spots: Vec<IndoorSpots>,
    doors: CellDoors,
    hidden: Vec<u64>,
}

/// The doors and fixed entrance glass of one cell.
#[derive(Default)]
struct CellDoors {
    doors: Vec<crate::doorview::DoorSpot>,
    panes: Vec<crate::doorview::PaneSpot>,
}

/// What one cell needs to be drawn, sent to a worker.
struct CellJob {
    key: CellKey,
    stamp: u64,
    detail: Detail,
    world: Arc<TownWorld>,
    green: Arc<Greenery>,
    roads: Vec<WorldRoad>,
    buildings: Vec<CellBuilding>,
}

struct CellBuilding {
    id: u64,
    building: WorldBuilding,
    /// Its plan, if one was made already (the worker makes the rest).
    plan: Option<Arc<BuildingPlan>>,
    look: Look,
    hidden: bool,
}

/// A cell's meshes, ready to be put into the world.
struct CellMeshes {
    key: CellKey,
    stamp: u64,
    detail: Detail,
    /// Prepared on the worker (`Mesh::prepare`): taking a cell into the
    /// world was 20-60 ms on the main thread when the meshes were built
    /// and their facade maps hashed there.
    solid: Vec<PreparedMesh>,
    /// Full-detail cells: each block's box, full and far drawing.
    blocks: Vec<BlockMeshes>,
    lawns: Vec<PreparedMesh>,
    /// Plans the worker had to make, for the cache.
    plans: Vec<(u64, Arc<BuildingPlan>)>,
    /// Places to stand on the floors drawn open: building, floor, places.
    spots: Vec<IndoorSpots>,
    doors: CellDoors,
    /// The buildings this drawing leaves out (drawn broken instead).
    hidden: Vec<u64>,
}

/// One block's drawings, made on a worker.
struct BlockMeshes {
    lo: DVec2,
    hi: DVec2,
    near: Vec<PreparedMesh>,
    far: Vec<PreparedMesh>,
}

/// The most places on one floor of a building (their number is part of
/// the id of whoever stands there: `Citizens::indoors`).
const INDOOR_PLACES: usize = 256;

/// The places to stand on one building's floor drawn open.
#[derive(Clone, Debug)]
pub struct IndoorSpots {
    pub building: u64,
    pub level: u32,
    pub spots: Vec<crate::citymesh::Spot>,
}

/// Jobs waiting for a worker: redraws (the cut, walking into a building)
/// go in front of the cells streaming in.
#[derive(Default)]
struct Queue {
    jobs: std::collections::VecDeque<CellJob>,
    closed: bool,
}

/// A few threads turning cell jobs into meshes. Dropping it stops them.
struct Workers {
    queue: Arc<(std::sync::Mutex<Queue>, std::sync::Condvar)>,
    done: std::sync::mpsc::Receiver<CellMeshes>,
    busy: BTreeSet<CellKey>,
    count: usize,
}

impl Workers {
    fn start() -> Self {
        let queue = Arc::new((
            std::sync::Mutex::new(Queue::default()),
            std::sync::Condvar::new(),
        ));
        let (tx, done) = std::sync::mpsc::channel();
        // Leave a core or two for the frame itself.
        let count = std::thread::available_parallelism()
            .map_or(2, |n| n.get())
            .saturating_sub(2)
            .clamp(1, 4);
        for _ in 0..count {
            let (queue, tx) = (queue.clone(), tx.clone());
            std::thread::spawn(move || {
                engine::parallel::background_thread();
                loop {
                    let job = {
                        let (lock, ready) = &*queue;
                        let Ok(mut q) = lock.lock() else { return };
                        loop {
                            if q.closed {
                                return;
                            }
                            if let Some(job) = q.jobs.pop_front() {
                                break job;
                            }
                            q = match ready.wait(q) {
                                Ok(q) => q,
                                Err(_) => return,
                            };
                        }
                    };
                    if tx.send(make_cell(job)).is_err() {
                        return;
                    }
                }
            });
        }
        Self {
            queue,
            done,
            busy: BTreeSet::new(),
            count,
        }
    }

    /// Hands out a job; `urgent` ones are drawn before the rest.
    fn send(&mut self, job: CellJob, urgent: bool) {
        self.busy.insert(job.key);
        let (lock, ready) = &*self.queue;
        if let Ok(mut q) = lock.lock() {
            if urgent {
                q.jobs.push_front(job);
            } else {
                q.jobs.push_back(job);
            }
            ready.notify_one();
        }
    }
}

impl Drop for Workers {
    fn drop(&mut self) {
        let (lock, ready) = &*self.queue;
        if let Ok(mut q) = lock.lock() {
            q.closed = true;
            q.jobs.clear();
        }
        ready.notify_all();
    }
}

/// Draws one cell: roads, buildings and lawns. Pure, so it
/// runs on any thread.
fn make_cell(job: CellJob) -> CellMeshes {
    let CellJob {
        key: k,
        stamp,
        detail,
        world,
        green,
        roads,
        buildings,
    } = job;
    let (lo, hi) = cell_box(k);
    let hidden: Vec<u64> = (buildings.iter().filter(|b| b.hidden).map(|b| b.id)).collect();
    let mut solid = Vec::new();
    let mut plans = Vec::new();
    let mut spots = Vec::new();
    let mut doors = CellDoors::default();
    // Roads first, one mesh for the cell.
    let mut b = MeshBuilder::new();
    for r in &roads {
        for run in runs_in(r, k) {
            draw_road(&mut b, &world, r, &run, &roads);
        }
    }
    // Where road ends meet at an angle, a round plate fills the wedges
    // between their square ends; each plate drawn by the cell holding it.
    let joins = hw_gen::urban::surface::road_joins(&roads);
    for j in &joins {
        if cell_of(j.at) == k {
            draw_join(&mut b, &world, &roads, j, &joins);
        }
    }
    // Bridges: slab edges, piers and parapets.
    let parts = world.bridge_parts_in(lo, hi);
    crate::bridgemesh::draw(&mut b, &parts, detail);
    // Full detail: the buildings go into blocks, each drawn in full and in
    // far detail (see BLOCK_NEAR).
    let blocked = detail == Detail::Near;
    let mut blocks: Vec<[MeshBuilder; 2]> = if blocked {
        (0..BLOCKS_PER_SIDE * BLOCKS_PER_SIDE)
            .map(|_| [MeshBuilder::new(), MeshBuilder::new()])
            .collect()
    } else {
        Vec::new()
    };
    let block_of = |p: DVec2| {
        let q = ((p - lo) / BLOCK).floor();
        let side = BLOCKS_PER_SIDE as f64 - 1.0;
        q.y.clamp(0.0, side) as usize * BLOCKS_PER_SIDE + q.x.clamp(0.0, side) as usize
    };
    // Buildings: each drawn at the town's block height, then lifted to
    // its own ground, on a plinth where the ground falls away.
    for cb in buildings {
        let wb = &cb.building;
        let plan = match cb.plan {
            Some(p) => p,
            None => {
                let p = Arc::new(BuildingPlan::generate(&wb.site));
                plans.push((cb.id, p.clone()));
                p
            }
        };
        if !cb.hidden {
            let mut one = MeshBuilder::new();
            // (Insides of buildings of halls: `hallsinside`, round the eye.)
            add_building_with(&mut one, &plan, wb.site.district, cb.look, detail, false);
            let lift = Vec3::new(0.0, (wb.base - BLOCK_TOP) as f32, 0.0);
            if let Look::Cut { level } = cb.look {
                let mut list = std::mem::take(&mut one.spots);
                for s in &mut list {
                    s.place.at.y += lift.y as f64;
                    s.place.via.y += lift.y as f64;
                }
                if !list.is_empty() {
                    spots.push(IndoorSpots {
                        building: cb.id,
                        level: level.min(plan.floors.len().saturating_sub(1) as u32),
                        spots: list,
                    });
                }
            }
            // A building of halls is never cut open: people stand on
            // every one of its floors while it is drawn in full.
            if blocked {
                for (level, places) in plan.standing().into_iter().enumerate() {
                    let to_city = |p: DVec3| wb.site.to_city(DVec3::new(p.x, wb.base + p.y, p.z));
                    let along = |f: DVec2| wb.site.along * f.x + wb.site.inward * f.y;
                    let list: Vec<crate::citymesh::Spot> = places
                        .iter()
                        .take(INDOOR_PLACES)
                        .map(|(room, st)| crate::citymesh::Spot {
                            place: hw_sim::citizens::Place {
                                room: *room,
                                at: to_city(st.at),
                                facing: along(st.face),
                                act: st.act,
                                via: to_city(st.via),
                                door: st.door.map(to_city),
                                climb: st.climb.map(|p| p.map(to_city)),
                                ride: st.ride.map(|mut r| {
                                    // The car's heights in the town's frame.
                                    for y in r.stops.iter_mut().take(r.n) {
                                        *y = to_city(DVec3::new(0.0, *y, 0.0)).y;
                                    }
                                    r
                                }),
                                trips: st.trips.map(|t| {
                                    t.map(|t| hw_sim::citizens::PlaceTrip {
                                        at: to_city(t.at),
                                        facing: along(t.face),
                                        act: t.act,
                                    })
                                }),
                                pair: st.pair,
                                hip: st.hip,
                            },
                        })
                        .collect();
                    if !list.is_empty() {
                        spots.push(IndoorSpots {
                            building: cb.id,
                            level: level as u32,
                            spots: list,
                        });
                    }
                }
            }
            if blocked {
                let [near, far] = &mut blocks[block_of(centre(wb))];
                near.append(one, lift);
                let mut two = MeshBuilder::new();
                add_building_with(
                    &mut two,
                    &plan,
                    wb.site.district,
                    cb.look,
                    Detail::Far,
                    false,
                );
                far.append(two, lift);
            } else {
                b.append(one, lift);
            }
            // Up close, the doors are their own moving leaves.
            if detail == Detail::Near {
                let (d, p) = crate::doorview::door_spots(&plan, cb.id, wb.base, cb.look);
                doors.doors.extend(d);
                doors.panes.extend(p);
            }
        }
        // Stairs up to a street door that stands high over the pavement,
        // in the cells drawn in full detail.
        if blocked {
            let ground = |p: DVec2| world.ground(p);
            for m in &mut blocks[block_of(centre(wb))] {
                crate::stoopview::draw(m, &plan, wb.base, &ground);
            }
        }
        if wb.base - wb.low > 0.05 {
            // The plinth is the building's own base stone.
            let plinth = |m: &mut MeshBuilder| {
                m.tex = Some(crate::facades::facade(&plan).base);
                m.prism(
                    &wb.site.corners(),
                    wb.low - 1.0,
                    wb.base,
                    rgb(150, 142, 128),
                );
                m.tex = None;
            };
            if blocked {
                for m in &mut blocks[block_of(centre(wb))] {
                    plinth(m);
                }
            } else {
                plinth(&mut b);
            }
        }
        if b.face_count() > MESH_FACES {
            solid.extend(std::mem::take(&mut b).finish_parts());
        }
    }
    if !b.is_empty() {
        solid.extend(b.finish_parts());
    }
    let parts = |m: MeshBuilder| -> Vec<PreparedMesh> {
        if m.is_empty() {
            return Vec::new();
        }
        m.finish_parts().into_iter().map(Mesh::prepare).collect()
    };
    let blocks: Vec<BlockMeshes> = blocks
        .into_iter()
        .enumerate()
        .filter(|(_, [near, _])| !near.is_empty())
        .map(|(i, [near, far])| {
            let at =
                lo + DVec2::new((i % BLOCKS_PER_SIDE) as f64, (i / BLOCKS_PER_SIDE) as f64) * BLOCK;
            BlockMeshes {
                lo: at,
                hi: at + DVec2::splat(BLOCK),
                near: parts(near),
                far: parts(far),
            }
        })
        .collect();
    // Lawns and meadows, finer close by.
    // (Across town, past DISTANT_DETAIL, Engine's own green ground is
    // enough under the haze.)
    let step = match detail {
        Detail::Near => 2.0,
        Detail::Far => 5.0,
        Detail::Distant => 0.0,
    };
    let lawns = if step == 0.0 || std::env::var("HW_LAWN").is_ok_and(|v| v == "0") {
        Vec::new()
    } else {
        crate::lawnmesh::lawn(&world, &green, lo, hi, step)
    };
    CellMeshes {
        key: k,
        stamp,
        detail,
        solid: solid.into_iter().map(Mesh::prepare).collect(),
        blocks,
        lawns: lawns.into_iter().map(Mesh::prepare).collect(),
        plans,
        spots,
        doors,
        hidden,
    }
}

impl TownView {
    pub fn new(world: Arc<TownWorld>) -> Self {
        let green = Arc::new(Greenery::new(&world));
        let mut v = Self {
            skyline: crate::skyline::SkylineView::new(world.clone()),
            world,
            buildings: BTreeMap::new(),
            plans: BTreeMap::new(),
            entities: BTreeMap::new(),
            built: BTreeMap::new(),
            cut_on: false,
            cut_focus: DVec2::ZERO,
            cut_level: 1,
            inside: None,
            hidden: BTreeSet::new(),
            rooms: (None, Vec::new()),
            spots: BTreeMap::new(),
            doors: BTreeMap::new(),
            door_generation: 0,
            green,
            workers: None,
            stamps: BTreeMap::new(),
            left_out: BTreeMap::new(),
            held: BTreeSet::new(),
            placing: None,
            next_stamp: 0,
            blocks: BTreeMap::new(),
            eyes: Vec::new(),
        };
        v.cut_focus = v
            .tallest_near(v.world.spawn_line().0, 300.0)
            .and_then(|i| v.centre_of(i))
            .unwrap_or(DVec2::ZERO);
        v
    }

    /// Buildings in the cells built now.
    pub fn building_count(&self) -> usize {
        self.buildings.values().map(Vec::len).sum()
    }

    /// Is `id` a building of this town?
    pub fn has_building(&self, id: u64) -> bool {
        town_building(id)
            && self
                .world
                .building(hw_gen::urban::quarter::DetailId(id))
                .is_some()
    }

    /// Engine lamps for the lit rooms of the floors drawn open (the cut
    /// view and the building our hero is in), nearest `eye` first, and a
    /// key that changes when they do. Picked again only when the cut, the
    /// floor or the quarter hour change; the plans are already built, so
    /// this is a short walk over a few dozen buildings.
    pub fn room_lamps(&mut self, eye: DVec2, hour: f32) -> (u64, &[engine::lamps::Lamp]) {
        const MOST: usize = 32;
        let key = RoomsKey {
            cut: self.cut_on.then(|| {
                (
                    (self.cut_focus.x / 8.0).round() as i64,
                    (self.cut_focus.y / 8.0).round() as i64,
                    self.cut_level,
                )
            }),
            inside: self.inside.map(|i| (i.building, i.level)),
            hour: (hour * 20.0).round() as i32,
            eye: ((eye.x / 16.0).round() as i64, (eye.y / 16.0).round() as i64),
        };
        if self.rooms.0 != Some(key) {
            let mut open: Vec<(u64, u32)> = Vec::new();
            if let Some(i) = self.inside {
                open.push((i.building, i.level));
            }
            if self.cut_on {
                let (p, r) = (self.cut_focus, CUT_RADIUS);
                let m = DVec2::splat(r + BUILDING_MARGIN);
                let mut near: Vec<(f64, u64)> = self
                    .world
                    .quarters_in(p - m, p + m)
                    .iter()
                    .flat_map(|q| {
                        q.buildings_with_ids()
                            .map(|(id, b)| (centre(b).distance(eye), id.0, centre(b).distance(p)))
                            .filter(|(_, _, d)| *d < r)
                            .map(|(e, id, _)| (e, id))
                            .collect::<Vec<_>>()
                    })
                    .collect();
                near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
                open.extend(near.into_iter().take(12).map(|(_, i)| (i, self.cut_level)));
            }
            let mut lamps: Vec<(f64, engine::lamps::Lamp)> = Vec::new();
            for (i, level) in open {
                if self.hidden.contains(&i) {
                    continue;
                }
                let (Some(wb), Some(plan)) = (self.building(i), self.plan(i)) else {
                    continue;
                };
                let level = (level as usize).min(plan.floors.len() - 1);
                let floor =
                    wb.base + plan.floors[level].elevation + crate::citymesh::ROOM_FLOOR_TOP;
                for l in crate::interior::room_lights(&plan, level) {
                    let on = crate::daylight::lights_on(l.habit, hour);
                    if on < 0.05 {
                        continue;
                    }
                    let c = plan
                        .site
                        .to_city(DVec3::new(l.at.x, floor + l.at.y, l.at.z));
                    let d = DVec2::new(c.x, c.z).distance(eye);
                    lamps.push((
                        d,
                        engine::lamps::Lamp::point(c.as_vec3(), l.color, l.intensity * on, l.range),
                    ));
                }
            }
            lamps.sort_by(|a, b| a.0.total_cmp(&b.0));
            lamps.truncate(MOST);
            self.rooms = (Some(key), lamps.into_iter().map(|(_, l)| l).collect());
        }
        let mut h = std::hash::DefaultHasher::new();
        std::hash::Hash::hash(&key, &mut h);
        (std::hash::Hasher::finish(&h), &self.rooms.1)
    }

    /// The places to stand on the floors drawn open (the cut view, the
    /// building our hero is in), in the cells drawn now.
    pub fn indoor_spots(&self) -> impl Iterator<Item = &IndoorSpots> {
        self.spots.values().flatten()
    }

    /// The tallest building within `r` of `p` (most floors).
    pub fn tallest_near(&self, p: DVec2, r: f64) -> Option<u64> {
        let m = DVec2::splat(r + BUILDING_MARGIN);
        self.world
            .quarters_in(p - m, p + m)
            .iter()
            .flat_map(|q| {
                q.buildings_with_ids()
                    .filter(|(_, b)| centre(b).distance(p) < r)
                    .map(|(id, b)| (b.site.floors, std::cmp::Reverse(id.0)))
                    .collect::<Vec<_>>()
            })
            .max()
            .map(|(_, std::cmp::Reverse(id))| id)
    }

    /// The nearest building to `p` (within `r`) with a room of `kind`
    /// above the ground floor if it can (for close-up views): the
    /// building, the floor and the room's index on it.
    pub fn find_room(
        &mut self,
        p: DVec2,
        r: f64,
        kind: hw_gen::building::RoomKind,
    ) -> Option<(u64, usize, usize)> {
        let m = DVec2::splat(r + BUILDING_MARGIN);
        let mut near: Vec<(f64, u64)> = self
            .world
            .quarters_in(p - m, p + m)
            .iter()
            .flat_map(|q| {
                q.buildings_with_ids()
                    .map(|(id, b)| (centre(b).distance(p), id.0))
                    .filter(|(d, _)| *d < r)
                    .collect::<Vec<_>>()
            })
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        for (_, i) in near {
            let Some(plan) = self.plan(i) else { continue };
            let mut found = None;
            for (level, f) in plan.floors.iter().enumerate() {
                if let Some(k) = f.rooms.iter().position(|room| room.kind == kind) {
                    found = Some((i, level, k));
                    if level > 0 {
                        break;
                    }
                }
            }
            if found.is_some() {
                return found;
            }
        }
        None
    }

    fn building(&self, i: u64) -> Option<WorldBuilding> {
        if !town_building(i) {
            return None;
        }
        self.world.building(hw_gen::urban::quarter::DetailId(i))
    }

    pub fn centre_of(&self, i: u64) -> Option<DVec2> {
        self.building(i).map(|b| centre(&b))
    }

    /// The plan of building `i`, made on first use.
    pub fn plan(&mut self, i: u64) -> Option<Arc<BuildingPlan>> {
        if let Some(p) = self.plans.get(&i) {
            return Some(p.clone());
        }
        let b = self.building(i)?;
        Some(self.plan_of(i, &b))
    }

    fn plan_of(&mut self, i: u64, b: &WorldBuilding) -> Arc<BuildingPlan> {
        self.plans
            .entry(i)
            .or_insert_with(|| Arc::new(BuildingPlan::generate(&b.site)))
            .clone()
    }

    fn look_of(&self, i: u64, b: &WorldBuilding) -> Look {
        if let Some(inside) = self.inside {
            if inside.building == i {
                return Look::Cut {
                    level: inside.level,
                };
            }
        }
        if self.cut_on && centre(b).distance(self.cut_focus) < CUT_RADIUS {
            Look::Cut {
                level: self.cut_level,
            }
        } else {
            Look::Shell
        }
    }

    /// The cells with buildings near `p` (to redraw when the cut moves).
    pub fn cells_near(&self, p: DVec2, r: f64) -> BTreeSet<CellKey> {
        let (a, b) = (cell_of(p - DVec2::splat(r)), cell_of(p + DVec2::splat(r)));
        let mut out = BTreeSet::new();
        for x in a.0..=b.0 {
            for z in a.1..=b.1 {
                out.insert((x, z));
            }
        }
        out
    }

    /// The cell that draws building `i` (none for a landmark).
    pub fn cell_of_building(&self, i: u64) -> Option<CellKey> {
        self.centre_of(i).map(cell_of)
    }

    /// Does the town's drawing in the world leave building `i` out (drawn
    /// broken instead)? It follows [`Self::set_hidden`] once the cell is
    /// drawn anew.
    pub fn is_hidden(&self, i: u64) -> bool {
        self.cell_of_building(i)
            .and_then(|k| self.left_out.get(&k))
            .is_some_and(|l| l.contains(&i))
    }

    /// Leaves building `i` out of its cell (`true`) or draws it again. The
    /// cell is drawn anew on a worker (drawing it in the frame took 150 ms,
    /// every time a building was first hit); the old drawing stays until
    /// the new one is in, and [`Self::drawing_settled`] says when that is.
    /// Whoever draws the building broken swaps its own copy in or out in
    /// that frame, so the two never stand there together and never both
    /// are missing.
    pub fn set_hidden(&mut self, world: &mut World, i: u64, hidden: bool) {
        let changed = if hidden {
            self.hidden.insert(i)
        } else {
            self.hidden.remove(&i)
        };
        if !changed {
            return;
        }
        let Some(k) = self.cell_of_building(i) else {
            return;
        };
        // Also a cell on its way (being drawn or placed) was drawn before
        // the change: a newer drawing replaces it.
        let on_its_way = self.workers.as_ref().is_some_and(|w| w.busy.contains(&k))
            || self.placing.as_ref().is_some_and(|p| p.key == k);
        let detail = (self.built.get(&k).copied()).or(self
            .placing
            .as_ref()
            .filter(|p| p.key == k)
            .map(|p| p.detail));
        match (detail, self.workers.is_some()) {
            (Some(d), true) => {
                let job = self.cell_job(k, d);
                if let Some(w) = self.workers.as_mut() {
                    w.send(job, true);
                }
            }
            // No workers (tools and checks): now.
            (Some(d), false) => self.build_cell(world, k, d),
            // Not drawn at all: a job on its way is asked for again by the
            // stream, since its stamp is no longer the newest.
            (None, _) if on_its_way => {
                self.next_stamp += 1;
                self.stamps.insert(k, self.next_stamp);
            }
            (None, _) => {}
        }
    }

    /// While `held`, a finished drawing without building `i` is kept back:
    /// its broken copy is not made yet, and there would be a gap.
    pub fn hold_for(&mut self, i: u64, held: bool) {
        if held {
            self.held.insert(i);
        } else {
            self.held.remove(&i);
        }
    }

    /// Does the town's drawing show building `i` as [`Self::set_hidden`]
    /// last asked (left out, or drawn)? True too where its cell is not
    /// drawn at all.
    pub fn drawing_settled(&self, i: u64) -> bool {
        let Some(k) = self.cell_of_building(i) else {
            return true;
        };
        if !self.built.contains_key(&k) {
            return self.placing.as_ref().is_none_or(|p| p.key != k);
        }
        self.is_hidden(i) == self.hidden.contains(&i)
    }

    /// Every cell built now (to redraw them all).
    pub fn built_cells(&self) -> Vec<CellKey> {
        self.built.keys().copied().collect()
    }

    /// Redraws the given cells if they are built: on the workers when
    /// they run (the old drawing stays until the new one is in), else now.
    pub fn rebuild(&mut self, world: &mut World, cells: impl IntoIterator<Item = CellKey>) {
        for k in cells {
            let Some(&d) = self.built.get(&k) else {
                continue;
            };
            if self.workers.is_some() {
                let job = self.cell_job(k, d);
                if let Some(w) = self.workers.as_mut() {
                    w.send(job, true);
                }
            } else {
                self.build_cell(world, k, d);
            }
        }
    }

    /// Draws the cells around `p` in full detail now, on this thread (for
    /// checks and tools that need a piece of the town, not a stream).
    pub fn build_around(&mut self, world: &mut World, p: DVec2, r: f64) {
        for k in self.cells_within(p, r + CELL * 0.75) {
            self.build_cell(world, k, Detail::Near);
        }
    }

    /// The cells within `r` of `eye` on the town's ground.
    fn cells_within(&self, eye: DVec2, r: f64) -> Vec<CellKey> {
        let h = self.world.half();
        let (lo, hi) = (
            (eye - DVec2::splat(r)).max(DVec2::splat(-h)),
            (eye + DVec2::splat(r)).min(DVec2::splat(h)),
        );
        if lo.x > hi.x || lo.y > hi.y {
            return Vec::new();
        }
        let (a, b) = (cell_of(lo), cell_of(hi));
        let mut out = Vec::new();
        for x in a.0..=b.0 {
            for z in a.1..=b.1 {
                if cell_centre((x, z)).distance(eye) < r {
                    out.push((x, z));
                }
            }
        }
        out
    }

    /// Builds cells coming into range and drops those out of range, nearest
    /// first, for at most `budget_ms` per call (at least one cell). A cell
    /// whose detail the town has not planned yet waits a frame or two
    /// while the town plans it in the background (unless the budget is
    /// unlimited: then it is planned on the spot).
    pub fn update(&mut self, world: &mut World, eye: DVec2, budget_ms: f64) {
        self.drop_far(world, &[eye]);
        self.update_blocks(world, &[eye]);
        // A cell the background path left half placed goes in now.
        while self.placing.is_some() {
            self.step_placing(world, usize::MAX, &[eye]);
        }
        let wait = budget_ms.is_finite();
        let start = std::time::Instant::now();
        let mut later = Vec::new();
        for (_, k, detail) in self.todo(&[eye]) {
            if wait && !self.built.contains_key(&k) && !self.ready(k) {
                later.push(cell_centre(k));
                continue;
            }
            self.build_cell(world, k, detail);
            if start.elapsed().as_secs_f64() * 1000.0 > budget_ms {
                break;
            }
        }
        if !later.is_empty() {
            self.world.prefetch(&later, CELL * 0.5 + BUILDING_MARGIN);
        }
    }

    /// Like `update`, but cells are drawn on worker threads: each call only
    /// puts finished cells into the world (for at most `budget_ms`) and
    /// hands out more work, so a frame never waits for a cell.
    pub fn update_background(&mut self, world: &mut World, eye: DVec2, budget_ms: f64) {
        self.update_background_around(world, &[eye], budget_ms);
    }

    /// Like [`Self::update_background`] with several places kept loaded (the
    /// camera and where it is flying to): a cell stays while it is near
    /// any, and its detail follows the nearest.
    pub fn update_background_around(&mut self, world: &mut World, eyes: &[DVec2], budget_ms: f64) {
        self.drop_far(world, eyes);
        self.update_blocks(world, eyes);
        let mut workers = self.workers.take().unwrap_or_else(Workers::start);
        let start = std::time::Instant::now();
        // A few meshes per frame: one cell at a time, the next only when the
        // last one is in.
        let mut spawned = self.step_placing(world, MESHES_PER_FRAME, eyes);
        while self.placing.is_none()
            && spawned < MESHES_PER_FRAME
            && start.elapsed().as_secs_f64() * 1000.0 <= budget_ms
        {
            let Ok(m) = workers.done.try_recv() else {
                break;
            };
            workers.busy.remove(&m.key);
            // A cell that went out of range while it was drawn is dropped,
            // and so is a drawing that a newer job replaces.
            let newest = self.stamps.get(&m.key) == Some(&m.stamp);
            if newest && nearest(eyes, cell_centre(m.key)) <= UNLOAD {
                self.start_placing(m);
                spawned += self.step_placing(world, MESHES_PER_FRAME - spawned, eyes);
            } else if !newest {
                crate::hitch::count("town cells drawn too late", 1);
            }
        }
        let mut room = (workers.count * 2).saturating_sub(workers.busy.len());
        let mut later = Vec::new();
        for (_, k, detail) in self.todo(eyes) {
            if room == 0 {
                break;
            }
            if workers.busy.contains(&k) {
                continue;
            }
            if !self.built.contains_key(&k) && !self.ready(k) {
                later.push(cell_centre(k));
                continue;
            }
            workers.send(self.cell_job(k, detail), false);
            room -= 1;
        }
        if !later.is_empty() {
            self.world.prefetch(&later, CELL * 0.5 + BUILDING_MARGIN);
        }
        self.workers = Some(workers);
        self.update_skyline(world, eyes);
    }

    /// The skyline past the built cells (see [`crate::skyline`]).
    pub fn update_skyline(&mut self, world: &mut World, eyes: &[DVec2]) {
        // `HW_SKYLINE=0` leaves it out (to compare).
        static OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        if *OFF.get_or_init(|| std::env::var("HW_SKYLINE").is_ok_and(|v| v == "0")) {
            return;
        }
        let built = &self.built;
        if let Err(e) = self.skyline.update(world, eyes, |c| built.contains_key(&c)) {
            crate::hitch::event(format!("skyline: {e}"));
        }
    }

    /// Lights the skyline's windows for `hour`.
    pub fn set_hour(&mut self, world: &mut World, hour: f32) {
        let _ = self.skyline.set_hour(world, hour);
    }

    /// Stops the worker threads (cells still being drawn are forgotten).
    pub fn stop_background(&mut self) {
        self.workers = None;
    }

    /// Cells being drawn on the workers now (for the hitch log).
    pub fn drawing(&self) -> usize {
        self.workers.as_ref().map_or(0, |w| w.busy.len())
    }

    fn drop_far(&mut self, world: &mut World, eyes: &[DVec2]) {
        let gone: Vec<CellKey> = self
            .built
            .keys()
            .copied()
            .filter(|k| nearest(eyes, cell_centre(*k)) > UNLOAD)
            .collect();
        for k in gone {
            self.drop_cell(world, k);
        }
    }

    /// Cells to build or redraw at another detail, nearest first.
    fn todo(&self, eyes: &[DVec2]) -> Vec<(f64, CellKey, Detail)> {
        let want = |k: &CellKey| {
            let d = nearest(eyes, cell_centre(*k));
            let detail = if d < NEAR_DETAIL + CELL * 0.71 {
                Detail::Near
            } else if d < DISTANT_DETAIL {
                Detail::Far
            } else {
                Detail::Distant
            };
            (d, detail)
        };
        let cells: BTreeSet<CellKey> = eyes
            .iter()
            .flat_map(|&eye| self.cells_within(eye, LOAD))
            .collect();
        let mut todo: Vec<(f64, CellKey, Detail)> = cells
            .into_iter()
            .filter_map(|k| {
                let (d, detail) = want(&k);
                (self.built.get(&k) != Some(&detail)).then_some((d, k, detail))
            })
            .collect();
        todo.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        todo
    }

    /// Has the town planned what cell `k` shows?
    fn ready(&self, k: CellKey) -> bool {
        let (lo, hi) = cell_box(k);
        let m = DVec2::splat(BUILDING_MARGIN);
        self.world.quarters_ready(lo - m, hi + m)
    }

    /// Builds every cell in range at once (the first frame).
    pub fn build_all(&mut self, world: &mut World, eye: DVec2) {
        self.update(world, eye, f64::INFINITY);
    }

    /// Is everything within `r` of `p` drawn, at the detail it wants with
    /// the camera kept at `eyes`, and nothing there half placed?
    pub fn ready_near(&self, eyes: &[DVec2], p: DVec2, r: f64) -> bool {
        let placing_here = self
            .placing
            .as_ref()
            .is_some_and(|q| cell_centre(q.key).distance(p) < r);
        !placing_here
            && self
                .todo(eyes)
                .iter()
                .all(|(_, k, _)| cell_centre(*k).distance(p) >= r)
    }

    /// How much of the town around `eye` is built: (cells built, cells
    /// wanted), for a loading bar.
    pub fn progress(&self, eye: DVec2) -> (usize, usize) {
        let wanted = self.cells_within(eye, LOAD);
        let built = wanted.iter().filter(|k| self.built.contains_key(k)).count();
        (built, wanted.len())
    }

    /// Takes every built cell out of the world (before switching towns).
    pub fn clear(&mut self, world: &mut World) {
        self.workers = None;
        self.held.clear();
        self.skyline.clear(world);
        let keys: Vec<CellKey> = self.built.keys().copied().collect();
        for k in keys {
            self.drop_cell(world, k);
        }
    }

    fn drop_cell(&mut self, world: &mut World, k: CellKey) {
        self.abandon_placing(world, k);
        self.left_out.remove(&k);
        for e in self.entities.remove(&k).unwrap_or_default() {
            world.despawn(e);
        }
        for (i, _) in self.buildings.remove(&k).unwrap_or_default() {
            self.plans.remove(&i);
        }
        self.built.remove(&k);
        self.blocks.remove(&k);
        self.stamps.remove(&k);
        self.spots.remove(&k);
        if self.doors.remove(&k).is_some() {
            self.door_generation += 1;
        }
    }

    fn set_doors(&mut self, k: CellKey, d: CellDoors) {
        self.door_generation += 1;
        if d.doors.is_empty() && d.panes.is_empty() {
            self.doors.remove(&k);
        } else {
            self.doors.insert(k, d);
        }
    }

    /// The doors the built cells show (see `doorview`).
    pub fn door_spots(&self) -> impl Iterator<Item = &crate::doorview::DoorSpot> {
        self.doors.values().flat_map(|d| d.doors.iter())
    }

    /// The fixed glass of entrances the built cells show.
    pub fn pane_spots(&self) -> impl Iterator<Item = &crate::doorview::PaneSpot> {
        self.doors.values().flat_map(|d| d.panes.iter())
    }

    /// Changes whenever the doors shown change.
    pub fn door_generation(&self) -> u64 {
        self.door_generation
    }

    /// The buildings whose centres stand in cell `k`.
    fn buildings_of(&self, k: CellKey) -> Vec<(u64, WorldBuilding)> {
        let (lo, hi) = cell_box(k);
        let m = DVec2::splat(BUILDING_MARGIN);
        let mut out: Vec<(u64, WorldBuilding)> = self
            .world
            .quarters_in(lo - m, hi + m)
            .iter()
            .flat_map(|q| {
                q.buildings_with_ids()
                    .filter(|(_, b)| cell_of(centre(b)) == k)
                    .map(|(id, b)| (id.0, b.clone()))
                    .collect::<Vec<_>>()
            })
            .collect();
        out.sort_by_key(|(id, _)| *id);
        out
    }

    fn build_cell(&mut self, world: &mut World, k: CellKey, detail: Detail) {
        let job = self.cell_job(k, detail);
        crate::hitch::count("town cells drawn on the main thread", 1);
        self.place_cell(world, make_cell(job));
    }

    /// Everything a worker needs to draw cell `k`.
    fn cell_job(&mut self, k: CellKey, detail: Detail) -> CellJob {
        let (lo, hi) = cell_box(k);
        self.next_stamp += 1;
        self.stamps.insert(k, self.next_stamp);
        if !self.buildings.contains_key(&k) {
            let list = self.buildings_of(k);
            self.buildings.insert(k, list);
        }
        let buildings = self
            .buildings
            .get(&k)
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .map(|(id, building)| CellBuilding {
                id,
                plan: self.plans.get(&id).cloned(),
                look: self.look_of(id, &building),
                hidden: self.hidden.contains(&id),
                building,
            })
            .collect();
        CellJob {
            key: k,
            stamp: self.next_stamp,
            detail,
            world: self.world.clone(),
            green: self.green.clone(),
            roads: self.world.roads_in(lo, hi),
            buildings,
        }
    }

    /// Takes a finished cell to put in over the next frames.
    fn start_placing(&mut self, m: CellMeshes) {
        debug_assert!(self.placing.is_none(), "one cell is placed at a time");
        let (meshes, blocks) = cell_parts(m.solid, m.blocks, m.lawns);
        let mut meshes = meshes;
        // Spawned from the end: keep the order the cell listed them in.
        meshes.reverse();
        self.placing = Some(Placing {
            key: m.key,
            detail: m.detail,
            ids: Vec::with_capacity(meshes.len()),
            meshes,
            blocks,
            plans: m.plans,
            spots: m.spots,
            doors: m.doors,
            hidden: m.hidden,
        });
    }

    /// Spawns up to `max` meshes of the cell being placed (parked out of
    /// sight); once all are spawned and Engine has had a frame to upload
    /// the last ones, moves them into place and retires the old drawing.
    /// Returns the meshes spawned.
    fn step_placing(&mut self, world: &mut World, max: usize, eyes: &[DVec2]) -> usize {
        let Some(p) = self.placing.as_mut() else {
            return 0;
        };
        if nearest(eyes, cell_centre(p.key)) > UNLOAD {
            let k = p.key;
            self.abandon_placing(world, k);
            return 0;
        }
        if p.meshes.is_empty() {
            if p.hidden.iter().any(|i| self.held.contains(i)) {
                return 0;
            }
            // Every mesh had a frame to upload: show the cell.
            let p = self.placing.take().expect("checked above");
            self.finish_placing(world, p);
            return 0;
        }
        // Engine's upload of a new mesh costs about a millisecond plus its
        // size: count a mesh by its triangles too, so a frame takes many
        // small block meshes or a few big ones.
        let mut n = 0;
        let mut triangles = 0;
        while n < max && triangles < TRIANGLES_PER_FRAME {
            let Some((mesh, part)) = p.meshes.pop() else {
                break;
            };
            triangles += mesh.triangle_count();
            let id = spawn_part(world, mesh, part, p.key);
            let _ = world.set_place(id, Place::new(0.0, PARKED_Y, 0.0));
            p.ids.push((id, part));
            n += 1;
        }
        n
    }

    /// The cell's meshes are all uploaded: into place, old drawing out.
    fn finish_placing(&mut self, world: &mut World, p: Placing) {
        let k = p.key;
        for e in self.entities.remove(&k).unwrap_or_default() {
            world.despawn(e);
        }
        let ids = self.show_parts(world, k, p.ids, p.blocks);
        if self.buildings.contains_key(&k) {
            self.plans.extend(p.plans);
        }
        if p.spots.is_empty() {
            self.spots.remove(&k);
        } else {
            self.spots.insert(k, p.spots);
        }
        self.set_doors(k, p.doors);
        self.left_out.insert(k, p.hidden);
        crate::hitch::count("town cells placed", 1);
        crate::hitch::count("town meshes spawned", ids.len() as u64);
        self.entities.insert(k, ids);
        self.built.insert(k, p.detail);
    }

    /// Forgets a half-placed drawing of cell `k` (it went out of range, or
    /// a newer drawing is put in on the spot).
    fn abandon_placing(&mut self, world: &mut World, k: CellKey) {
        if self.placing.as_ref().is_some_and(|p| p.key == k) {
            let p = self.placing.take().expect("checked above");
            for (id, _) in p.ids {
                world.despawn(id);
            }
        }
    }

    fn place_cell(&mut self, world: &mut World, m: CellMeshes) {
        let k = m.key;
        self.abandon_placing(world, k);
        for e in self.entities.remove(&k).unwrap_or_default() {
            world.despawn(e);
        }
        // Keep plans only for buildings of cells still listed.
        if self.buildings.contains_key(&k) {
            self.plans.extend(m.plans);
        }
        if m.spots.is_empty() {
            self.spots.remove(&k);
        } else {
            self.spots.insert(k, m.spots);
        }
        self.set_doors(k, m.doors);
        self.left_out.insert(k, m.hidden);
        let (meshes, blocks) = cell_parts(m.solid, m.blocks, m.lawns);
        let spawned = meshes
            .into_iter()
            .map(|(mesh, part)| (spawn_part(world, mesh, part, k), part))
            .collect();
        let ids = self.show_parts(world, k, spawned, blocks);
        crate::hitch::count("town cells placed", 1);
        crate::hitch::count("town meshes spawned", ids.len() as u64);
        self.entities.insert(k, ids);
        self.built.insert(k, m.detail);
    }

    /// Puts a cell's spawned meshes in place: everything but the blocks'
    /// drawings at once, and each block's full or far drawing by the
    /// camera's distance. Returns every entity of the cell.
    fn show_parts(
        &mut self,
        world: &mut World,
        k: CellKey,
        ids: Vec<(EntityId, Part)>,
        boxes: Vec<(DVec2, DVec2)>,
    ) -> Vec<EntityId> {
        let mut blocks: Vec<Block> = boxes
            .into_iter()
            .map(|(lo, hi)| Block {
                lo,
                hi,
                near: Vec::new(),
                far: Vec::new(),
                near_shown: false,
            })
            .collect();
        let mut all = Vec::with_capacity(ids.len());
        for (id, part) in ids {
            match part {
                Part::Solid | Part::Flat => {
                    let _ = world.set_place(id, Place::new(0.0, 0.0, 0.0));
                }
                Part::Near(i) => blocks[i].near.push(id),
                Part::Far(i) => blocks[i].far.push(id),
            }
            all.push(id);
        }
        for b in &mut blocks {
            let near = b.wants_near(&self.eyes);
            b.show(world, near);
        }
        if blocks.is_empty() {
            self.blocks.remove(&k);
        } else {
            self.blocks.insert(k, blocks);
        }
        all
    }

    /// Switches blocks between their full and far drawing as the camera
    /// moves (a few a second while walking).
    fn update_blocks(&mut self, world: &mut World, eyes: &[DVec2]) {
        self.eyes = eyes.to_vec();
        let mut switched = 0;
        for b in self.blocks.values_mut().flatten() {
            let near = b.wants_near(eyes);
            if near != b.near_shown {
                b.show(world, near);
                switched += 1;
            }
        }
        if switched > 0 {
            crate::hitch::count("town blocks switched detail", switched);
        }
    }

    /// Where a ray from `origin` along `dir` first meets the ground.
    pub fn ground_hit(&self, origin: Vec3, dir: Vec3) -> Option<DVec2> {
        let (o, d) = (origin.as_dvec3(), dir.as_dvec3());
        let mut t = 0.0;
        while t < 3000.0 {
            let p = o + d * t;
            let q = DVec2::new(p.x, p.z);
            if p.y <= self.world.ground(q).max(WATER_LEVEL) {
                return Some(q);
            }
            t += 1.0 + t * 0.01;
        }
        None
    }
}

/// Most triangles a frame spawns of a cell being placed (and at most
/// [`MESHES_PER_FRAME`] meshes; at least one mesh).
const TRIANGLES_PER_FRAME: usize = 60_000;

/// A cell's meshes in the order they are spawned, each with what it is,
/// and its blocks' boxes.
#[allow(clippy::type_complexity)]
fn cell_parts(
    solid: Vec<PreparedMesh>,
    blocks: Vec<BlockMeshes>,
    lawns: Vec<PreparedMesh>,
) -> (Vec<(PreparedMesh, Part)>, Vec<(DVec2, DVec2)>) {
    let mut meshes: Vec<(PreparedMesh, Part)> = Vec::new();
    let mut boxes = Vec::with_capacity(blocks.len());
    meshes.extend(solid.into_iter().map(|m| (m, Part::Solid)));
    for (i, b) in blocks.into_iter().enumerate() {
        boxes.push((b.lo, b.hi));
        meshes.extend(b.near.into_iter().map(|m| (m, Part::Near(i))));
        meshes.extend(b.far.into_iter().map(|m| (m, Part::Far(i))));
    }
    meshes.extend(lawns.into_iter().map(|m| (m, Part::Flat)));
    (meshes, boxes)
}

/// Spawns one mesh of cell `k` (at the origin; the caller places it).
fn spawn_part(world: &mut World, mesh: PreparedMesh, part: Part, k: CellKey) -> EntityId {
    let id = world.spawn_prepared(mesh);
    if part == Part::Flat {
        // Flat ground casts no shadow worth its cost.
        let _ = world.set_casts_shadow(id, false);
    }
    world.set_name(id, format!("town cell {} {}", k.0, k.1));
    id
}

/// What [`TownView::room_lamps`] were picked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct RoomsKey {
    cut: Option<(i64, i64, u32)>,
    inside: Option<(u64, u32)>,
    hour: i32,
    eye: (i64, i64),
}

fn centre(b: &hw_gen::urban::world::WorldBuilding) -> DVec2 {
    let s = &b.site;
    s.origin + s.along * s.size.x * 0.5 + s.inward * s.size.y * 0.5
}

/// The stretches of road `r` drawn by cell `k`: the road's strip points
/// ([`WorldRoad::strip_points`], steps of at most `ROAD_STEP`), each step
/// drawn by the cell holding its middle, so neighbouring cells' stretches
/// meet end to end.
fn runs_in(r: &WorldRoad, k: CellKey) -> Vec<Vec<(DVec2, DVec2)>> {
    let mut out = Vec::new();
    let mut run: Vec<(DVec2, DVec2)> = Vec::new();
    for w in r.strip_points().windows(2) {
        if cell_of(w[0].0.lerp(w[1].0, 0.5)) == k {
            if run.is_empty() {
                run.push(w[0]);
            }
            run.push(w[1]);
        } else if run.len() >= 2 {
            out.push(std::mem::take(&mut run));
        } else {
            run.clear();
        }
    }
    if run.len() >= 2 {
        out.push(run);
    }
    out
}

/// One road run: pavements, then the carriageway a little higher so it wins
/// where roads cross; both at the heights people stand on
/// ([`TownWorld::surface`] reads the same lifts and strips).
fn draw_road(
    b: &mut MeshBuilder,
    w: &TownWorld,
    r: &WorldRoad,
    run: &[(DVec2, DVec2)],
    cover: &[WorldRoad],
) {
    if run.len() < 2 {
        return;
    }
    // A piece lying wholly under another road's surface is never seen:
    // left out, it cannot flicker against roads it lies level with there.
    let under = |lift: f64, q: &[DVec2]| {
        cover.iter().any(|o| {
            if o.id == r.id {
                return false;
            }
            let (h, t) = (o.half, o.half + o.pavement);
            let on = |w: f64| q.iter().all(|p| within_strip(o, *p, w, COVER_MARGIN));
            (o.carriage_lift() > lift + 1e-6 && on(h)) || (o.pavement_lift() > lift + 1e-6 && on(t))
        })
    };
    // Where a road at the same height still overlaps this one (a long
    // road meets more roads than there are heights), or the road runs
    // over itself, the overlap is cut out of one of them.
    let whole = r.strip_points();
    let first = whole.iter().position(|p| p.0 == run[0].0).unwrap_or(0);
    // Stairs down open through the road where their shafts are.
    let (rlo, rhi) = hw_gen::urban::surface::roads_box(std::slice::from_ref(r));
    let holes = w.street_holes(rlo - DVec2::splat(5.0), rhi + DVec2::splat(5.0));
    let cutters = [
        Cutters::new(r, &whole, cover, false, &holes),
        Cutters::new(r, &whole, cover, true, &holes),
    ];
    let shape = |carriage: bool| {
        let lift = if carriage {
            r.carriage_lift()
        } else {
            r.pavement_lift()
        };
        let cut = &cutters[usize::from(carriage)];
        move |k: usize, q: [DVec2; 4]| -> Vec<Vec<DVec2>> {
            if under(lift, &q) {
                return Vec::new();
            }
            cut.cut(first + k, q.to_vec())
        }
    };
    let asphalt = if r.main {
        rgb(58, 58, 62)
    } else {
        rgb(78, 76, 74)
    };
    let pavement = rgb(165, 160, 150);
    let total = r.half + r.pavement;
    b.tex = Some(GroundLayer::Paving.into());
    b.mottle = 0.08;
    // Each pavement only out to the carriageway, not under it: one strip
    // across the whole road cuts straight through the ground's curve and
    // comes up to the carriageway where the road leans sideways.
    let side = shape(false);
    let (lp, lc) = (r.pavement_lift(), r.carriage_lift());
    strip(b, w, run, (-total, -r.half), lp, pavement, &side);
    strip(b, w, run, (r.half, total), lp, pavement, &side);
    // Old lanes are cobbled.
    let lane = r.style == Some(hw_gen::urban::streets::StreetStyle::Lanes);
    b.tex = Some(if lane {
        GroundLayer::Cobble.into()
    } else {
        GroundLayer::RoadAsphalt.into()
    });
    let asphalt = if lane { rgb(120, 116, 110) } else { asphalt };
    let middle = shape(true);
    if lane {
        // Setts repeat every two metres; patches of worn, sandy and damp
        // stone over them hide the repeat.
        b.mottle = 0.22;
        fine_strip(b, w, run, (-r.half, r.half), lc, asphalt, &middle);
    } else {
        b.mottle = 0.06;
        let paint = crate::roadpaint::RoadPaint::new(r, &whole, cover);
        let tex = b.tex;
        let steps = whole.len() - 1;
        // Where the pieces of a stretch are split across the road, kerb to kerb.
        let splits = |bands: &[crate::roadpaint::Band]| -> Vec<f64> {
            bands
                .iter()
                .flat_map(|&(a, bo, _)| {
                    let across = band_pieces(a, bo);
                    (0..=across).map(move |j| a + (bo - a) * j as f64 / across as f64)
                })
                .collect()
        };
        // The splits of the stretch that ends where step `j` begins, and of
        // the one that begins where it ends.
        let ends = |j: usize| -> Vec<f64> {
            j.checked_sub(1)
                .and_then(|j| paint.step(j).last().map(|s| splits(&s.2)))
                .unwrap_or_default()
        };
        let begins = |j: usize| -> Vec<f64> {
            if j + 1 >= steps {
                return Vec::new();
            }
            paint
                .step(j + 1)
                .first()
                .map(|s| splits(&s.2))
                .unwrap_or_default()
        };
        let at = |p: DVec2| DVec3::new(p.x, w.road_height(p) + lc, p.y);
        for (k, s) in run.windows(2).enumerate() {
            let stretches = paint.step(first + k);
            // Exactly the step's own ends at 0 and 1, so the next step
            // begins on the very points this one ends on.
            let cut = |t: f64| {
                if t <= 0.0 {
                    s[0]
                } else if t >= 1.0 {
                    s[1]
                } else {
                    (s[0].0.lerp(s[1].0, t), s[0].1.lerp(s[1].1, t))
                }
            };
            let here = |q: Vec<DVec2>| -> Vec<Vec<DVec2>> {
                if under(lc, &q) {
                    return Vec::new();
                }
                cutters[1].cut(first + k, q)
            };
            for (i, (t0, t1, bands)) in stretches.iter().enumerate() {
                let part = [cut(*t0), cut(*t1)];
                let before = match i.checked_sub(1) {
                    Some(j) => splits(&stretches[j].2),
                    None => ends(first + k),
                };
                let after = match stretches.get(i + 1) {
                    Some(n) => splits(&n.2),
                    None => begins(first + k),
                };
                for &(from, to, line) in bands {
                    b.tex = if line.is_some() { None } else { tex };
                    let c = line.unwrap_or(asphalt);
                    band(b, &at, &part, (from, to), (&before, &after), c, &here);
                }
            }
        }
    }
    b.mottle = 0.0;
    b.tex = None;
}

/// Which of two roads at one height keeps the ground where they overlap:
/// the wider, then the higher id.
fn outranks(a: &WorldRoad, b: &WorldRoad) -> bool {
    (a.half, a.id.0) > (b.half, b.id.0)
}

/// What is cut out of one road's pavements (or carriageway): every part
/// of another road that lies higher there (a carriageway over a pavement,
/// a higher layer over a lower), the same part of every road at its height
/// that outranks it ([`outranks`]), and its own pieces from two or more
/// steps back (where it runs over itself). So at any place only the
/// topmost surface is drawn: two roads draped on steep ground in different
/// steps can bend to within millimetres of each other and would flicker.
/// Convex pieces, found through a grid.
struct Cutters {
    pieces: Vec<(Vec<DVec2>, Option<usize>)>,
    grid: std::collections::HashMap<(i64, i64), Vec<usize>>,
}

/// Side of the cutters' grid squares (m).
const CUT_CELL: f64 = 8.0;

impl Cutters {
    fn new(
        r: &WorldRoad,
        whole: &[(DVec2, DVec2)],
        cover: &[WorldRoad],
        carriage: bool,
        holes: &[hw_gen::urban::deep::StreetHole],
    ) -> Self {
        let parts = |o: &WorldRoad| -> Vec<(f64, f64)> {
            let t = o.half + o.pavement;
            if carriage {
                vec![(-o.half, o.half)]
            } else {
                vec![(-t, -o.half), (o.half, t)]
            }
        };
        let mine = if carriage {
            r.carriage_lift()
        } else {
            r.pavement_lift()
        };
        // The parts of `o` that hide this part of `r` where they overlap.
        let over = |o: &WorldRoad| -> Vec<(f64, f64)> {
            let t = o.half + o.pavement;
            let mut v = Vec::new();
            if o.carriage_lift() > mine + 1e-6 {
                v.push((-o.half, o.half));
            }
            if o.pavement_lift() > mine + 1e-6 {
                v.extend([(-t, -o.half), (o.half, t)]);
            }
            if o.layer() == r.layer() && outranks(o, r) {
                v.extend(parts(o));
            }
            v
        };
        let quads = |pts: &[(DVec2, DVec2)], a: f64, b: f64| -> Vec<Vec<DVec2>> {
            pts.windows(2)
                .map(|w| {
                    let ((p, n0), (q, n1)) = (w[0], w[1]);
                    vec![p + n0 * a, q + n1 * a, q + n1 * b, p + n0 * b]
                })
                .collect()
        };
        let mut pieces = Vec::new();
        let (lo, hi) = hw_gen::urban::surface::roads_box(std::slice::from_ref(r));
        for o in cover {
            if o.id == r.id {
                continue;
            }
            let over = over(o);
            if over.is_empty() {
                continue;
            }
            let (olo, ohi) = hw_gen::urban::surface::roads_box(std::slice::from_ref(o));
            if olo.x > hi.x || ohi.x < lo.x || olo.y > hi.y || ohi.y < lo.y {
                continue;
            }
            let pts = o.strip_points();
            for (a, b) in over {
                pieces.extend(quads(&pts, a, b).into_iter().map(|q| (q, None)));
            }
        }
        for h in holes {
            let (x, z) = (h.door.perp() * h.hole, h.door * h.hole);
            pieces.push((
                vec![h.pos - x - z, h.pos + x - z, h.pos + x + z, h.pos - x + z],
                None,
            ));
        }
        for (a, b) in parts(r) {
            pieces.extend(
                quads(whole, a, b)
                    .into_iter()
                    .enumerate()
                    .map(|(k, q)| (q, Some(k))),
            );
        }
        let mut grid: std::collections::HashMap<(i64, i64), Vec<usize>> = Default::default();
        for (i, (q, _)) in pieces.iter().enumerate() {
            let (a, b) = poly_box(q);
            for x in (a.x / CUT_CELL).floor() as i64..=(b.x / CUT_CELL).floor() as i64 {
                for y in (a.y / CUT_CELL).floor() as i64..=(b.y / CUT_CELL).floor() as i64 {
                    grid.entry((x, y)).or_default().push(i);
                }
            }
        }
        Self { pieces, grid }
    }

    /// What is left of `quad`, piece `k` of the road (counted along its
    /// whole strip), once every cutter over it is taken away.
    fn cut(&self, k: usize, quad: Vec<DVec2>) -> Vec<Vec<DVec2>> {
        let (a, b) = poly_box(&quad);
        let mut near: Vec<usize> = Vec::new();
        for x in (a.x / CUT_CELL).floor() as i64..=(b.x / CUT_CELL).floor() as i64 {
            for y in (a.y / CUT_CELL).floor() as i64..=(b.y / CUT_CELL).floor() as i64 {
                if let Some(v) = self.grid.get(&(x, y)) {
                    near.extend(v);
                }
            }
        }
        near.sort_unstable();
        near.dedup();
        let mut left = vec![quad];
        for i in near {
            let (c, own) = &self.pieces[i];
            if own.is_some_and(|j| j + 2 > k) {
                continue;
            }
            let (ca, cb) = poly_box(c);
            left = left
                .into_iter()
                .flat_map(|p| {
                    let (pa, pb) = poly_box(&p);
                    if pa.x >= cb.x || pb.x <= ca.x || pa.y >= cb.y || pb.y <= ca.y {
                        vec![p]
                    } else {
                        subtract_convex(&p, c)
                    }
                })
                .collect();
            if left.is_empty() {
                break;
            }
        }
        left
    }
}

fn poly_box(p: &[DVec2]) -> (DVec2, DVec2) {
    p.iter().fold(
        (DVec2::splat(f64::INFINITY), DVec2::splat(f64::NEG_INFINITY)),
        |(a, b), q| (a.min(*q), b.max(*q)),
    )
}

/// `p` less the convex polygon `c`, as convex pieces (slivers under a
/// square centimetre dropped).
fn subtract_convex(p: &[DVec2], c: &[DVec2]) -> Vec<Vec<DVec2>> {
    let area = |q: &[DVec2]| {
        (0..q.len())
            .map(|i| q[i].perp_dot(q[(i + 1) % q.len()]))
            .sum::<f64>()
            * 0.5
    };
    // Counter-clockwise, so the inside of each edge is on its left.
    let mut c = c.to_vec();
    if area(&c) < 0.0 {
        c.reverse();
    }
    if area(&c).abs() < 1e-9 {
        return vec![p.to_vec()];
    }
    let mut out = Vec::new();
    let mut rest = p.to_vec();
    for i in 0..c.len() {
        let (u, v) = (c[i], c[(i + 1) % c.len()]);
        let n = (v - u).perp();
        // Outside this edge: n·q <= n·u.
        let outside = clip_half_plane(&rest, n, n.dot(u));
        if outside.len() >= 3 && area(&outside).abs() > 1e-4 {
            out.push(outside);
        }
        rest = clip_half_plane(&rest, -n, -n.dot(u));
        if rest.len() < 3 {
            // Nothing of `p` lies inside `c`: keep it whole.
            return vec![p.to_vec()];
        }
    }
    if area(&rest).abs() < 1e-6 {
        return vec![p.to_vec()];
    }
    out
}

/// The roads within `lo..hi` as [`TownView`] draws them, one mesh per road
/// (named "road <id>"), one for the plates where road ends meet
/// ("joins") and one for the bridges: for the z-fighting check ([`crate::zfight::town_roads`]).
pub fn road_meshes(w: &TownWorld, lo: DVec2, hi: DVec2) -> Vec<(String, engine::mesh::Mesh)> {
    let roads = w.roads_in(lo, hi);
    let mut out = Vec::new();
    for r in &roads {
        let mut b = MeshBuilder::new();
        draw_road(&mut b, w, r, &r.strip_points(), &roads);
        out.push((format!("road {}", r.id.0), b.finish()));
    }
    let mut b = MeshBuilder::new();
    let joins = hw_gen::urban::surface::road_joins(&roads);
    for j in &joins {
        draw_join(&mut b, w, &roads, j, &joins);
    }
    out.push(("joins".to_string(), b.finish()));
    let mut b = MeshBuilder::new();
    crate::bridgemesh::draw(&mut b, &w.bridge_parts_in(lo, hi), Detail::Near);
    out.push(("bridges".to_string(), b.finish()));
    out
}

/// How far inside another road's surface (m) a piece must lie to be left
/// out as hidden: more than the drawn strip may fall short of the centre
/// line's reach at a bend.
const COVER_MARGIN: f64 = 0.3;

/// A plate under meeting road ends ([`hw_gen::urban::surface::RoadJoin`]):
/// a disc of pavement and a disc of carriageway, in the look of the
/// road it names (the narrowest there, whose width the plate has). Where
/// plates overlap, each keeps its own side of the line through the points
/// their rims cross, so together they cover what both did, once.
fn draw_join(
    b: &mut MeshBuilder,
    w: &TownWorld,
    roads: &[WorldRoad],
    j: &hw_gen::urban::surface::RoadJoin,
    all: &[hw_gen::urban::surface::RoadJoin],
) {
    let Some(r) = roads.iter().find(|r| r.id == j.look) else {
        return;
    };
    let lane = r.style == Some(hw_gen::urban::streets::StreetStyle::Lanes);
    let asphalt = if lane {
        rgb(120, 116, 110)
    } else if r.main {
        rgb(58, 58, 62)
    } else {
        rgb(78, 76, 74)
    };
    // Half-planes q·n <= c (q from the plate's centre) keeping this plate
    // to its side of each plate it overlaps, for discs of radius `mine`
    // and `theirs`.
    let cuts = |mine: f64, theirs: &dyn Fn(&hw_gen::urban::surface::RoadJoin) -> f64| {
        all.iter()
            .filter(|o| o.at != j.at && o.at.distance(j.at) < mine + theirs(o))
            .map(|o| {
                let d = o.at - j.at;
                (
                    d * 2.0,
                    d.length_squared() - theirs(o).powi(2) + mine * mine,
                )
            })
            .collect::<Vec<(DVec2, f64)>>()
    };
    b.tex = Some(GroundLayer::Paving.into());
    b.mottle = 0.08;
    let pavement_cuts = cuts(j.pavement, &|o| o.pavement);
    disc(
        b,
        w,
        j.at,
        j.pavement,
        j.pavement_lift,
        &pavement_cuts,
        rgb(165, 160, 150),
    );
    b.tex = Some(if lane {
        GroundLayer::Cobble.into()
    } else {
        GroundLayer::RoadAsphalt.into()
    });
    b.mottle = if lane { 0.22 } else { 0.06 };
    let carriage_cuts = cuts(j.carriage, &|o| o.carriage);
    disc(
        b,
        w,
        j.at,
        j.carriage,
        j.carriage_lift,
        &carriage_cuts,
        asphalt,
    );
    b.mottle = 0.0;
    b.tex = None;
}

/// A flat disc draped on the road height plus `lift`, in rings so it
/// follows the ground, cut to the half-planes `q·n <= c` (`q` from `at`).
fn disc(
    b: &mut MeshBuilder,
    w: &TownWorld,
    at: DVec2,
    r: f64,
    lift: f64,
    cuts: &[(DVec2, f64)],
    c: Color,
) {
    const SIDES: usize = 32;
    let rings = ((r / hw_gen::urban::surface::ROAD_STEP).ceil() as usize).max(1);
    let at3 = |q: DVec2| {
        let p = at + q;
        DVec3::new(p.x, w.road_height(p) + lift, p.y)
    };
    let pt = |ring: usize, k: usize| {
        let a = std::f64::consts::TAU * k as f64 / SIDES as f64;
        DVec2::new(hw_core::det::cos(a), hw_core::det::sin(a)) * r * ring as f64 / rings as f64
    };
    let mut put = |poly: Vec<DVec2>| {
        let poly = cuts
            .iter()
            .fold(poly, |p, &(n, c)| clip_half_plane(&p, n, c));
        for i in 1..poly.len().saturating_sub(1) {
            b.tri([at3(poly[0]), at3(poly[i]), at3(poly[i + 1])], DVec3::Y, c);
        }
    };
    for k in 0..SIDES {
        put(vec![DVec2::ZERO, pt(1, k), pt(1, k + 1)]);
        for ring in 1..rings {
            put(vec![
                pt(ring, k),
                pt(ring + 1, k),
                pt(ring + 1, k + 1),
                pt(ring, k + 1),
            ]);
        }
    }
}

/// The part of the convex polygon `poly` where `q·n <= c`.
fn clip_half_plane(poly: &[DVec2], n: DVec2, c: f64) -> Vec<DVec2> {
    let mut out = Vec::with_capacity(poly.len() + 1);
    for i in 0..poly.len() {
        let (p, q) = (poly[i], poly[(i + 1) % poly.len()]);
        let (dp, dq) = (p.dot(n) - c, q.dot(n) - c);
        if dp <= 0.0 {
            out.push(p);
        }
        if (dp < 0.0) != (dq < 0.0) && dp != dq {
            out.push(p + (q - p) * (dp / (dp - dq)));
        }
    }
    out
}

/// Like [`strip`], cut into cells about 1.5 m on a side so vertex colours
/// can carry the ground's mottling.
fn fine_strip(
    b: &mut MeshBuilder,
    w: &TownWorld,
    pts: &[(DVec2, DVec2)],
    (a, bo): (f64, f64),
    lift: f64,
    c: Color,
    shape: &dyn Fn(usize, [DVec2; 4]) -> Vec<Vec<DVec2>>,
) {
    const CELL: f64 = 1.5;
    let across = (((bo - a) / CELL).ceil() as usize).max(1);
    let at = |p: DVec2| DVec3::new(p.x, w.road_height(p) + lift, p.y);
    for k in 0..pts.len().saturating_sub(1) {
        let ((p, n0), (q, n1)) = (pts[k], pts[k + 1]);
        let along = ((p.distance(q) / CELL).ceil() as usize).clamp(1, 400);
        let pt = |i: usize, j: usize| {
            let u = i as f64 / along as f64;
            let o = a + (bo - a) * j as f64 / across as f64;
            let base = p.lerp(q, u);
            let n = n0.lerp(n1, u);
            base + n * o
        };
        for i in 0..along {
            for j in 0..across {
                let quad = [pt(i, j), pt(i + 1, j), pt(i + 1, j + 1), pt(i, j + 1)];
                put(b, &at, shape(k, quad), c);
            }
        }
    }
}

/// A ribbon from offset `a` to `b` (left negative) along strip points
/// `pts`, draped on the road height plus `lift`.
fn strip(
    b: &mut MeshBuilder,
    w: &TownWorld,
    pts: &[(DVec2, DVec2)],
    (a, bo): (f64, f64),
    lift: f64,
    c: Color,
    shape: &dyn Fn(usize, [DVec2; 4]) -> Vec<Vec<DVec2>>,
) {
    let n = pts.len();
    let at = |p: DVec2| DVec3::new(p.x, w.road_height(p) + lift, p.y);
    // Across in pieces no wider than a step along, so a wide carriageway
    // follows the ground's curve as closely as the narrow strips beside
    // and across it do (one quad across cuts a chord a centimetre off).
    let across = ((bo - a) / hw_gen::urban::surface::ROAD_STEP)
        .ceil()
        .max(1.0) as usize;
    for k in 0..n - 1 {
        let ((p, n0), (q, n1)) = (pts[k], pts[k + 1]);
        for j in 0..across {
            let o0 = a + (bo - a) * j as f64 / across as f64;
            let o1 = a + (bo - a) * (j + 1) as f64 / across as f64;
            let quad = [p + n0 * o0, q + n1 * o0, q + n1 * o1, p + n0 * o1];
            put(b, &at, shape(k, quad), c);
        }
    }
}

/// How many pieces a band from `a` to `bo` (m from the centre line) is
/// drawn in across the road: none wider than a step along ([`strip`]).
fn band_pieces(a: f64, bo: f64) -> usize {
    ((bo - a) / hw_gen::urban::surface::ROAD_STEP)
        .ceil()
        .max(1.0) as usize
}

/// One band of a painted road's stretch, as [`strip`] lays it, but meeting
/// the stretches before and after it corner to corner: where they are
/// split across the road at other places (`joints`: before, after), each
/// piece takes their corners on its own edge. Two pieces that share an
/// edge but not its corners overlap by a rounding error far from the
/// town's middle, and paint flickers there against asphalt.
fn band(
    b: &mut MeshBuilder,
    at: &dyn Fn(DVec2) -> DVec3,
    part: &[(DVec2, DVec2); 2],
    (a, bo): (f64, f64),
    joints: (&[f64], &[f64]),
    c: Color,
    shape: &dyn Fn(Vec<DVec2>) -> Vec<Vec<DVec2>>,
) {
    let ((p, n0), (q, n1)) = (part[0], part[1]);
    let across = band_pieces(a, bo);
    for j in 0..across {
        let o0 = a + (bo - a) * j as f64 / across as f64;
        let o1 = a + (bo - a) * (j + 1) as f64 / across as f64;
        let inside = |v: &[f64]| -> Vec<f64> {
            v.iter()
                .copied()
                .filter(|o| *o > o0 + 1e-9 && *o < o1 - 1e-9)
                .collect()
        };
        let (start, end) = (inside(joints.0), inside(joints.1));
        if start.is_empty() && end.is_empty() {
            let quad = vec![p + n0 * o0, q + n1 * o0, q + n1 * o1, p + n0 * o1];
            put(b, at, shape(quad), c);
            continue;
        }
        let mut poly = vec![p + n0 * o0, q + n1 * o0];
        poly.extend(end.iter().map(|o| q + n1 * *o));
        poly.extend([q + n1 * o1, p + n0 * o1]);
        poly.extend(start.iter().rev().map(|o| p + n0 * *o));
        // A fan round the middle: one from a corner would draw the edge
        // with the extra corners as a straight line again.
        for piece in shape(poly) {
            let mid = piece.iter().sum::<DVec2>() / piece.len() as f64;
            for i in 0..piece.len() {
                let next = piece[(i + 1) % piece.len()];
                b.tri([at(mid), at(piece[i]), at(next)], DVec3::Y, c);
            }
        }
    }
}

/// Draws the pieces `shape` left of a quad: whole as a quad, cut pieces
/// as fans (each convex), draped by `at`.
fn put(b: &mut MeshBuilder, at: &dyn Fn(DVec2) -> DVec3, pieces: Vec<Vec<DVec2>>, c: Color) {
    for p in pieces {
        if p.len() == 4 {
            b.quad([at(p[0]), at(p[1]), at(p[2]), at(p[3])], DVec3::Y, c);
        } else {
            for i in 1..p.len().saturating_sub(1) {
                b.tri([at(p[0]), at(p[i]), at(p[i + 1])], DVec3::Y, c);
            }
        }
    }
}

/// Distance from `p` to the nearest of `eyes` (infinite with none).
fn nearest(eyes: &[DVec2], p: DVec2) -> f64 {
    eyes.iter()
        .map(|e| e.distance(p))
        .fold(f64::INFINITY, f64::min)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A full-detail cell draws its buildings in blocks, each with a far
    /// drawing much lighter than its full one; a far cell has no blocks.
    #[test]
    #[ignore = "daily (gameplay): about 13 s in a debug build"]
    fn full_detail_cells_draw_blocks_with_a_light_far_copy() {
        let seed = hw_core::Seed(1);
        let w = Arc::new(TownWorld::generate(
            seed,
            hw_gen::urban::TownParams::sample(seed, 40_000.0),
        ));
        let (core, _) = w.spawn_line();
        let mut v = TownView::new(w);
        let k = cell_of(core);
        let tris = |m: &[PreparedMesh]| m.iter().map(PreparedMesh::triangle_count).sum::<usize>();
        let near = make_cell(v.cell_job(k, Detail::Near));
        assert!(near.blocks.len() > 1, "{} blocks", near.blocks.len());
        let (full, far): (usize, usize) = near
            .blocks
            .iter()
            .map(|b| (tris(&b.near), tris(&b.far)))
            .fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
        assert!(far > 0 && far * 3 < full, "full {full}, far {far}");
        for b in &near.blocks {
            assert!(b.hi.x - b.lo.x == BLOCK && b.hi.y - b.lo.y == BLOCK);
        }
        let away = make_cell(v.cell_job(k, Detail::Far));
        assert!(away.blocks.is_empty());
        assert!(tris(&away.solid) < full);
    }

    #[test]
    fn a_block_switches_detail_with_some_slack() {
        let mut b = Block {
            lo: DVec2::ZERO,
            hi: DVec2::splat(BLOCK),
            near: Vec::new(),
            far: Vec::new(),
            near_shown: false,
        };
        let at = |d: f64| [DVec2::new(BLOCK + d, BLOCK * 0.5)];
        assert!(b.wants_near(&at(BLOCK_NEAR - 1.0)));
        assert!(!b.wants_near(&at(BLOCK_NEAR + 1.0)));
        b.near_shown = true;
        assert!(b.wants_near(&at(BLOCK_NEAR + 1.0)));
        assert!(!b.wants_near(&at(BLOCK_FAR + 1.0)));
        // With no camera known (checks, tools) everything is in full detail.
        assert!(b.wants_near(&[]));
    }

    #[test]
    fn ground_cover_masks_roads_and_buildings_and_wild_follows_sward() {
        let seed = hw_core::Seed(1);
        let w = Arc::new(TownWorld::generate(
            seed,
            hw_gen::urban::TownParams::sample(seed, 3_000.0),
        ));
        let green = Arc::new(Greenery::new(&w));
        let ground = TownGround {
            town: w.clone(),
            green: green.clone(),
            trees: BTreeMap::new(),
            crowns: Default::default(),
        };

        // Road centre in the town core must have zero green cover and zero wild.
        let (road_pt, _) = w.spawn_line();
        let road_cover = ground
            .ground_cover(road_pt.x as f32, road_pt.y as f32)
            .expect("planet cover");
        assert_eq!(
            road_cover.green, 0.0,
            "road at {road_pt:?} should have green == 0.0"
        );
        assert_eq!(
            ground.wild(road_pt.x as f32, road_pt.y as f32),
            0.0,
            "road at {road_pt:?} should have wild == 0.0"
        );

        // Scan inside the town to find a building interior and a clear grassy patch.
        let mut found_building = false;
        let mut found_clear_grass = false;
        let step = 8.0;
        let limit = (w.half() * 0.7).min(360.0);
        let mut x = -limit;
        while x <= limit && !(found_building && found_clear_grass) {
            let mut z = -limit;
            while z <= limit && !(found_building && found_clear_grass) {
                let p = DVec2::new(x, z);
                let (road, other) = green.clearances(&w, p);
                if other < 0.0 {
                    let c = ground.ground_cover(x as f32, z as f32).expect("cover");
                    assert_eq!(c.green, 0.0, "inside building/cleared at {p:?}");
                    assert_eq!(
                        ground.wild(x as f32, z as f32),
                        0.0,
                        "inside building/cleared at {p:?} should have wild == 0.0"
                    );
                    found_building = true;
                } else if road > 1.2 && other > 1.2 {
                    let c = ground.ground_cover(x as f32, z as f32).expect("cover");
                    if c.green > 0.1 {
                        let expected_wild = match green.sward_at(&w, p) {
                            Sward::Lawn => 0.0,
                            Sward::Park => 0.25,
                            Sward::Rough => 0.45,
                            Sward::Meadow => 0.9,
                        };
                        assert_eq!(ground.wild(x as f32, z as f32), expected_wild);
                        found_clear_grass = true;
                    }
                }
                z += step;
            }
            x += step;
        }
        assert!(
            found_building,
            "should sample at least one building/cleared spot"
        );
        assert!(
            found_clear_grass,
            "should sample at least one clear grassy spot"
        );

        // Outside the town bounding box: countryside fast-skip returns 0.7.
        let far = (w.half() + 200.0) as f32;
        assert_eq!(ground.wild(far, far), 0.7);
    }
}
