//! The hero's base: a round glass trophy room under an upswept "tulip"
//! roof on one stem, on a small plaza of its own not far from Hero Hall.
//!
//! Inside stand sixteen plinths under glass bells: twelve round the wall
//! for what a hero brought home from cases, city events and rescues, and
//! four round the roof's stem for what was taken off their nemesis. Which
//! bells hold something is the hero's own business (the client reads it
//! from the hero's file); the plinths and bells are always there, and
//! always solid.
//!
//! Every town with a Hero Hall has one. It is planned after every other
//! landmark, so none of them moves for it.
//!
//! All numbers are in the base's own frame: origin on the plinth's top in
//! its middle, x to the right, z the way it faces (out of the doorway).
//! Angles run from +z towards +x.

use super::footprint::Footprint;
use super::landmarks::{best_spot, landmark_at, plan_stairs, Landmark, LandmarkKind};
use super::roadgrid::RoadGrid;
use super::world::TownWorld;
use glam::{DVec2, DVec3};
use hw_core::det;
use std::f64::consts::{PI, TAU};

/// The glass wall: the radius of its outer face, its thickness and its top
/// (where it meets the roof).
pub const ROOM_R: f64 = 7.0;
pub const WALL_T: f64 = 0.25;
pub const WALL_TOP: f64 = 3.6;
/// The doorway: half its width and its height.
pub const DOOR_HALF: f64 = 1.5;
pub const DOOR_H: f64 = 2.7;
/// The stem the roof stands on: its radius at the floor.
pub const STEM_R: f64 = 0.7;
/// The roof: its rim's radius, its underside at the stem and at the rim,
/// and its top at the rim and in the middle.
pub const ROOF_R: f64 = 9.6;
pub const ROOF_UNDER: (f64, f64) = (2.75, 4.7);
pub const ROOF_TOP: (f64, f64) = (4.95, 5.5);
/// The pylon on the roof and the star it carries: the star's middle.
pub const PYLON_TOP: f64 = 11.0;
/// The plinths: radius, height, and the top of the glass bell over each.
pub const PLINTH_R: f64 = 0.42;
pub const PLINTH_H: f64 = 0.95;
pub const BELL_TOP: f64 = 2.15;
/// The plinths round the wall: how many, how far out, and the angle of
/// the first (the last stands as far from the doorway on the other side).
pub const WALL_SLOTS: usize = 12;
pub const WALL_SLOT_R: f64 = 5.55;
pub const WALL_SLOT_FIRST: f64 = 0.62;
/// The plinths round the stem: how many and how far out.
pub const CORE_SLOTS: usize = 4;
pub const CORE_SLOT_R: f64 = 2.35;
/// All the plinths.
pub const SLOTS: usize = WALL_SLOTS + CORE_SLOTS;
/// The sign pylon by the path to the door (local x, z), its radius at the
/// foot and its top.
pub const SIGN: (f64, f64) = (4.6, 10.2);
pub const SIGN_R: f64 = 0.32;
pub const SIGN_TOP: f64 = 7.2;
/// The plaza's radius, largest first.
pub const PLAZAS: [f64; 3] = [14.0, 12.5, 11.5];
/// How far from Hero Hall the base may stand (m).
pub const REACH: f64 = 420.0;

/// The unit vector at `a` (from +z towards +x), the same on every machine.
pub fn dir(a: f64) -> DVec2 {
    DVec2::new(det::sin(a), det::cos(a))
}

/// The roof's underside at `r` metres from the middle: up from the stem to
/// the wall, then sweeping up to the rim.
pub fn roof_under(r: f64) -> f64 {
    let at_wall = WALL_TOP;
    if r <= ROOM_R {
        let t = ((r - STEM_R) / (ROOM_R - STEM_R)).clamp(0.0, 1.0);
        ROOF_UNDER.0 + (at_wall - ROOF_UNDER.0) * t
    } else {
        let t = ((r - ROOM_R) / (ROOF_R - ROOM_R)).clamp(0.0, 1.0);
        at_wall + (ROOF_UNDER.1 - at_wall) * t * t
    }
}

/// The roof's top at `r` metres from the middle: a shallow cone.
pub fn roof_top(r: f64) -> f64 {
    ROOF_TOP.0 + (ROOF_TOP.1 - ROOF_TOP.0) * (1.0 - r / ROOF_R).clamp(0.0, 1.0)
}

/// Half the angle the doorway takes of the wall.
pub fn door_angle() -> f64 {
    det::asin(DOOR_HALF / (ROOM_R - WALL_T * 0.5))
}

/// Where plinth `slot` stands (local): the first [`WALL_SLOTS`] round the
/// wall from the right of the doorway round the back to its left, the
/// rest round the stem.
pub fn slot(slot: usize) -> DVec2 {
    if slot < WALL_SLOTS {
        let step = (TAU - 2.0 * WALL_SLOT_FIRST) / (WALL_SLOTS - 1) as f64;
        dir(WALL_SLOT_FIRST + step * slot as f64) * WALL_SLOT_R
    } else {
        let k = (slot - WALL_SLOTS) % CORE_SLOTS;
        dir(PI / CORE_SLOTS as f64 + TAU * k as f64 / CORE_SLOTS as f64) * CORE_SLOT_R
    }
}

/// How many straight pieces the round wall is made of (solid and drawn).
pub const WALL_PIECES: usize = 30;

/// The ends of wall piece `k` as angles: the wall runs from one side of
/// the doorway round the back to the other.
pub fn wall_piece(k: usize) -> (f64, f64) {
    let a0 = door_angle();
    let step = (TAU - 2.0 * a0) / WALL_PIECES as f64;
    (a0 + step * k as f64, a0 + step * (k + 1) as f64)
}

/// The base's solid parts in its own frame.
pub fn footprints() -> Vec<Footprint> {
    let mut v = Vec::new();
    // The glass wall, a short straight piece at a time, and the lintel
    // over the doorway.
    let mid_r = ROOM_R - WALL_T * 0.5;
    for k in 0..WALL_PIECES {
        let (a, b) = wall_piece(k);
        let out = dir((a + b) * 0.5);
        let chord = (dir(a) - dir(b)).length() * mid_r;
        v.push(Footprint::Box {
            at: out * (mid_r * det::cos((b - a) * 0.5)),
            dir: out,
            half: DVec2::new(chord * 0.5 + 0.08, WALL_T * 0.5),
            y0: 0.0,
            y1: WALL_TOP,
        });
    }
    v.push(Footprint::Box {
        at: DVec2::new(0.0, mid_r * det::cos(door_angle())),
        dir: DVec2::Y,
        half: DVec2::new(DOOR_HALF + 0.08, WALL_T * 0.5),
        y0: DOOR_H,
        y1: WALL_TOP,
    });
    // The stem.
    v.push(Footprint::Disc {
        at: DVec2::ZERO,
        r: STEM_R,
        y0: 0.0,
        y1: ROOF_UNDER.0,
    });
    // The roof, as stacked discs: each one's underside is the roof's lowest
    // over its ring, its top the roof's lowest top there, so the solid is
    // never outside what is drawn.
    let rings = [2.4, 4.6, ROOM_R, 8.3, ROOF_R];
    let mut inner = STEM_R;
    for r in rings {
        v.push(Footprint::Disc {
            at: DVec2::ZERO,
            r,
            y0: roof_under(inner),
            y1: roof_top(r),
        });
        inner = r;
    }
    // The pylon on the roof.
    v.push(Footprint::Disc {
        at: DVec2::ZERO,
        r: 0.35,
        y0: ROOF_TOP.1,
        y1: PYLON_TOP - 0.9,
    });
    // The plinths under their bells.
    for k in 0..SLOTS {
        v.push(Footprint::Disc {
            at: slot(k),
            r: PLINTH_R + 0.03,
            y0: 0.0,
            y1: BELL_TOP,
        });
    }
    // The sign pylon by the path.
    v.push(Footprint::Disc {
        at: DVec2::new(SIGN.0, SIGN.1),
        r: SIGN_R,
        y0: 0.0,
        y1: SIGN_TOP,
    });
    v
}

/// A hero's base as a game uses it, in the town's frame.
#[derive(Clone, Debug, PartialEq)]
pub struct Base {
    /// The middle of the floor.
    pub middle: DVec3,
    /// The way out of the doorway (unit, in plan).
    pub out: DVec2,
    /// On the plaza in front of the doorway.
    pub door: DVec3,
    /// The top of each plinth, where its trophy stands.
    pub slots: Vec<DVec3>,
}

/// The base, if `l` is one.
pub fn base(l: &Landmark) -> Option<Base> {
    if l.kind != LandmarkKind::HeroBase {
        return None;
    }
    let at = |p: DVec2, y: f64| {
        let q = l.to_plan(p);
        DVec3::new(q.x, l.base + y, q.y)
    };
    Some(Base {
        middle: at(DVec2::ZERO, 0.0),
        out: l.dir,
        door: at(DVec2::new(0.0, ROOM_R + 1.6), 0.0),
        slots: (0..SLOTS).map(|k| at(slot(k), PLINTH_H)).collect(),
    })
}

/// Is `p` (town frame) inside a base's room, under its roof?
pub fn inside(l: &Landmark, p: DVec3) -> bool {
    l.kind == LandmarkKind::HeroBase
        && p.y > l.base - 1.0
        && p.y < l.base + WALL_TOP
        && DVec2::new(p.x, p.z).distance(l.pos) < ROOM_R - WALL_T
}

/// Picks the base's place: as near Hero Hall as a clear, level spot
/// allows, well clear of every other landmark and of the villains'
/// quarter, its doorway towards the nearest street.
pub(super) fn plan(w: &TownWorld, others: &[Landmark]) -> Option<Landmark> {
    let hall = others.iter().find(|l| l.kind == LandmarkKind::HeroHall)?;
    let centre = hall.pos;
    let near = w.roads_in(
        centre - DVec2::splat(REACH + 60.0),
        centre + DVec2::splat(REACH + 60.0),
    );
    let roads = RoadGrid::new(&near, 0.0);
    for plaza in PLAZAS {
        let spot = best_spot(w, &roads, centre, REACH, 6.0, plaza, 2.5, |p| {
            if w.town
                .dystopia
                .as_ref()
                .is_some_and(|d| d.distance(p) < 60.0)
                || others
                    .iter()
                    .any(|o| o.pos.distance(p) < o.plaza + plaza + 20.0)
            {
                return f64::NEG_INFINITY;
            }
            -p.distance(centre)
        });
        let Some((p, _)) = spot else {
            continue;
        };
        let dir = (0..32)
            .filter_map(|i| {
                let d = det::dir2(TAU * i as f64 / 32.0);
                (0..30)
                    .map(|j| plaza + 1.0 + j as f64 * 3.0)
                    .find(|t| roads.touches(p + d * *t, 1.0, None))
                    .map(|t| (d, t))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map_or((centre - p).normalize_or(DVec2::Y), |(d, _)| d);
        let mut l = Landmark {
            kind: LandmarkKind::HeroBase,
            height: PYLON_TOP,
            dir,
            ..landmark_at(w, p, plaza)
        };
        l.stairs = plan_stairs(w, &roads, &l);
        return Some(l);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::urban::params::TownParams;
    use hw_core::Seed;

    fn sample() -> Landmark {
        Landmark {
            kind: LandmarkKind::HeroBase,
            pos: DVec2::new(-60.0, 35.0),
            plaza: PLAZAS[2],
            base: 4.0,
            low: 3.2,
            height: PYLON_TOP,
            dir: DVec2::new(-0.8, 0.6),
            stairs: Vec::new(),
            variant: 0,
        }
    }

    #[test]
    fn the_room_is_open_and_every_plinth_can_be_walked_up_to() {
        let l = sample();
        let fps = l.footprints();
        let blocked = |p: DVec2, y: f64| {
            fps.iter().any(|f| {
                let (y0, y1) = f.span();
                y >= y0 && y <= y1 && f.distance(p) < 0.35
            })
        };
        let b = base(&l).expect("a base");
        let flat = |p: DVec3| DVec2::new(p.x, p.z);
        let y = l.base + 1.0;
        // In through the doorway to the ring between the stem's plinths
        // and the wall's.
        let aisle = (WALL_SLOT_R + CORE_SLOT_R) * 0.5;
        let hall = l.to_plan(DVec2::new(0.0, aisle));
        for k in 0..=30 {
            let p = flat(b.door).lerp(hall, k as f64 / 30.0);
            assert!(!blocked(p, y), "the doorway is shut at step {k}");
        }
        // Round the aisle, all the way.
        for k in 0..360 {
            let p = l.to_plan(dir(TAU * k as f64 / 360.0) * aisle);
            assert!(!blocked(p, y), "the aisle is blocked at {k} degrees");
            assert!(inside(&l, DVec3::new(p.x, y, p.y)));
        }
        // Every plinth is solid, stands apart from its neighbours and the
        // wall, and can be stood in front of.
        for k in 0..SLOTS {
            let at = slot(k);
            assert!(blocked(l.to_plan(at), y), "plinth {k} is not solid");
            let front =
                at * ((at.length() + if k < WALL_SLOTS { -1.1 } else { 1.1 }) / at.length());
            assert!(!blocked(l.to_plan(front), y), "no room in front of {k}");
            assert!(at.length() + PLINTH_R < ROOM_R - WALL_T - 0.4);
            for j in 0..k {
                assert!(slot(j).distance(at) > 2.0 * PLINTH_R + 0.9, "{j} and {k}");
            }
            assert!((b.slots[k].y - (l.base + PLINTH_H)).abs() < 1e-9);
        }
        // The wall and the lintel are solid, the roof is overhead.
        for k in 0..72 {
            let a = TAU * k as f64 / 72.0;
            let p = l.to_plan(dir(a) * (ROOM_R - WALL_T * 0.5));
            let door = a < door_angle() - 0.06 || a > TAU - door_angle() + 0.06;
            assert_eq!(blocked(p, y), !door, "the wall at {k}");
            assert!(blocked(p, l.base + DOOR_H + 0.4), "over the door at {k}");
        }
        assert!(blocked(hall, l.base + WALL_TOP + 0.2), "no roof");
        assert!(!blocked(hall, l.base + ROOF_UNDER.0 - 0.3), "a low ceiling");
        // The solid roof is never outside the drawn one.
        for f in &footprints() {
            if let Footprint::Disc { at, r, y0, y1 } = *f {
                if at == DVec2::ZERO && r > 1.0 {
                    assert!(y1 <= roof_top(r) + 1e-9);
                    assert!(y0 <= roof_under(r) + 1e-9);
                }
            }
        }
        // Everything stands on the plaza.
        for f in &fps {
            assert!(f.at().distance(l.pos) + f.reach() < l.plaza + 0.5);
        }
    }

    #[test]
    #[ignore = "daily (gameplay): scripts/check.sh --daily, and CI's first run of the day"]
    fn every_town_with_a_hero_hall_has_a_base_near_it() {
        for (s, pop) in [
            (1u64, 40_000.0),
            (3, 8_000.0),
            (5, 300.0),
            (7, 40_000.0),
            (9, 3_000.0),
            (11, 700_000.0),
        ] {
            let w = TownWorld::generate(Seed(s), TownParams::sample(Seed(s), pop));
            let Some(hall) = w
                .landmarks
                .iter()
                .find(|l| l.kind == LandmarkKind::HeroHall)
            else {
                continue;
            };
            let bases: Vec<&Landmark> = w
                .landmarks
                .iter()
                .filter(|l| l.kind == LandmarkKind::HeroBase)
                .collect();
            assert_eq!(bases.len(), 1, "seed {s}, {pop} people");
            let b = bases[0];
            assert!(b.pos.distance(hall.pos) <= REACH + 1.0);
            for o in &w.landmarks {
                if std::ptr::eq(b, o) {
                    continue;
                }
                assert!(
                    o.pos.distance(b.pos) > o.plaza + b.plaza + 10.0,
                    "seed {s}: the base crowds the {:?}",
                    o.kind
                );
            }
        }
    }
}
