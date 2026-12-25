//! Destruction as a toy (`hw_sim::heave`): heroes tear real things out of
//! the street and throw them, thrown things crash for real, villains are
//! knocked into walls, felled posts land on people, and the town sends
//! the bill.

use glam::{DVec2, DVec3};
use hw_core::{NetId, Seed};
use hw_gen::urban::props::PropKind;
use hw_net::{EntityKind, FxKind, InputState, PlayerId, PowerId, Status, ToClient};
use hw_sim::balance::hero_sheet;
use hw_sim::collision::{Body, Obstacles, Solid};
use hw_sim::heave::{self, Heaved};
use hw_sim::{GeneratedTown, Sim, GROUND_Y, TICK_HZ};
use std::sync::Arc;

/// Tractor Beam: lifts and throws (see `hw_sim::powers`).
const LIFT: PowerId = PowerId(27);
const ME: PlayerId = PlayerId(1);

fn nearest(
    t: &GeneratedTown,
    want: impl Fn(PropKind) -> bool,
) -> (u64, hw_gen::urban::props::Prop) {
    let (spawn, _) = t.world.spawn_line();
    let a = &t.area;
    let k = (0..a.props.len())
        .filter(|&i| want(a.props[i].kind))
        .min_by(|&x, &y| {
            let d = |i: usize| a.props[i].pos.distance(spawn);
            d(x).total_cmp(&d(y))
        })
        .expect("a prop");
    (a.prop_ids[k].0, a.props[k])
}

fn press(sim: &mut Sim, input: InputState, ticks: u64) -> Vec<hw_net::Fx> {
    let mut seen = Vec::new();
    for k in 0..ticks {
        sim.set_input(
            ME,
            if k == 0 {
                input
            } else {
                InputState {
                    target: input.target,
                    ..Default::default()
                }
            },
        );
        sim.step();
        seen.extend(sim.fx().iter().copied());
    }
    seen
}

fn heaved(sim: &mut Sim) -> Vec<(NetId, Heaved)> {
    sim.world
        .query::<(&hw_sim::Net, &Heaved)>()
        .iter(&sim.world)
        .map(|(n, h)| (n.0, *h))
        .collect()
}

/// A hero of `level` with the lifting power, standing beside prop `p`.
fn hero_beside(sim: &mut Sim, p: &hw_gen::urban::props::Prop, level: u8) -> NetId {
    let hero = sim.spawn_hero_with(ME, DVec3::ZERO, hero_sheet(level, &[LIFT]));
    let side = DVec2::new(p.dir.y, -p.dir.x);
    let at = p.pos + side * 2.2;
    sim.set_body(
        hero,
        Body {
            pos: DVec3::new(at.x, p.y, at.y),
            ..Default::default()
        },
    );
    sim.step();
    hero
}

#[test]
fn a_lamp_post_torn_loose_is_gone_from_the_street_for_everyone() {
    let t = GeneratedTown::generate(Seed(1), 6000.0);
    let (i, lamp) = nearest(&t, |k| matches!(k, PropKind::Lamp(_)));
    let mut sim = Sim::for_town(Seed(1), &t);
    let hero = hero_beside(&mut sim, &lamp, 5);
    let solids = sim.solids();
    let post = DVec3::new(lamp.pos.x, lamp.y + 1.0, lamp.pos.y);
    assert!(solids.solid_at(post), "the lamp post stops nobody");
    let lift = InputState {
        power: LIFT.0,
        ..Default::default()
    };
    let fx = press(&mut sim, lift, 3);
    assert!(fx.iter().any(|e| e.kind == FxKind::Lift && e.from == hero));
    // The hero holds the lamp post itself, not a chunk of street.
    let held = heaved(&mut sim);
    assert_eq!(held.len(), 1);
    assert_eq!(held[0].1.kind, lamp.kind);
    assert_eq!(held[0].1.prop, i);
    assert_eq!(sim.fighter(hero).unwrap().carrying, Some(held[0].0));
    // It is gone from where it stood: clients are told, late joiners too,
    // and nobody bumps into thin air.
    assert!(sim.street.broken[&i].taken);
    let news = sim.take_news();
    assert!(news
        .iter()
        .any(|m| matches!(m, ToClient::PropsTaken { props, live: true } if props.contains(&i))));
    assert!(sim
        .street
        .snapshot()
        .iter()
        .any(|m| matches!(m, ToClient::PropsTaken { props, live: false } if props.contains(&i))));
    assert!(
        !solids.solid_at(post),
        "a post that was carried off is still solid"
    );
    // Clients are told what it is, so they draw the real thing.
    let state = sim
        .snapshot()
        .into_iter()
        .find(|e| e.id == held[0].0)
        .expect("replicated");
    assert_eq!(state.kind, EntityKind::Heaved);
    let (kind, scale) = heave::of_mount(&PropKind::all(), state.mount.unwrap()).unwrap();
    assert_eq!(kind, lamp.kind);
    assert!((scale - lamp.scale).abs() < 0.07);
    // And it is on the hero's bill.
    assert!(sim.damage.collateral[&ME] > 0.0);
}

#[test]
#[ignore = "daily (gameplay): scripts/check.sh --daily, and CI's first run of the day"]
fn a_weak_hero_cannot_lift_a_statue_or_a_car() {
    let t = GeneratedTown::generate(Seed(1), 6000.0);
    let (_, car) = nearest(&t, |k| matches!(k, PropKind::Car(..)));
    let mut sim = Sim::for_town(Seed(1), &t);
    // Mighty Heave: a plain lift.
    let plain = PowerId(59);
    assert_eq!(hw_sim::powers::def_of(plain).name, "Mighty Heave");
    let hero = sim.spawn_hero_with(ME, DVec3::ZERO, hero_sheet(1, &[plain]));
    let side = DVec2::new(car.dir.y, -car.dir.x);
    let at = car.pos + side * 2.2;
    sim.set_body(
        hero,
        Body {
            pos: DVec3::new(at.x, car.y, at.y),
            ..Default::default()
        },
    );
    sim.step();
    let fx = press(
        &mut sim,
        InputState {
            power: plain.0,
            ..Default::default()
        },
        3,
    );
    assert!(fx.iter().any(|e| e.kind == FxKind::Lift));
    // Something lighter in reach, or a chunk of street: never the car.
    assert!(heaved(&mut sim)
        .iter()
        .all(|h| !matches!(h.1.kind, PropKind::Car(..))));
}

#[test]
#[ignore = "daily (gameplay): scripts/check.sh --daily, and CI's first run of the day"]
fn a_car_thrown_at_a_house_breaks_its_wall_and_is_billed() {
    let t = GeneratedTown::generate(Seed(1), 6000.0);
    let mut sim = Sim::for_town(Seed(1), &t);
    let solids = sim.solids();
    // A parked car with a house across the pavement.
    let (spawn, _) = t.world.spawn_line();
    let mut cars: Vec<&hw_gen::urban::props::Prop> = t
        .area
        .props
        .iter()
        .filter(|p| matches!(p.kind, PropKind::Car(..)))
        .collect();
    cars.sort_by(|a, b| a.pos.distance(spawn).total_cmp(&b.pos.distance(spawn)));
    let (car, feet, aim) = cars
        .into_iter()
        .take(60)
        .find_map(|c| heave::throwing_spot(&solids, c).map(|(feet, aim)| (*c, feet, aim)))
        .expect("a parked car near a house");
    let hero = hero_beside(&mut sim, &car, 20);
    assert!(sim.position(hero).unwrap().distance(feet) < 0.5);
    let lift = InputState {
        power: LIFT.0,
        ..Default::default()
    };
    press(&mut sim, lift, 3);
    let held = heaved(&mut sim);
    assert!(
        held.iter().any(|h| matches!(h.1.kind, PropKind::Car(..))),
        "lifted {:?}",
        held.iter().map(|h| h.1.kind).collect::<Vec<_>>()
    );
    let before = sim.damage.collateral.get(&ME).copied().unwrap_or(0.0);
    press(&mut sim, InputState::default(), TICK_HZ as u64);
    let throw = InputState {
        aim: aim.as_vec3().to_array(),
        ..lift
    };
    let fx = press(&mut sim, throw, TICK_HZ as u64 * 3);
    assert!(fx.iter().any(|e| e.kind == FxKind::Throw));
    assert!(
        !sim.damage.buildings.is_empty(),
        "the car broke no wall (aim {aim:?})"
    );
    assert!(sim.damage.collateral[&ME] > before);
    assert!(sim
        .take_news()
        .iter()
        .any(|m| matches!(m, ToClient::Impact { broke: true, .. })));
    // The dust settles and the bill comes: karma goes, the level stays.
    let lifetime = sim.sheet(ME).unwrap().lifetime;
    let quiet = (heave::BILL_QUIET * TICK_HZ as f64) as u64 + 2;
    let fx = press(&mut sim, InputState::default(), quiet);
    let bill = fx
        .iter()
        .find(|e| e.kind == FxKind::Bill && e.to == hero)
        .expect("no bill came");
    // The test hero has no karma to give: it is owed.
    assert!(bill.knock);
    assert!(sim.bills.owed[&ME] > 0);
    assert_eq!(sim.sheet(ME).unwrap().lifetime, lifetime);
}

fn arena(seed: u64, wall: Option<Solid>) -> Sim {
    let mut o = Obstacles::flat(GROUND_Y);
    if let Some(w) = wall {
        o.add(w);
    }
    let mut sim = Sim::with_solids(Seed(seed), Arc::new(o));
    sim.set_spawn((DVec2::new(35.0, 35.0), DVec2::X));
    sim
}

fn ground(x: f64, z: f64) -> DVec3 {
    DVec3::new(x, GROUND_Y, z)
}

#[test]
#[ignore = "daily (gameplay): scripts/check.sh --daily, and CI's first run of the day"]
fn what_is_thrown_hits_everyone_where_it_lands() {
    let mut sim = arena(3, None);
    let hero = sim.spawn_hero_with(ME, ground(0.0, 0.0), hero_sheet(5, &[LIFT]));
    sim.step();
    sim.add_fight_spot(ground(12.0, 0.0), DVec2::new(-1.0, 0.0));
    let villains = sim.enemies();
    assert!(villains.len() >= 3);
    let target = villains[0].0;
    // The others crowd round the one aimed at.
    for (k, (id, ..)) in villains.iter().enumerate().skip(1) {
        let at = villains[0].2 + DVec3::new(0.0, 0.0, 0.9 * k as f64 - 1.4);
        sim.set_body(
            *id,
            Body {
                pos: at,
                grounded: true,
                ..Default::default()
            },
        );
    }
    let lift = InputState {
        power: LIFT.0,
        target: Some(target),
        ..Default::default()
    };
    press(&mut sim, lift, 20);
    assert!(sim.fighter(hero).unwrap().carrying.is_some());
    let fx = press(&mut sim, lift, TICK_HZ as u64 * 2);
    let hit: std::collections::BTreeSet<NetId> = fx
        .iter()
        .filter(|e| e.kind == FxKind::ThrowHit && e.amount > 0)
        .map(|e| e.to)
        .collect();
    assert!(hit.contains(&target));
    assert!(
        hit.len() >= 2,
        "only {hit:?} of {:?} were hit",
        villains.iter().map(|v| v.0).collect::<Vec<_>>()
    );
}

#[test]
#[ignore = "daily (gameplay): scripts/check.sh --daily, and CI's first run of the day"]
fn a_villain_knocked_into_a_wall_is_hurt_by_it() {
    // A wall across the way, 3 m behind the villain.
    let wall = Solid {
        origin: DVec2::new(7.0, -10.0),
        along: DVec2::Y,
        inward: DVec2::X,
        min: DVec2::ZERO,
        max: DVec2::new(20.0, 1.0),
        y0: GROUND_Y,
        y1: GROUND_Y + 6.0,
    };
    let mut sim = arena(5, Some(wall));
    // Haymaker: a big punch that knocks down.
    let punch = PowerId(55);
    assert_eq!(hw_sim::powers::def_of(punch).name, "Haymaker");
    let hero = sim.spawn_hero_with(ME, ground(3.0, 0.0), hero_sheet(8, &[punch]));
    sim.step();
    sim.add_fight_spot(ground(4.6, 0.0), DVec2::new(-1.0, 0.0));
    let villains = sim.enemies();
    let brute = villains[0].0;
    for (id, _, _, mut f) in villains.into_iter().skip(1) {
        f.status = Status::Down;
        f.health = 0.0;
        f.until = u64::MAX;
        sim.set_fighter(id, f);
    }
    sim.set_body(
        brute,
        Body {
            pos: ground(4.6, 0.0),
            grounded: true,
            ..Default::default()
        },
    );
    let mut slammed = false;
    for _ in 0..6 {
        let fx = press(
            &mut sim,
            InputState {
                power: punch.0,
                target: Some(brute),
                ..Default::default()
            },
            TICK_HZ as u64 * 2,
        );
        // The punch itself is a Hit; the wall's is the thrown-thing hit.
        slammed |= fx
            .iter()
            .any(|e| e.kind == FxKind::ThrowHit && e.to == brute && e.from == hero);
        let b = sim.enemies().into_iter().find(|e| e.0 == brute);
        if slammed || b.is_none_or(|b| b.3.status == Status::Down) {
            break;
        }
        // Back in front of the wall for another go.
        sim.set_body(
            brute,
            Body {
                pos: ground(4.6, 0.0),
                grounded: true,
                ..Default::default()
            },
        );
    }
    assert!(slammed, "the villain never hit the wall");
}

#[test]
#[ignore = "daily (gameplay): scripts/check.sh --daily, and CI's first run of the day"]
fn the_town_takes_its_bill_from_unspent_karma_only() {
    let mut sim = arena(7, None);
    let mut sheet = hero_sheet(5, &[LIFT]);
    sheet.karma = 20;
    let hero = sim.spawn_hero_with(ME, ground(0.0, 0.0), sheet);
    sim.step();
    let lifetime = sim.sheet(ME).unwrap().lifetime;
    // Three wrecked cars' worth.
    sim.damage.collateral.insert(ME, 36_000.0);
    let cost = heave::bill_karma(36_000.0, 1.0);
    assert!(cost > 20);
    let quiet = (heave::BILL_QUIET * TICK_HZ as f64) as u64 + 3;
    let fx = press(&mut sim, InputState::default(), quiet);
    let bills: Vec<_> = fx.iter().filter(|e| e.kind == FxKind::Bill).collect();
    assert_eq!(bills.len(), 1, "{bills:?}");
    assert_eq!(bills[0].to, hero);
    assert_eq!(bills[0].amount, 20);
    assert_eq!(bills[0].theme, 36);
    assert!(bills[0].knock, "the rest is owed");
    let s = sim.sheet(ME).unwrap();
    assert_eq!(s.karma, 0);
    assert_eq!(s.lifetime, lifetime, "a bill never costs a level");
    assert_eq!(sim.bills.owed[&ME], cost - 20);
    // Nothing more while nothing more breaks.
    let fx = press(&mut sim, InputState::default(), quiet * 2);
    assert!(fx.iter().all(|e| e.kind != FxKind::Bill));
}

/// A hero of `level` punches the town's water tower at its foot, a gang
/// standing where it would come down. Did it fall, and how many of the
/// gang did it hit?
fn tower_felled_by(level: u8) -> (bool, usize) {
    let t = GeneratedTown::generate(Seed(1), 6000.0);
    let (i, tower) = nearest(&t, |k| k == PropKind::WaterTower);
    let mut sim = Sim::for_town(Seed(1), &t);
    // Nobody lifts a water tower, whatever their strength.
    assert!(!sim
        .street
        .liftable_near(tower.pos, 10.0, f32::MAX)
        .iter()
        .any(|(k, _)| *k == i));
    // The hero west of it, the gang 9 to 12 m east: where the tank lands.
    let foot = DVec3::new(tower.pos.x, tower.y, tower.pos.y);
    let hero = sim.spawn_hero_with(ME, DVec3::ZERO, hero_sheet(level, &[LIFT]));
    sim.set_body(
        hero,
        Body {
            pos: foot - DVec3::X * 3.4,
            ..Default::default()
        },
    );
    sim.step();
    sim.add_fight_spot(foot + DVec3::X * 30.0, DVec2::new(-1.0, 0.0));
    let gang = sim.enemies();
    assert!(gang.len() >= 3);
    for (k, (id, ..)) in gang.iter().enumerate() {
        sim.set_body(
            *id,
            Body {
                pos: foot + DVec3::new(9.0 + (k % 3) as f64 * 1.5, 0.0, (k / 3) as f64 * 1.2 - 0.6),
                grounded: true,
                ..Default::default()
            },
        );
    }
    let smash = InputState {
        smash: true,
        aim: [1.0, 0.0, 0.0],
        ..Default::default()
    };
    let fx = press(&mut sim, smash, 10);
    let hit: std::collections::BTreeSet<NetId> = fx
        .iter()
        .filter(|e| e.kind == FxKind::ThrowHit && e.amount > 0)
        .map(|e| e.to)
        .collect();
    // It never comes down through the house beside it.
    if let Some(b) = sim.street.broken.get(&i) {
        let yaw = hw_sim::props::byte_to_yaw(b.fell);
        let way = DVec2::new(yaw.sin(), yaw.cos());
        let solids = sim.solids();
        for k in 2..=7 {
            let q = tower.pos + way * (2.0 * k as f64);
            assert!(
                !solids.solid_at(DVec3::new(q.x, tower.y + 5.0, q.y)),
                "the tower lies in a house, {} m from its foot",
                2 * k
            );
        }
    }
    (sim.street.broken.contains_key(&i), hit.len())
}

#[test]
#[ignore = "daily (gameplay): scripts/check.sh --daily, and CI's first run of the day"]
fn a_water_tower_felled_by_a_strong_hero_comes_down_on_the_gang() {
    assert_eq!(tower_felled_by(4), (false, 0), "a level 4 hero fells it");
    let (fell, hit) = tower_felled_by(6);
    assert!(fell, "a level 6 hero cannot fell it");
    assert!(hit >= 2, "the tower came down on {hit} of the gang");
}
