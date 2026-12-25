//! The nemesis: villains leave an unknown hero be, but a hero whose name is
//! in the papers makes an enemy of one of the gangs' people. That one
//! strikes when the hero can be reached in the street, escapes arrest,
//! comes back stronger each time, and is put away for good at their last
//! stand. A hero who loses to them loses nothing but the fight.

use glam::{DVec2, DVec3};
use hw_core::{NetId, Seed};
use hw_net::{EntityKind, Faction, InputState, PlayerId, PowerId, ToClient};
use hw_sim::balance::{bot_input, hero_sheet};
use hw_sim::collision::{Body, Obstacles};
use hw_sim::combat::EnemyKind;
use hw_sim::nemesis::{self, event};
use hw_sim::{Sim, GROUND_Y, TICK_HZ};
use std::sync::Arc;

const ME: PlayerId = PlayerId(1);

fn world(level: u8, powers: &[PowerId]) -> (Sim, NetId) {
    let mut sim = Sim::with_solids(Seed(11), Arc::new(Obstacles::flat(GROUND_Y)));
    sim.set_spawn((DVec2::ZERO, DVec2::X));
    let hero = sim.spawn_hero_with(
        ME,
        DVec3::new(0.0, GROUND_Y, 0.0),
        hero_sheet(level, powers),
    );
    sim.step();
    (sim, hero)
}

/// The events of the nemesis news in `news`, with the entity each names.
fn events(news: &[ToClient]) -> Vec<(u8, u32)> {
    news.iter()
        .filter_map(|m| match m {
            ToClient::Nemesis { event, id, .. } => Some((*event, *id)),
            _ => None,
        })
        .collect()
}

/// Plays the hero with the balance bot until `done` says so (or `seconds`
/// pass); returns every nemesis event on the way.
fn play(
    sim: &mut Sim,
    hero: NetId,
    seconds: f64,
    mut done: impl FnMut(&mut Sim, &[(u8, u32)]) -> bool,
) -> Vec<(u8, u32)> {
    let mut all = Vec::new();
    for t in 0..(seconds * TICK_HZ as f64) as u64 {
        let input = bot_input(sim, hero, t, None);
        sim.set_input(ME, input);
        sim.step();
        all.extend(events(&sim.take_news()));
        if done(sim, &all) {
            break;
        }
    }
    all
}

fn feud(sim: &mut Sim) -> hw_net::Feud {
    sim.sheet(ME).expect("the hero's sheet").nemesis
}

fn the_nemesis(sim: &mut Sim) -> Option<(NetId, hw_sim::combat::Fighter)> {
    sim.enemies()
        .into_iter()
        .find(|e| e.1 == EnemyKind::Nemesis && e.3.fighting())
        .map(|e| (e.0, e.3))
}

#[test]
fn nobody_takes_an_unknown_hero_personally() {
    // Level 3: the street talks, but the papers do not print the name.
    let (mut sim, hero) = world(3, &[PowerId::STRIKE, PowerId(10)]);
    sim.nemesis.hurry = true;
    sim.add_fight_spot_of(
        DVec3::new(20.0, GROUND_Y, 0.0),
        DVec2::NEG_X,
        EnemyKind::Greaser,
        1,
    );
    let said = play(&mut sim, hero, 60.0, |sim, _| sim.enemies().is_empty());
    assert!(sim.enemies().is_empty(), "the greaser is beaten");
    assert_eq!(feud(&mut sim).seed, 0);
    assert!(said.is_empty(), "{said:?}");
}

#[test]
fn a_famous_hero_makes_an_enemy_of_one_they_beat() {
    let (mut sim, hero) = world(8, &[PowerId::STRIKE, PowerId(10)]);
    sim.nemesis.hurry = true;
    // Mole folk first: nobody of theirs reads the papers.
    sim.add_fight_spot_of(
        DVec3::new(20.0, GROUND_Y, 0.0),
        DVec2::NEG_X,
        EnemyKind::Delver,
        1,
    );
    play(&mut sim, hero, 60.0, |sim, _| sim.enemies().is_empty());
    assert_eq!(feud(&mut sim).seed, 0, "a delver holds no grudge");
    // A syndicate gunsel does.
    sim.add_fight_spot_of(
        DVec3::new(-20.0, GROUND_Y, 0.0),
        DVec2::X,
        EnemyKind::Gunsel,
        1,
    );
    let said = play(&mut sim, hero, 90.0, |_, said| {
        said.iter().any(|e| e.0 == event::BORN)
    });
    let f = feud(&mut sim);
    assert_ne!(f.seed, 0, "the gunsel takes it personally: {said:?}");
    assert_eq!(f.gang as usize, Faction::Syndicate.index());
    assert_eq!((f.beaten, f.won, f.locked), (0, 0, 0));
    assert!(
        said.iter().any(|e| e.0 == event::BORN),
        "their first word comes over the radio: {said:?}"
    );
    // A name of their gang, the same on every machine.
    let (name, _) = nemesis::name(f.seed, f.gang);
    assert_eq!(nemesis::name(f.seed, f.gang).0, name);
    assert!(!name.is_empty());
    assert!(nemesis::line(event::BORN, 0).contains("{hero}"));
}

#[test]
fn they_strike_escape_arrest_and_come_back_stronger_until_their_last_stand() {
    let (mut sim, hero) = world(10, &[PowerId::STRIKE, PowerId(10)]);
    sim.nemesis.hurry = true;
    let tick = sim.tick;
    sim.nemesis
        .force(&mut sim.world, ME, Faction::Jackets, 0, tick);
    let seed = feud(&mut sim).seed;
    let mut health = Vec::new();
    for meeting in 0..=nemesis::LAST {
        // They say they are coming, then come, with their crew.
        let said = play(&mut sim, hero, 30.0, |sim, _| the_nemesis(sim).is_some());
        let (id, f) = the_nemesis(&mut sim).unwrap_or_else(|| {
            panic!(
                "no strike at meeting {meeting}: {said:?} hero {:?} {:?}",
                sim.body(hero),
                sim.fighter(hero).map(|f| (f.status, f.health))
            )
        });
        assert!(said.iter().any(|e| e.0 == event::COMING), "{said:?}");
        let here = if meeting == nemesis::LAST {
            event::LAST_STAND
        } else {
            event::HERE
        };
        assert!(said.contains(&(here, id.0)), "meeting {meeting}: {said:?}");
        assert_eq!(sim.nemesis.fighting(ME), Some(id));
        health.push(f.max_health);
        // (Some of the last crew may still be about: at least this many.)
        assert!(sim.enemies().len() > nemesis::CREW[meeting as usize] as usize);
        let kind = sim
            .snapshot()
            .into_iter()
            .find(|e| e.id == id)
            .expect("replicated");
        assert_eq!(kind.kind, EntityKind::Nemesis);
        let look = nemesis::look(seed, Faction::Jackets.index() as u8);
        assert_eq!(kind.mount, Some((id, look)));
        let (gang, name, woman, _) = nemesis::of_look(look);
        assert_eq!(gang, Faction::Jackets);
        assert_eq!((name, woman), nemesis::name(seed, gang.index() as u8));
        // The hero wins (this is about the feud's rules, not about how
        // hard the fight is: the bot goes for the nemesis and lets the
        // crew punch, so it gets health to spare).
        let mut strong = sim.fighter(hero).expect("hero");
        strong.max_health = 5_000.0;
        strong.health = 5_000.0;
        sim.set_fighter(hero, strong);
        let before = sim.sheet(ME).expect("sheet").lifetime;
        let said = play(&mut sim, hero, 400.0, |_, said| {
            said.iter()
                .any(|e| e.0 == event::ESCAPED || e.0 == event::LOCKED)
        });
        let now = feud(&mut sim);
        let earned = sim.sheet(ME).expect("sheet").lifetime - before;
        assert!(
            earned >= nemesis::BONUS[meeting as usize] as u32,
            "karma on top for beating them: {earned}"
        );
        if meeting < nemesis::LAST {
            assert!(said.contains(&(event::BEATEN, id.0)), "{said:?}");
            assert!(said.iter().any(|e| e.0 == event::ESCAPED), "{said:?}");
            assert_eq!(now.seed, seed, "the same one comes back");
            assert_eq!(now.beaten, meeting + 1);
        } else {
            assert!(said.contains(&(event::LOCKED, id.0)), "{said:?}");
            assert_eq!(now.seed, 0, "put away for good");
            assert_eq!(now.locked, 1);
            assert!(sim.police.out() > 0, "the Sky Patrol comes for them");
        }
    }
    assert!(
        health.windows(2).all(|w| w[1] > w[0] * 1.1),
        "tougher every time: {health:?}"
    );
    assert!(nemesis::CREW.windows(2).all(|w| w[1] >= w[0]));
    // Peace for now: nobody new while the hero has earned nothing since.
    assert!(!nemesis::ready_for_one(&sim.sheet(ME).expect("sheet")));
    let said = play(&mut sim, hero, 30.0, |_, _| false);
    assert!(said.is_empty(), "{said:?}");
    assert!(the_nemesis(&mut sim).is_none());
}

#[test]
fn a_hero_who_goes_down_is_gloated_over_and_keeps_what_they_have() {
    // No powers but Strike against a nemesis at their last stand.
    let (mut sim, hero) = world(1, &[PowerId::STRIKE]);
    sim.nemesis.hurry = true;
    let tick = sim.tick;
    sim.nemesis
        .force(&mut sim.world, ME, Faction::Lab, nemesis::LAST, tick);
    let before = sim.sheet(ME).expect("sheet");
    let said = play(&mut sim, hero, 240.0, |_, said| {
        said.iter().any(|e| e.0 == event::GLOATS)
    });
    assert!(said.iter().any(|e| e.0 == event::GLOATS), "{said:?}");
    let after = sim.sheet(ME).expect("sheet");
    assert_eq!(after.nemesis.won, 1);
    assert_eq!(
        after.nemesis.beaten,
        nemesis::LAST,
        "they are no weaker for it"
    );
    assert!(after.karma >= before.karma && after.lifetime >= before.lifetime);
    // They and their crew walk off and are gone; nobody is left standing
    // about, and the spot is free for the next time.
    sim.nemesis.hurry = false;
    for _ in 0..TICK_HZ * 45 {
        sim.set_input(ME, InputState::default());
        sim.step();
    }
    assert!(
        sim.enemies()
            .iter()
            .all(|e| !matches!(e.3.status, hw_net::Status::Standing)),
        "the crew left"
    );
    let _ = hero;
    assert!(!sim.nemesis.striking(ME));
}

#[test]
fn they_wait_until_the_hero_can_be_reached_in_the_street() {
    let (mut sim, hero) = world(8, &[PowerId::STRIKE]);
    sim.nemesis.hurry = true;
    let tick = sim.tick;
    sim.nemesis
        .force(&mut sim.world, ME, Faction::SkyPirates, 1, tick);
    // High in the air: nobody comes.
    for _ in 0..TICK_HZ * 20 {
        sim.set_body(
            hero,
            Body {
                pos: DVec3::new(0.0, GROUND_Y + 60.0, 0.0),
                vel: DVec3::ZERO,
                grounded: false,
            },
        );
        sim.set_input(ME, InputState::default());
        sim.step();
    }
    assert!(!sim.nemesis.striking(ME));
    assert!(the_nemesis(&mut sim).is_none());
    // Down in the street: they do, some way off, and walk up.
    sim.set_body(
        hero,
        Body {
            pos: DVec3::new(0.0, GROUND_Y, 0.0),
            vel: DVec3::ZERO,
            grounded: true,
        },
    );
    let mut came = None;
    for _ in 0..TICK_HZ * 20 {
        sim.set_input(ME, InputState::default());
        sim.step();
        if let Some((id, _)) = the_nemesis(&mut sim) {
            came = sim.position(id);
            break;
        }
    }
    let at = came.expect("they come once the hero is in the street");
    let d = at.distance(sim.position(hero).expect("hero"));
    assert!((15.0..60.0).contains(&d), "from round the corner: {d} m");
    // A pirate's crew: pirates.
    assert!(sim
        .enemies()
        .iter()
        .any(|e| matches!(e.1, EnemyKind::Buccaneer | EnemyKind::Gunner)));
}
