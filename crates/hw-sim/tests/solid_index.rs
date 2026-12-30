//! Big buildings keep an index of where their solids lie, so a body looks
//! only at those by it. The index must change nothing: floors, free room,
//! lines of sight and every step of a moving body are the ones found by
//! going through every solid.

use glam::{DVec2, DVec3};
use hw_core::seed::Xorshift;
use hw_core::Seed;
use hw_sim::collision::Body;
use hw_sim::{GeneratedTown, Sim};

#[test]
#[ignore = "daily (slow blocker): scripts/check.sh --daily, and CI's first run of the day"]
fn the_index_finds_what_going_through_every_solid_finds() {
    let town = GeneratedTown::generate(Seed(3), 20_000.0);
    let sim = Sim::for_town(Seed(3), &town);
    let solids = sim.solids();
    let start = sim.spawn_point(1);
    let mut x = Xorshift(0x51ab_0c0f_fee0_0d17);
    let mut rnd = move |lo: f64, hi: f64| lo + (hi - lo) * x.f64();
    // Both ways, one after the other, for the same question.
    let both = |ask: &dyn Fn() -> String| {
        solids.scan_every_solid(true);
        let plain = ask();
        solids.scan_every_solid(false);
        (ask(), plain)
    };
    let (mut blocked, mut walled, mut raised) = (0, 0, 0);
    for n in 0..4000 {
        // Round the start, in the streets and in the houses, at street
        // height and up the storeys.
        let at = DVec2::new(start.x + rnd(-220.0, 220.0), start.z + rnd(-220.0, 220.0));
        let ground = solids.ground_at(at);
        let y = ground
            + if n % 3 == 0 {
                rnd(0.0, 30.0)
            } else {
                rnd(0.0, 1.0)
            };
        let p = DVec3::new(at.x, y, at.y);

        let (a, b) = both(&|| format!("{:?}", solids.floor_under(at, y + 0.6)));
        assert_eq!(a, b, "the floor under {p}");
        raised += usize::from(a != format!("{ground:?}"));

        let r = rnd(0.3, 4.0);
        let points: Vec<DVec3> = (0..12)
            .map(|k| {
                let turn = k as f64 * 0.7;
                p + DVec3::new(turn.cos() * r * 0.9, (k % 2) as f64, turn.sin() * r * 0.9)
            })
            .collect();
        let (a, b) = both(&|| format!("{}", solids.all_passable(at, r, &points)));
        assert_eq!(a, b, "free room round {p} within {r}");

        let to = p + DVec3::new(rnd(-25.0, 25.0), rnd(-2.0, 2.0), rnd(-25.0, 25.0));
        let (a, b) = both(&|| format!("{}", solids.line_blocked(p, to)));
        assert_eq!(a, b, "the line from {p} to {to}");
        blocked += usize::from(a == "true");

        // A body walking (and now and then flung) from here for a second.
        let speed = if n % 7 == 0 { 40.0 } else { 5.0 };
        let vel = DVec3::new(rnd(-speed, speed), rnd(-3.0, 3.0), rnd(-speed, speed));
        let (a, b) = both(&|| {
            let mut body = Body {
                pos: p,
                vel,
                grounded: n % 2 == 0,
            };
            let mut steps = String::new();
            for k in 0..30 {
                if k % 2 == 0 {
                    solids.walk_body(&mut body, 1.0 / 30.0);
                } else {
                    solids.move_body(&mut body, 1.0 / 30.0);
                }
                steps += &format!("{:?} {:?} {}; ", body.pos, body.vel, body.grounded);
            }
            steps
        });
        assert_eq!(a, b, "a body from {p} at {vel}");
        // Stopped or turned by a wall: no longer moving as it set out.
        let kept = format!("{:?} {}; ", DVec3::new(vel.x, 0.0, vel.z), true);
        walled += usize::from(!a.ends_with(&kept));
    }
    // The questions met walls and floors, not open ground alone.
    assert!(blocked > 300, "{blocked} lines blocked");
    assert!(raised > 300, "{raised} floors above the ground");
    assert!(walled > 300, "{walled} bodies met a wall");
}
