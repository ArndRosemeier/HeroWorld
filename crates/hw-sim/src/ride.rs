//! What every vehicle that flies a set route or carries a hero shares: the
//! legs of a route (taxis, police cruisers) and the seat of a rider (taxis,
//! tube capsules). One home, so a taxi and a cruiser can never ease
//! differently and a rider is found by the same rule he was seated by.

use crate::Motion;
use bevy_ecs::prelude::*;
use glam::DVec3;

/// One stretch of a route: from `a` to `b` in `secs`, eased at both ends.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Leg {
    a: DVec3,
    b: DVec3,
    secs: f64,
}

/// Standing still at `p` for `secs` (a canopy opening, a wait).
pub(crate) fn hold(p: DVec3, secs: f64) -> Leg {
    Leg { a: p, b: p, secs }
}

/// From `a` to `b` at `speed`, with a moment to get going and to settle.
pub(crate) fn leg(a: DVec3, b: DVec3, speed: f64) -> Leg {
    Leg {
        a,
        b,
        secs: a.distance(b) / speed + 1.5,
    }
}

/// How long the whole route takes, in seconds.
pub(crate) fn secs(legs: &[Leg]) -> f64 {
    legs.iter().map(|l| l.secs).sum()
}

/// Where the legs have got to after `t` seconds, and how fast (the speed
/// is measured over the step `dt`).
pub(crate) fn fly(legs: &[Leg], t: f64, dt: f64) -> (DVec3, DVec3) {
    let at = |t: f64| {
        let mut left = t.max(0.0);
        for l in legs {
            if left <= l.secs {
                let u = left / l.secs;
                let e = hw_core::ease::s_curve(u);
                return l.a.lerp(l.b, e);
            }
            left -= l.secs;
        }
        legs.last().map_or(DVec3::ZERO, |l| l.b)
    };
    let p = at(t);
    (p, (at(t + dt) - p) / dt)
}

/// Puts the hero on a seat at `at` (the vehicle's place plus its seat).
pub(crate) fn seat(world: &mut World, hero: Entity, at: DVec3, vel: DVec3) {
    if let Some(mut m) = world.get_mut::<Motion>(hero) {
        m.set_if_neq(Motion(crate::collision::Body {
            pos: at,
            vel,
            grounded: false,
        }));
    }
}

/// Is this hero sitting in one of his own vehicles of `kind` among `all`?
/// `seat` is where that kind seats its rider, from its own place.
pub fn riding(
    hero: &hw_net::EntityState,
    all: &[hw_net::EntityState],
    kind: hw_net::EntityKind,
    seat: DVec3,
) -> bool {
    let p = DVec3::from_array(hero.pos);
    all.iter().any(|t| {
        t.kind == kind
            && t.owner == hero.owner
            && (DVec3::from_array(t.pos) + seat).distance(p) < 0.6
    })
}
