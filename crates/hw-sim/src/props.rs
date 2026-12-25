//! Breakable street props: lamps, trees, traffic lights, pillars and
//! statues topple the way the blow went, cars flip onto their roofs,
//! benches, bins and shrubs are smashed. Like buildings, the server owns
//! which props are broken (and how), clients draw them so, and props nobody
//! has been near for a while are put back ([`crate::destruction::REPAIR_SECONDS`]).

use crate::collision::Obstacles;
use crate::destruction::{REPAIR_DISTANCE, REPAIR_SECONDS};
use glam::{DVec2, DVec3};
use hw_gen::urban::props::{BarricadePiece, Prop, PropKind};
use hw_gen::urban::quarter::DetailId;
use hw_gen::urban::world::TownWorld;
use hw_net::{PlayerId, ToClient};
use std::collections::BTreeMap;
use std::sync::Arc;

/// How a prop breaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Breaks {
    /// Falls over the way the blow went.
    Topples,
    /// Ends up on its roof.
    Flips,
    /// Smashed flat: only debris is left.
    Smashed,
}

/// How hard a prop is to break (Engine's strength scale, like building
/// elements) and how it breaks; `None`: it does not break (yet).
pub fn toughness(kind: PropKind) -> Option<(f32, Breaks)> {
    Some(match kind {
        PropKind::Shrub(_) | PropKind::Bush(..) => (20.0, Breaks::Smashed),
        PropKind::Hedge(_) => (60.0, Breaks::Smashed),
        PropKind::Bin => (40.0, Breaks::Smashed),
        PropKind::Bench => (120.0, Breaks::Smashed),
        PropKind::Mailbox => (90.0, Breaks::Topples),
        PropKind::Hydrant => (250.0, Breaks::Topples),
        PropKind::Lamp(_) => (200.0, Breaks::Topples),
        PropKind::TrafficLight => (260.0, Breaks::Topples),
        PropKind::Tree(..) | PropKind::Bloom(..) => (320.0, Breaks::Topples),
        PropKind::AdPillar => (350.0, Breaks::Topples),
        PropKind::Car(..) => (300.0, Breaks::Flips),
        PropKind::Kiosk => (380.0, Breaks::Smashed),
        PropKind::Statue(_) => (900.0, Breaks::Topples),
        PropKind::Bollard => (700.0, Breaks::Topples),
        PropKind::Barricade(BarricadePiece::Jersey) => (600.0, Breaks::Topples),
        PropKind::Barricade(BarricadePiece::Sawhorse) => (50.0, Breaks::Smashed),
        PropKind::Barricade(BarricadePiece::Sandbags) => (180.0, Breaks::Smashed),
        PropKind::Barricade(BarricadePiece::Drum) => (60.0, Breaks::Topples),
        PropKind::PhoneBooth => (220.0, Breaks::Smashed),
        PropKind::PostTube => (260.0, Breaks::Topples),
        PropKind::NewsStand => (90.0, Breaks::Smashed),
        PropKind::BusStop => (300.0, Breaks::Smashed),
        // Four steel legs: a level 5 hero's punch.
        PropKind::WaterTower => (750.0, Breaks::Topples),
        PropKind::CafeTable(_) => (30.0, Breaks::Smashed),
        PropKind::Fence(_) => (60.0, Breaks::Smashed),
        PropKind::Grave(_) => (160.0, Breaks::Topples),
        PropKind::GraveRail => (140.0, Breaks::Smashed),
        PropKind::Fountain | PropKind::Tomb(_) | PropKind::GraveGate | PropKind::Rock(..) => {
            return None
        }
    })
}

/// A prop's trunk as a post: (radius, height) at scale 1, roughly what the
/// prop's mesh fills (a car or kiosk as a round post the size of it).
pub fn trunk(kind: PropKind) -> (f64, f64) {
    match kind {
        PropKind::Car(..) => (1.5, 1.5),
        PropKind::Kiosk => (1.6, 3.0),
        PropKind::Fountain => (3.0, 1.5),
        PropKind::Bench => (0.8, 0.9),
        PropKind::Statue(_) => (1.0, 4.5),
        PropKind::AdPillar => (0.7, 3.2),
        PropKind::Tree(..) | PropKind::Bloom(..) => (0.4, 6.0),
        PropKind::Shrub(_) | PropKind::Bush(..) => (0.6, 1.0),
        PropKind::Hedge(_) => (1.2, 1.15),
        PropKind::Lamp(_) | PropKind::TrafficLight => (0.2, 5.0),
        PropKind::Bin | PropKind::Hydrant | PropKind::Bollard => (0.3, 0.9),
        PropKind::Mailbox => (0.35, 1.4),
        PropKind::PhoneBooth => (0.6, 2.6),
        PropKind::PostTube => (0.35, 2.6),
        PropKind::NewsStand => (0.9, 2.2),
        PropKind::BusStop => (1.8, 2.7),
        PropKind::WaterTower => (hw_gen::urban::props::WATER_TOWER.0 + 0.3, 14.0),
        PropKind::CafeTable(v) if v >= hw_gen::urban::props::CAFE_BISTRO => (0.6, 0.9),
        PropKind::CafeTable(_) => (0.9, 0.9),
        PropKind::Fence(_) => (1.2, 1.0),
        PropKind::Grave(_) => (0.4, 1.2),
        PropKind::GraveRail => (1.2, 1.7),
        PropKind::Tomb(_) => (2.0, 4.0),
        PropKind::GraveGate => (2.5, 4.0),
        PropKind::Rock(r, _) => r.size(),
        PropKind::Barricade(p) => {
            let (hx, hz, h) = p.block();
            (hx.max(hz), h)
        }
    }
}

/// Collateral cost of a broken prop.
pub fn cost(kind: PropKind) -> f64 {
    match kind {
        PropKind::Car(..) => 12_000.0,
        PropKind::Statue(_) => 20_000.0,
        PropKind::WaterTower => 30_000.0,
        // Somebody's grandmother's stone: the town minds a great deal.
        PropKind::Grave(_) => 4_000.0,
        PropKind::Kiosk => 6_000.0,
        PropKind::BusStop | PropKind::PhoneBooth => 3_000.0,
        PropKind::Tree(..) | PropKind::Bloom(..) => 2_500.0,
        PropKind::TrafficLight | PropKind::Lamp(_) => 1_800.0,
        // The villains' own: nobody minds.
        PropKind::Barricade(_) => 0.0,
        _ => 500.0,
    }
}

/// A yaw (radians, about +y, 0 = +z) as one byte, and back.
pub fn yaw_to_byte(yaw: f64) -> u8 {
    ((yaw.rem_euclid(std::f64::consts::TAU) / std::f64::consts::TAU) * 256.0).round() as u32 as u8
}

pub fn byte_to_yaw(b: u8) -> f64 {
    b as f64 / 256.0 * std::f64::consts::TAU
}

/// One broken prop: which way it fell (a yaw byte) and when someone last
/// saw it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Broken {
    pub fell: u8,
    pub last_seen: u64,
    /// A hero tore it loose and carried it off ([`PropDamage::take`]):
    /// nothing is left where it stood.
    pub taken: bool,
}

/// A prop that just toppled (a post, a tree, a statue): where its foot
/// stands, which way it came down and how far it reaches. Whoever stands
/// under it is hit (see [`crate::heave`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fallen {
    pub foot: DVec3,
    /// The way it fell, flat (unit).
    pub along: DVec2,
    pub length: f64,
    pub kind: PropKind,
}

/// The town's broken props, by prop id ([`hw_gen::urban::quarter::DetailId`]).
/// Only what changed is kept; the props themselves come from the town
/// where they are needed.
#[derive(Default)]
pub struct PropDamage {
    town: Option<Arc<TownWorld>>,
    pub broken: BTreeMap<u64, Broken>,
    /// Where each broken prop stands.
    at: BTreeMap<u64, DVec2>,
    news: Vec<ToClient>,
    /// The solids blocking props (barricades) stand in, kept in step.
    solids: Option<Arc<Obstacles>>,
    /// Props a blow toppled since the last [`PropDamage::take_fallen`].
    fallen: Vec<Fallen>,
}

impl PropDamage {
    pub fn new(town: Arc<TownWorld>) -> Self {
        Self {
            town: Some(town),
            ..Default::default()
        }
    }

    /// Keeps the boxes of blocking props in `solids` in step with breaks
    /// and repairs.
    pub fn with_solids(mut self, solids: Arc<Obstacles>) -> Self {
        self.solids = Some(solids);
        self
    }

    /// The way a toppling water tower comes down: `want` if no building
    /// stands where it would lie, else the nearest way round that is free
    /// (it glances off the house); `want` after all if it is hemmed in.
    /// Other props fall as they are hit.
    fn free_fall(&self, p: &Prop, want: DVec2) -> DVec2 {
        let (Some(solids), PropKind::WaterTower) = (&self.solids, p.kind) else {
            return want;
        };
        let (_, _, _, r, top) = hw_gen::urban::props::WATER_TOWER;
        let want = want.normalize_or(DVec2::Y);
        // Nothing solid 5 m up in the strip it sweeps, from beyond its own
        // legs to where its roof lands (trees and posts are lower).
        let free = |d: DVec2| {
            (2..=8).all(|k| {
                let along = (top + 2.0) * (k as f64 / 8.0);
                [-r, 0.0, r].iter().all(|side| {
                    let q = p.pos + d * along + d.perp() * *side;
                    !solids.solid_at(DVec3::new(q.x, p.y + 5.0, q.y))
                })
            })
        };
        [
            0.0f64, 30.0, -30.0, 60.0, -60.0, 90.0, -90.0, 120.0, -120.0, 150.0, -150.0, 180.0,
        ]
        .iter()
        .map(|deg| DVec2::from_angle(deg.to_radians()).rotate(want))
        .find(|&d| free(d))
        .unwrap_or(want)
    }

    fn sync(&self, i: u64, broken: bool) {
        if let Some(s) = &self.solids {
            s.set_prop_broken(DetailId(i), broken);
        }
    }

    pub fn prop(&self, i: u64) -> Option<Prop> {
        self.town.as_ref()?.prop(DetailId(i))
    }

    /// Props whose foot is within the box `lo`..`hi` (x, z), by id.
    fn within(&self, lo: DVec2, hi: DVec2) -> Vec<(u64, Prop)> {
        let Some(town) = &self.town else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for q in town.quarters_in(lo, hi) {
            out.extend(
                q.props_with_ids()
                    .filter(|(_, p)| {
                        p.pos.x >= lo.x && p.pos.y >= lo.y && p.pos.x <= hi.x && p.pos.y <= hi.y
                    })
                    .map(|(i, p)| (i.0, *p)),
            );
        }
        out.sort_unstable_by_key(|e| e.0);
        out
    }

    /// Props whose foot is within `r` of `p` (x, z), by id.
    fn near(&self, p: DVec2, r: f64) -> Vec<(u64, Prop)> {
        self.within(p - DVec2::splat(r), p + DVec2::splat(r))
    }

    /// A blow at `at` going along `dir`: props within `radius` that are
    /// weaker than the power there break. Returns how many broke and their
    /// collateral cost.
    pub fn hit(
        &mut self,
        at: DVec3,
        dir: DVec3,
        radius: f32,
        power: f32,
        tick: u64,
    ) -> (usize, f64) {
        let r = radius as f64;
        let mut fresh = Vec::new();
        let mut spent = 0.0;
        for (i, p) in self.near(DVec2::new(at.x, at.z), r + 4.0) {
            if self.broken.contains_key(&i) {
                continue;
            }
            let Some((strength, _)) = toughness(p.kind) else {
                continue;
            };
            // Distance to the prop's trunk.
            let (round, tall) = trunk(p.kind);
            let y = at.y.clamp(p.y, p.y + tall * p.scale);
            let d = (DVec3::new(p.pos.x, y, p.pos.y) - at).length();
            let reach = (d - round * p.scale).max(0.0);
            if reach >= r || power as f64 * (1.0 - reach / r) < strength as f64 {
                continue;
            }
            // It falls away from the blow (or along it, if hit dead on).
            let away = DVec2::new(p.pos.x - at.x, p.pos.y - at.z);
            let along = DVec2::new(dir.x, dir.z);
            let fall = if away.length() > 0.3 { away } else { along };
            let fall = self.free_fall(&p, fall);
            let fell = yaw_to_byte(fall.x.atan2(fall.y));
            self.broken.insert(
                i,
                Broken {
                    fell,
                    last_seen: tick,
                    taken: false,
                },
            );
            if let Some((_, Breaks::Topples)) = toughness(p.kind) {
                let yaw = byte_to_yaw(fell);
                self.fallen.push(Fallen {
                    foot: DVec3::new(p.pos.x, p.y, p.pos.y),
                    along: DVec2::new(yaw.sin(), yaw.cos()),
                    length: tall * p.scale,
                    kind: p.kind,
                });
            }
            spent += cost(p.kind);
            self.at.insert(i, p.pos);
            self.sync(i, true);
            fresh.push((i, fell));
        }
        for chunk in fresh.chunks(hw_net::protocol::MAX_DAMAGE_IDS) {
            self.news.push(ToClient::PropsBroken {
                props: chunk.to_vec(),
                live: true,
            });
        }
        (fresh.len(), spent)
    }

    /// Standing props within `r` of `p` (x, z) that a crook could break,
    /// nearest first: (id, foot).
    pub fn breakable_near(&self, p: DVec2, r: f64) -> Vec<(u64, DVec2)> {
        let mut out: Vec<(u64, DVec2)> = self
            .near(p, r)
            .into_iter()
            .filter(|(i, q)| {
                q.pos.distance(p) <= r
                    && !self.broken.contains_key(i)
                    && toughness(q.kind).is_some()
            })
            .map(|(i, q)| (i, q.pos))
            .collect();
        out.sort_by(|a, b| {
            a.1.distance(p)
                .total_cmp(&b.1.distance(p))
                .then(a.0.cmp(&b.0))
        });
        out
    }

    /// Breaks prop `i` (a street crook smashing it from `from`): it falls
    /// away from them. False if it is broken already, cannot break or is
    /// not in town.
    pub fn smash(&mut self, i: u64, from: DVec2, tick: u64) -> bool {
        if self.broken.contains_key(&i) {
            return false;
        }
        let Some(p) = self.prop(i) else {
            return false;
        };
        if toughness(p.kind).is_none() {
            return false;
        }
        let away = (p.pos - from).normalize_or(p.dir);
        let fell = yaw_to_byte(away.x.atan2(away.y));
        self.broken.insert(
            i,
            Broken {
                fell,
                last_seen: tick,
                taken: false,
            },
        );
        self.at.insert(i, p.pos);
        self.sync(i, true);
        self.news.push(ToClient::PropsBroken {
            props: vec![(i, fell)],
            live: true,
        });
        true
    }

    /// Every whole prop within `r` of `p`, nearest first.
    pub fn whole_near(&self, p: DVec2, r: f64) -> Vec<(u64, Prop)> {
        let mut out: Vec<(u64, Prop)> = self
            .near(p, r)
            .into_iter()
            .filter(|(i, q)| q.pos.distance(p) <= r && !self.broken.contains_key(i))
            .collect();
        out.sort_by(|a, b| {
            a.1.pos
                .distance(p)
                .total_cmp(&b.1.pos.distance(p))
                .then(a.0.cmp(&b.0))
        });
        out
    }

    /// Standing props a hero could tear loose: those whose foot is within
    /// `r` of `p` and whose toughness is at most `heft`, nearest first.
    pub fn liftable_near(&self, p: DVec2, r: f64, heft: f32) -> Vec<(u64, Prop)> {
        let mut out = self.whole_near(p, r);
        // A water tower is felled, not carried.
        out.retain(|(_, q)| {
            q.kind != PropKind::WaterTower && toughness(q.kind).is_some_and(|(t, _)| t <= heft)
        });
        out
    }

    /// A hero tears prop `i` loose and carries it off: nothing is left
    /// where it stood, until it is put back like a broken one. Returns the
    /// prop and its collateral cost; `None` if it is broken or gone
    /// already, cannot break or is not in town.
    pub fn take(&mut self, i: u64, tick: u64) -> Option<(Prop, f64)> {
        if self.broken.contains_key(&i) {
            return None;
        }
        let p = self.prop(i)?;
        toughness(p.kind)?;
        self.broken.insert(
            i,
            Broken {
                fell: 0,
                last_seen: tick,
                taken: true,
            },
        );
        self.at.insert(i, p.pos);
        self.sync(i, true);
        self.news.push(ToClient::PropsTaken {
            props: vec![i],
            live: true,
        });
        Some((p, cost(p.kind)))
    }

    /// The props toppled since the last call.
    pub fn take_fallen(&mut self) -> Vec<Fallen> {
        std::mem::take(&mut self.fallen)
    }

    /// The first standing prop along a ray (from `from` along unit `dir`, at
    /// most `max` m): where the ray meets its trunk.
    pub fn raycast(&self, from: DVec3, dir: DVec3, max: f64) -> Option<DVec3> {
        self.town.as_ref()?;
        let (a, b) = (from, from + dir * max);
        let (a, b) = (DVec2::new(a.x, a.z), DVec2::new(b.x, b.z));
        let props = self.within(a.min(b) - DVec2::splat(4.0), a.max(b) + DVec2::splat(4.0));
        let mut t = 0.0;
        while t < max {
            let at = from + dir * t;
            let flat_at = DVec2::new(at.x, at.z);
            for (i, p) in props.iter().filter(|(_, p)| p.pos.distance(flat_at) < 4.0) {
                if self.broken.contains_key(i) || toughness(p.kind).is_none() {
                    continue;
                }
                let (round, tall) = trunk(p.kind);
                let flat = DVec2::new(at.x, at.z).distance(p.pos);
                if flat <= round * p.scale && at.y >= p.y && at.y <= p.y + tall * p.scale {
                    return Some(at);
                }
            }
            t += 0.25;
        }
        None
    }

    /// Takes over broken props (from the server or a save).
    pub fn apply(&mut self, props: &[(u64, u8)], tick: u64) {
        for &(i, fell) in props {
            if let Some(p) = self.prop(i) {
                self.at.insert(i, p.pos);
                self.sync(i, true);
                self.broken.insert(
                    i,
                    Broken {
                        fell,
                        last_seen: tick,
                        taken: false,
                    },
                );
            }
        }
    }

    /// Puts back props nobody has been near for [`REPAIR_SECONDS`].
    pub fn repair_unseen(&mut self, watchers: &[DVec3], tick: u64, hz: u32) {
        let due = (REPAIR_SECONDS * hz as f64) as u64;
        let mut fixed = Vec::new();
        for (i, b) in self.broken.iter_mut() {
            let p = self.at.get(i).copied().unwrap_or_default();
            if watchers
                .iter()
                .any(|w| DVec2::new(w.x, w.z).distance(p) < REPAIR_DISTANCE)
            {
                b.last_seen = tick;
            } else if tick.saturating_sub(b.last_seen) >= due {
                fixed.push(*i);
            }
        }
        for i in &fixed {
            self.broken.remove(i);
            self.at.remove(i);
            self.sync(*i, false);
        }
        for chunk in fixed.chunks(hw_net::protocol::MAX_DAMAGE_IDS) {
            self.news.push(ToClient::PropsRepaired {
                props: chunk.to_vec(),
            });
        }
    }

    /// Every broken prop as messages, for a player who joins.
    pub fn snapshot(&self) -> Vec<ToClient> {
        let all: Vec<(u64, u8)> = self
            .broken
            .iter()
            .filter(|(_, b)| !b.taken)
            .map(|(i, b)| (*i, b.fell))
            .collect();
        let taken: Vec<u64> = self
            .broken
            .iter()
            .filter(|(_, b)| b.taken)
            .map(|(i, _)| *i)
            .collect();
        all.chunks(hw_net::protocol::MAX_DAMAGE_IDS)
            .map(|c| ToClient::PropsBroken {
                props: c.to_vec(),
                live: false,
            })
            .chain(
                taken
                    .chunks(hw_net::protocol::MAX_DAMAGE_IDS)
                    .map(|c| ToClient::PropsTaken {
                        props: c.to_vec(),
                        live: false,
                    }),
            )
            .collect()
    }

    pub fn take_news(&mut self) -> Vec<ToClient> {
        std::mem::take(&mut self.news)
    }

    pub fn clear(&mut self) {
        for &i in self.broken.keys() {
            self.sync(i, false);
        }
        self.broken.clear();
        self.at.clear();
        self.news.clear();
        self.fallen.clear();
    }
}

/// Who broke what, for the collateral tally.
pub fn charge(tally: &mut BTreeMap<PlayerId, f64>, by: Option<PlayerId>, cost: f64) {
    if let (Some(p), true) = (by, cost > 0.0) {
        *tally.entry(p).or_default() += cost;
    }
}
