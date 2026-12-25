//! The nemesis in a whole generated town: wherever in the street the hero
//! stands, they and their crew appear on open ground (never in a house or
//! a wall), some way off, and walk up to the hero.

use glam::{DVec2, DVec3};
use hw_core::Seed;
use hw_net::{Faction, InputState, PlayerId};
use hw_sim::collision::Body;
use hw_sim::combat::{room_to_stand, EnemyKind};
use hw_sim::{GeneratedTown, Sim, TICK_HZ};

const ME: PlayerId = PlayerId(1);

#[test]
#[ignore = "daily (gameplay): scripts/check.sh --daily, and CI's first run of the day"]
fn they_come_round_a_corner_of_the_real_town_and_reach_the_hero() {
    let seed = Seed(3);
    let town = GeneratedTown::generate(seed, 20_000.0);
    let solids = town.obstacles.clone();
    let mut sim = Sim::for_town(seed, &town);
    sim.nemesis.hurry = true;
    let hero = sim.spawn_at_start(ME);
    let mut hidden = 0;
    let gangs = [
        Faction::Jackets,
        Faction::Syndicate,
        Faction::Lab,
        Faction::SkyPirates,
    ];
    for k in 0..8u32 {
        // Somewhere else along the streets each time.
        let at = sim.spawn_point(k * 7);
        sim.set_body(
            hero,
            Body {
                pos: at,
                vel: DVec3::ZERO,
                grounded: false,
            },
        );
        let stand = |sim: &mut Sim| {
            let mut f = sim.fighter(hero).expect("hero");
            f.health = f.max_health;
            sim.set_fighter(hero, f);
            sim.set_input(ME, InputState::default());
            sim.step();
        };
        sim.nemesis.hurry = true;
        let tick = sim.tick;
        sim.nemesis.force(
            &mut sim.world,
            ME,
            gangs[k as usize % 4],
            (k % 4) as u8,
            tick,
        );
        let mut came = None;
        for _ in 0..TICK_HZ * 30 {
            stand(&mut sim);
            if let Some(id) = sim.nemesis.fighting(ME) {
                came = Some(id);
                break;
            }
        }
        let id = came.unwrap_or_else(|| {
            panic!(
                "nobody came to {at:?} (place {k}): {}",
                sim.nemesis.why_not(&mut sim.world, ME)
            )
        });
        // (Other villains live in this town: theirs are those beside them.)
        let from = sim.position(id).expect("the nemesis");
        let crew: Vec<_> = sim
            .enemies()
            .into_iter()
            .filter(|e| e.2.distance(from) < 30.0)
            .collect();
        assert!(crew.len() >= 2, "a crew comes along");
        for (_, kind, p, _) in &crew {
            let flat = DVec2::new(p.x, p.z);
            assert!(
                room_to_stand(&solids, flat, p.y),
                "place {k}: a {kind:?} stands in something solid at {p:?}"
            );
            assert!(
                solids.inside(*p + DVec3::Y).is_none(),
                "place {k}: a {kind:?} stands in a building at {p:?}"
            );
            let d = p.distance(at);
            assert!(
                (10.0..70.0).contains(&d),
                "place {k}: {d:.0} m from the hero"
            );
        }
        if !hw_sim::combat::in_sight(&solids, at + DVec3::Y * 1.2, from + DVec3::Y * 1.2) {
            hidden += 1;
        }
        // They walk up (and shoot on the way; the hero just stands there).
        let mut nearest = f64::INFINITY;
        for _ in 0..TICK_HZ * 40 {
            stand(&mut sim);
            let Some(p) = sim.position(id) else { break };
            nearest = nearest.min(p.distance(at));
            if nearest < 12.0 {
                break;
            }
        }
        assert!(
            nearest < 12.0,
            "place {k}: the nemesis came no nearer than {nearest:.0} m from {from:?} to {at:?}"
        );
        // Away with them, for the next place.
        sim.nemesis.hurry = false;
        let all: Vec<_> = sim.enemies().into_iter().map(|e| (e.0, e.3)).collect();
        for (v, mut f) in all {
            f.health = 0.0;
            f.status = hw_net::Status::Down;
            sim.set_fighter(v, f);
        }
        for _ in 0..TICK_HZ * 12 {
            stand(&mut sim);
        }
        assert!(
            !sim.enemies()
                .iter()
                .any(|e| e.1 == EnemyKind::Nemesis && e.3.fighting()),
            "place {k}: the nemesis is gone"
        );
    }
    assert!(hidden >= 3, "mostly from out of sight: {hidden} of 8");
}
