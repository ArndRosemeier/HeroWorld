//! Incidents come to the heroes: one starts near a hero after a while, the
//! wrist radio hears of it, beating its villains resolves it (karma for the
//! heroes there), and one nobody answers times out and its villains leave.

use glam::DVec3;
use hw_core::Seed;
use hw_net::{PlayerId, Status, ToClient};
use hw_sim::collision::Body;
use hw_sim::incidents::{self, Hurt, State, FARTHEST_AFOOT, NEAREST_AFOOT};
use hw_sim::{GeneratedTown, Sim, TICK_HZ};

fn news_of(sim: &mut Sim) -> Vec<(u32, u8, [f32; 3], u8)> {
    sim.take_news()
        .into_iter()
        .filter_map(|m| match m {
            ToClient::Incident {
                id,
                kind,
                at,
                state,
                ..
            } => Some((id, kind, at, state)),
            _ => None,
        })
        .collect()
}

fn run(sim: &mut Sim, seconds: f64, news: &mut Vec<(u32, u8, [f32; 3], u8)>) {
    for _ in 0..(seconds * TICK_HZ as f64) as u64 {
        sim.step();
        news.extend(news_of(sim));
    }
}

#[test]
#[ignore = "daily (gameplay): scripts/check.sh --daily, and CI's first run of the day"]
fn an_incident_starts_near_a_hero_and_is_resolved_by_beating_its_villains() {
    let town = GeneratedTown::generate(Seed(3), 20_000.0);
    let mut sim = Sim::for_town(Seed(3), &town);
    let me = PlayerId(1);
    let hero = sim.spawn_hero(me, sim.spawn_point(1));
    // A fight (the dice might otherwise pick a car crash or a fire).
    sim.incidents.next_kind = Some(incidents::IncidentKind::Robbery);
    let mut news = Vec::new();
    run(&mut sim, incidents::FIRST_SECONDS + 2.0, &mut news);
    assert_eq!(sim.incidents.open.len(), 1, "no incident yet");
    let inc = sim.incidents.open[0].clone();
    assert!(
        news.iter().any(|n| n.0 == inc.id && n.3 == 0),
        "not on the radio"
    );
    let d = sim.position(hero).unwrap().distance(inc.at);
    // A hero on foot: near enough to run to.
    assert!(
        d > NEAREST_AFOOT - 1.0 && d < FARTHEST_AFOOT + 1.0,
        "{d:.0} m away"
    );
    // Run there and beat them all at once (a cheat); the police take them.
    sim.set_body(
        hero,
        Body {
            pos: inc.at + DVec3::new(0.0, 1.0, 20.0),
            vel: DVec3::ZERO,
            grounded: false,
        },
    );
    sim.step();
    let karma = sim.sheet(me).unwrap().karma;
    for (id, _, at, mut f) in sim.enemies() {
        if at.distance(inc.at) < 30.0 {
            f.health = 0.0;
            f.status = Status::Down;
            f.until = sim.tick;
            sim.set_fighter(id, f);
        }
    }
    run(&mut sim, 15.0, &mut news);
    assert!(
        news.iter().any(|n| n.0 == inc.id && n.3 == 1),
        "not resolved: {news:?}"
    );
    assert!(sim.incidents.open.iter().all(|i| i.id != inc.id));
    assert!(sim.sheet(me).unwrap().karma > karma + 20, "no karma for it");
}

#[test]
#[ignore = "daily (gameplay): scripts/check.sh --daily, and CI's first run of the day"]
fn an_unanswered_incident_times_out_and_more_follow() {
    let town = GeneratedTown::generate(Seed(3), 20_000.0);
    let mut sim = Sim::for_town(Seed(3), &town);
    sim.spawn_hero(PlayerId(1), sim.spawn_point(1));
    // A rescue: an unanswered fight far from players is taken on by the
    // town's NPC heroes (see `hw_sim::npcheroes`), so it would not time out.
    sim.incidents.next_kind = Some(incidents::IncidentKind::CarCrash);
    let mut news = Vec::new();
    run(
        &mut sim,
        incidents::FIRST_SECONDS + incidents::TIMEOUT_SECONDS + 5.0,
        &mut news,
    );
    let first = news[0].0;
    assert!(
        news.iter().any(|n| n.0 == first && n.3 == 2),
        "never timed out"
    );
    // Others started meanwhile, a minute or more apart; never more than
    // the radio wants at once.
    let started: Vec<u32> = news.iter().filter(|n| n.3 == 0).map(|n| n.0).collect();
    assert!(started.len() >= 3, "{started:?}");
    assert!(sim.incidents.open.len() <= incidents::wanted(1));
    assert!(sim.incidents.open.iter().all(|i| i.state == State::Open));
    // Its villains left.
    let at = DVec3::from_array(news[0].2.map(|v| v as f64));
    assert!(sim.enemies().iter().all(|e| e.2.distance(at) > 30.0));
}

#[test]
#[ignore = "daily (gameplay): scripts/check.sh --daily, and CI's first run of the day"]
fn heroes_get_people_out_of_a_fire_one_by_one() {
    use hw_net::InputState;
    use hw_sim::incidents::IncidentKind;
    let town = GeneratedTown::generate(Seed(3), 20_000.0);
    let mut sim = Sim::for_town(Seed(3), &town);
    let me = PlayerId(1);
    let hero = sim.spawn_hero(me, sim.spawn_point(1));
    sim.incidents.next_kind = Some(IncidentKind::Fire);
    let mut news = Vec::new();
    run(&mut sim, incidents::FIRST_SECONDS + 2.0, &mut news);
    let inc = sim.incidents.open[0].clone();
    assert_eq!(inc.kind, IncidentKind::Fire);
    assert_eq!(inc.left, 3);
    let karma = sim.sheet(me).unwrap().karma;
    // Standing by does nothing; holding the help key next to each gets
    // them out in turn.
    for k in (0..3u8).rev() {
        let next = *sim.incidents.open[0].victims().last().unwrap();
        sim.set_body(
            hero,
            Body {
                pos: next + DVec3::new(0.0, 0.2, 0.0) + (inc.at - next) * 0.5,
                vel: DVec3::ZERO,
                grounded: true,
            },
        );
        sim.set_input(me, InputState::default());
        run(&mut sim, 1.0, &mut news);
        assert_eq!(sim.incidents.open[0].left, k + 1, "freed without help");
        sim.set_input(
            me,
            InputState {
                revive: true,
                ..Default::default()
            },
        );
        run(
            &mut sim,
            IncidentKind::Fire.rescue_seconds() + 0.5,
            &mut news,
        );
        if k > 0 {
            assert_eq!(sim.incidents.open[0].left, k, "not got out");
        }
    }
    // The last one out is hurt, in the hero's arms; the rescue is not done
    // until they reach the ambulance.
    run(&mut sim, 1.5, &mut news);
    let open = sim.incidents.open[0].clone();
    assert_eq!(open.left, 0);
    assert!(
        matches!(open.hurt, Some(Hurt::Carried(_))),
        "nobody carries the hurt one: {:?}",
        open.hurt
    );
    assert!(
        !news.iter().any(|n| n.0 == inc.id && n.3 == 1),
        "done too soon"
    );
    let (medic, _) = open.medic.expect("an ambulance");
    let away = glam::DVec2::new(medic.x - inc.at.x, medic.z - inc.at.z).length();
    assert!(
        (20.0..120.0).contains(&away),
        "the ambulance is {away:.0} m off"
    );
    // Dropped (say the carrier was knocked down): lying there until a hero
    // lifts them again.
    let lying = inc.at + DVec3::new(2.0, 0.0, 0.0);
    sim.incidents.open[0].hurt = Some(Hurt::Lying(lying));
    sim.set_body(
        hero,
        Body {
            pos: lying + DVec3::new(1.0, 0.2, 0.0),
            vel: DVec3::ZERO,
            grounded: true,
        },
    );
    run(&mut sim, incidents::LIFT_SECONDS + 0.5, &mut news);
    assert!(matches!(sim.incidents.open[0].hurt, Some(Hurt::Carried(_))));
    // Handed to the medic: done.
    sim.set_input(me, InputState::default());
    sim.set_body(
        hero,
        Body {
            pos: medic + DVec3::new(1.5, 0.2, 0.0),
            vel: DVec3::ZERO,
            grounded: true,
        },
    );
    run(&mut sim, 1.5, &mut news);
    assert!(
        news.iter().any(|n| n.0 == inc.id && n.3 == 1),
        "the fire incident was not resolved"
    );
    assert!(sim.sheet(me).unwrap().karma > karma + 30, "no karma for it");
}

#[test]
#[ignore = "daily (gameplay): scripts/check.sh --daily, and CI's first run of the day"]
fn a_mugging_has_a_victim_and_the_crooks_turn_on_a_hero_who_steps_in() {
    use hw_net::EntityKind;
    let town = GeneratedTown::generate(Seed(3), 20_000.0);
    let mut sim = Sim::for_town(Seed(3), &town);
    let me = PlayerId(1);
    let hero = sim.spawn_hero(me, sim.spawn_point(1));
    sim.incidents.first_after = 0.0;
    sim.incidents.next_kind = Some(incidents::IncidentKind::Mugging);
    let mut news = Vec::new();
    run(&mut sim, 1.5, &mut news);
    let inc = sim.incidents.open[0].clone();
    assert_eq!(inc.kind, incidents::IncidentKind::Mugging);
    let victim = |sim: &mut Sim| {
        sim.snapshot()
            .into_iter()
            .find(|e| e.kind == EntityKind::Bystander)
    };
    // People near it notice: a mugging alarm while it lasts.
    let mugging_alarm = |sim: &Sim| {
        sim.alarms
            .active()
            .any(|a| a.kind == hw_sim::alarms::AlarmKind::Mugging)
    };
    assert!(mugging_alarm(&sim), "bystanders notice the mugging");
    let v = victim(&mut sim).expect("someone is being mugged");
    let at = DVec3::from_array(v.pos);
    assert!(at.distance(inc.at) < 5.0);
    // A hero watching from across the street is not their business.
    let face = DVec3::new(inc.facing.x, 0.0, inc.facing.y);
    let stand = |sim: &mut Sim, d: f64| {
        sim.set_body(
            hero,
            Body {
                pos: inc.at + face * d + DVec3::Y * 0.1,
                vel: DVec3::ZERO,
                grounded: true,
            },
        );
    };
    for _ in 0..TICK_HZ * 3 {
        stand(&mut sim, 14.0);
        sim.step();
    }
    assert!(
        sim.enemies().iter().all(|e| e.3.target.is_none()),
        "the muggers leave a passer-by alone"
    );
    // Stepping in starts the fight.
    for _ in 0..TICK_HZ {
        stand(&mut sim, 5.5);
        sim.step();
    }
    assert!(sim.enemies().iter().any(|e| e.3.target == Some(hero)));
    // Beaten (a cheat): the victim walks off and is gone a while later.
    for (id, _, _, mut f) in sim.enemies() {
        f.health = 0.0;
        f.status = Status::Down;
        sim.set_fighter(id, f);
    }
    // Over as the last one drops: thanks and karma at once, not after the
    // police drones have taken them away.
    let mut thanked = Vec::new();
    for _ in 0..TICK_HZ / 2 {
        if sim.incidents.open.iter().all(|i| i.id != inc.id) {
            break;
        }
        sim.step();
        thanked.extend(
            sim.fx()
                .iter()
                .filter(|e| e.kind == hw_net::FxKind::Thanked)
                .copied(),
        );
    }
    assert!(
        sim.incidents.open.iter().all(|i| i.id != inc.id),
        "the call is still open half a second after the last crook dropped"
    );
    // The one they saved thanks the hero standing by, standing still a
    // moment, before walking off.
    sim.step();
    thanked.extend(
        sim.fx()
            .iter()
            .filter(|e| e.kind == hw_net::FxKind::Thanked)
            .copied(),
    );
    assert!(
        thanked.iter().any(|e| e.to == hero && e.from == v.id),
        "no thanks for the hero"
    );
    run(&mut sim, incidents::THANK_SECONDS - 0.5, &mut news);
    let still = victim(&mut sim).expect("still there");
    assert!(
        DVec3::from_array(still.pos).distance(at) < 0.5,
        "left without a word"
    );
    run(&mut sim, 4.5, &mut news);
    assert!(!mugging_alarm(&sim), "it's over");
    let leaving = victim(&mut sim).expect("still walking off");
    assert!(
        DVec3::from_array(leaving.pos).distance(at) > 3.0,
        "walking off"
    );
    run(&mut sim, incidents::LEAVE_SECONDS + 1.0, &mut news);
    assert!(victim(&mut sim).is_none());
}

#[test]
#[ignore = "daily (gameplay): scripts/check.sh --daily, and CI's first run of the day"]
fn a_building_brought_down_traps_people_in_its_rubble() {
    use hw_sim::incidents::IncidentKind;
    let town = GeneratedTown::generate(Seed(3), 20_000.0);
    let mut sim = Sim::for_town(Seed(3), &town);
    let at = sim.spawn_point(1);
    sim.spawn_hero(PlayerId(1), at);
    // The building nearest the hero comes down (as a fight would bring it).
    let solids = sim.solids();
    let b = solids
        .buildings_near(glam::DVec2::new(at.x, at.z), 80.0)
        .into_iter()
        .find(|&i| solids.building(i).is_some())
        .expect("a building near");
    sim.incidents.collapsed(b);
    let mut news = Vec::new();
    run(&mut sim, 1.5, &mut news);
    let inc = sim
        .incidents
        .open
        .iter()
        .find(|i| i.kind == IncidentKind::Collapse)
        .expect("a rescue in the rubble")
        .clone();
    assert_eq!(inc.left, 3);
    assert!(inc.medic.is_some(), "no ambulance");
    assert!(news
        .iter()
        .any(|n| n.0 == inc.id && n.1 == IncidentKind::Collapse.code()));
    let (plan, _) = solids.building(b).unwrap();
    let s = &plan.site;
    let front = s.origin + s.along * s.size.x * 0.5;
    assert!(glam::DVec2::new(inc.at.x, inc.at.z).distance(front) < 5.0);
    // The same pile does not start a second one.
    sim.incidents.collapsed(b);
    run(&mut sim, 1.5, &mut news);
    let n = sim
        .incidents
        .open
        .iter()
        .filter(|i| i.kind == IncidentKind::Collapse)
        .count();
    assert_eq!(n, 1);
}

#[test]
#[ignore = "daily (gameplay): scripts/check.sh --daily, and CI's first run of the day"]
fn the_debug_menu_starts_any_incident_at_once() {
    use hw_sim::incidents::IncidentKind;
    let town = GeneratedTown::generate(Seed(3), 20_000.0);
    let mut sim = Sim::for_town(Seed(3), &town);
    sim.spawn_hero(PlayerId(1), sim.spawn_point(1));
    // Long before the first would come, and beyond how many may be open.
    for kind in [
        IncidentKind::Mugging,
        IncidentKind::Fire,
        IncidentKind::Rampage,
        IncidentKind::Colossus,
    ] {
        let before = sim.incidents.open.len();
        sim.incidents.forced = Some(kind);
        let mut news = Vec::new();
        run(&mut sim, 1.1, &mut news);
        assert_eq!(
            sim.incidents.open.len(),
            before + 1,
            "{kind:?} did not start"
        );
        assert_eq!(sim.incidents.open.last().unwrap().kind, kind);
    }
}

#[test]
#[ignore = "daily (gameplay): scripts/check.sh --daily, and CI's first run of the day"]
fn the_freeze_ray_douses_a_fire() {
    use hw_net::{InputState, PowerId};
    use hw_sim::incidents::IncidentKind;
    let town = GeneratedTown::generate(Seed(3), 20_000.0);
    let mut sim = Sim::for_town(Seed(3), &town);
    let me = PlayerId(1);
    let sheet = hw_sim::balance::hero_sheet(10, &[PowerId(16)]);
    let hero = sim.spawn_hero_with(me, sim.spawn_point(1), sheet);
    sim.incidents.next_kind = Some(IncidentKind::Fire);
    let mut news = Vec::new();
    run(&mut sim, incidents::FIRST_SECONDS + 2.0, &mut news);
    let inc = sim.incidents.open[0].clone();
    assert_eq!((inc.kind, inc.left), (IncidentKind::Fire, 3));
    // In the street in front, facing the burning front.
    let f = DVec3::new(inc.facing.x, 0.0, inc.facing.y).normalize_or(DVec3::X);
    // (On the ground there: the street may climb a hill. And with
    // nothing between the hero and the burning front: this side of a
    // front garden's hedge, not behind it.)
    let solids = sim.solids();
    let front = inc.at - f * 3.0 + DVec3::Y * 2.0;
    let stand = [10.0, 6.0, 3.0, 0.0]
        .into_iter()
        .map(|d| {
            let p = inc.at + f * d;
            DVec3::new(p.x, solids.ground_at(glam::DVec2::new(p.x, p.z)), p.z)
        })
        .find(|p| {
            // (The cone leaves at chest height: a hedge stops it.)
            [0.9, 1.1, 1.3].into_iter().all(|up| {
                let from = *p + DVec3::Y * up;
                let (dir, len) = ((front - from).normalize(), from.distance(front));
                (1..((len - 1.0) / 0.5) as usize)
                    .all(|k| !solids.solid_at(from + dir * (k as f64 * 0.5)))
            })
        })
        .expect("somewhere in front of the fire");
    let place = |sim: &mut Sim| {
        sim.set_body(
            hero,
            Body {
                pos: stand + DVec3::Y * 0.1,
                vel: DVec3::ZERO,
                grounded: true,
            },
        );
    };
    place(&mut sim);
    let aim_at = |p: DVec3| {
        (p - (stand + DVec3::Y * 1.3))
            .normalize()
            .as_vec3()
            .to_array()
    };
    // A freeze cone at the front puts the fire out (the news says so).
    sim.set_input(
        me,
        InputState {
            power: PowerId(16).0,
            aim: aim_at(front),
            ..Default::default()
        },
    );
    run(&mut sim, 0.5, &mut news);
    assert!(sim.incidents.open[0].doused, "not doused");
    assert!(news
        .iter()
        .any(|n| n.0 == inc.id && n.3 == incidents::DOUSED));
}

/// A robbery near the hero, won at once (a cheat), after the hero broke
/// buildings worth `wreck` blows; was there a careful-hero bonus?
fn careful_win(wreck: usize) -> bool {
    use hw_net::FxKind;
    let town = GeneratedTown::generate(Seed(3), 20_000.0);
    let mut sim = Sim::for_town(Seed(3), &town);
    let me = PlayerId(1);
    let hero = sim.spawn_hero(me, sim.spawn_point(1));
    sim.incidents.next_kind = Some(incidents::IncidentKind::Robbery);
    let mut news = Vec::new();
    run(&mut sim, incidents::FIRST_SECONDS + 2.0, &mut news);
    let inc = sim.incidents.open[0].clone();
    sim.set_body(
        hero,
        Body {
            pos: inc.at + DVec3::new(0.0, 1.0, 20.0),
            vel: DVec3::ZERO,
            grounded: false,
        },
    );
    sim.step();
    // Smashing up the buildings round the fight, until the town counts
    // it (a gang's own hideout costs nothing).
    let mut broken = 0;
    'search: for r in 1..=12 {
        for k in 0..24 {
            let billed = sim.damage.collateral.get(&me).copied().unwrap_or(0.0);
            if broken >= wreck && (wreck == 0 || billed > incidents::CAREFUL_COST) {
                break 'search;
            }
            let a = k as f64 * std::f64::consts::TAU / 24.0;
            let d = r as f64 * 3.0;
            let at = inc.at + DVec3::new(a.cos() * d, 2.0, a.sin() * d);
            broken += sim.hit_buildings(at, 3.0, 50_000.0, Some(me)).broken;
        }
    }
    assert!(broken >= wreck, "found only {broken} to break");
    for (id, _, at, mut f) in sim.enemies() {
        if at.distance(inc.at) < 30.0 {
            f.health = 0.0;
            f.status = Status::Down;
            f.until = sim.tick;
            sim.set_fighter(id, f);
        }
    }
    let mut careful = false;
    for _ in 0..15 * TICK_HZ as u64 {
        sim.step();
        careful |= sim
            .fx()
            .iter()
            .any(|e| e.kind == FxKind::Careful && e.to == hero && e.amount > 0);
    }
    news.extend(news_of(&mut sim));
    assert!(news.iter().any(|n| n.0 == inc.id && n.3 == 1), "won");
    careful
}

#[test]
#[ignore = "daily (gameplay): scripts/check.sh --daily, and CI's first run of the day"]
fn a_fight_won_without_wrecking_the_street_earns_a_bonus() {
    assert!(careful_win(0), "careful: a bonus");
    assert!(!careful_win(4), "a wrecked street: none");
}

#[test]
#[ignore = "daily (gameplay): scripts/check.sh --daily, and CI's first run of the day"]
fn holding_the_help_key_shows_how_far_along_it_is() {
    use hw_net::InputState;
    use hw_sim::incidents::IncidentKind;
    let town = GeneratedTown::generate(Seed(3), 20_000.0);
    let mut sim = Sim::for_town(Seed(3), &town);
    let me = PlayerId(1);
    let hero = sim.spawn_hero(me, sim.spawn_point(1));
    sim.incidents.next_kind = Some(IncidentKind::CarCrash);
    let mut news = Vec::new();
    run(&mut sim, incidents::FIRST_SECONDS + 2.0, &mut news);
    let inc = sim.incidents.open[0].clone();
    let next = *inc.victims().last().unwrap();
    sim.set_body(
        hero,
        Body {
            pos: next + DVec3::new(0.0, 0.2, 0.0) + (inc.at - next) * 0.3,
            vel: DVec3::ZERO,
            grounded: true,
        },
    );
    // The bar as the radio hears it, step by step.
    let held = |sim: &mut Sim| -> Vec<u8> {
        sim.take_news()
            .into_iter()
            .filter_map(|m| match m {
                ToClient::Incident { id, held, .. } if id == inc.id => Some(held),
                _ => None,
            })
            .collect()
    };
    sim.set_input(
        me,
        InputState {
            revive: true,
            ..Default::default()
        },
    );
    let mut heard = Vec::new();
    let half = IncidentKind::CarCrash.rescue_seconds() * 0.5;
    for _ in 0..(half * TICK_HZ as f64) as u64 {
        sim.step();
        heard.extend(held(&mut sim));
    }
    // It fills a sixteenth at a time, about half way by now.
    assert!(heard.windows(2).all(|w| w[1] == w[0] + 1), "{heard:?}");
    let last = *heard.last().expect("no word of the bar");
    assert!((7..=9).contains(&last), "half way shows {last}/16");
    assert_eq!(sim.incidents.open[0].left, inc.left, "out too soon");
    // Let go: it drains back to empty.
    sim.set_input(me, InputState::default());
    let mut after = Vec::new();
    for _ in 0..(half * 1.5 * TICK_HZ as f64) as u64 {
        sim.step();
        after.extend(held(&mut sim));
    }
    assert_eq!(after.last(), Some(&0), "{after:?}");
}

/// A call never marks an empty street: a fight whose villains are all gone
/// (none left, or all far off and not coming back) ends as "they got away",
/// and the radio hears it.
#[test]
#[ignore = "daily (gameplay): scripts/check.sh --daily, and CI's first run of the day"]
fn a_call_ends_when_its_villains_are_gone() {
    use hw_sim::combat::{Enemy, Fights};
    use hw_sim::Motion;
    let town = GeneratedTown::generate(Seed(3), 20_000.0);
    let mut sim = Sim::for_town(Seed(3), &town);
    sim.spawn_hero(PlayerId(1), sim.spawn_point(1));
    sim.incidents.next_kind = Some(incidents::IncidentKind::Robbery);
    let mut news = Vec::new();
    run(&mut sim, incidents::FIRST_SECONDS + 2.0, &mut news);
    let inc = sim.incidents.open[0].clone();
    let spot = inc.spot.expect("a fight");
    // While it is open its robbers stand at it.
    for _ in 0..10 {
        run(&mut sim, 1.0, &mut news);
        let near = sim
            .world
            .query::<(&Enemy, &Motion)>()
            .iter(&sim.world)
            .filter(|(e, m)| e.spot == spot && m.0.pos.distance(inc.at) < 10.0)
            .count();
        assert!(near > 0, "an open call with nobody at it");
    }

    // Held far off (say, stuck behind something): they got away.
    let far = inc.at + DVec3::new(0.0, 0.0, incidents::STRAY_REACH + 60.0);
    let hold = |sim: &mut Sim| {
        let mut q = sim.world.query::<(&Enemy, &mut Motion)>();
        for (e, mut m) in q.iter_mut(&mut sim.world) {
            if e.spot == spot {
                m.0.pos = far;
            }
        }
    };
    let mut gone_at = None;
    for s in 0..(incidents::STRAY_SECONDS as u32 + 3) {
        hold(&mut sim);
        run(&mut sim, 1.0, &mut news);
        if !sim.incidents.open.iter().any(|i| i.id == inc.id) {
            gone_at = Some(s);
            break;
        }
    }
    let s = gone_at.expect("the call stayed open with its robbers far away");
    assert!(
        s as f64 >= incidents::STRAY_SECONDS - 1.0,
        "ended too soon: {s} s"
    );
    assert!(
        news.iter().any(|n| n.0 == inc.id && n.3 == 2),
        "not on the radio"
    );
    let left = sim
        .world
        .query::<&Enemy>()
        .iter(&sim.world)
        .filter(|e| e.spot == spot)
        .count();
    assert_eq!(left, 0, "they went home");

    // None left at all (whatever took them): the call ends at once.
    sim.incidents.next_kind = Some(incidents::IncidentKind::Robbery);
    sim.incidents.forced = Some(incidents::IncidentKind::Robbery);
    run(&mut sim, 2.0, &mut news);
    let inc = sim
        .incidents
        .open
        .iter()
        .find(|i| i.kind == incidents::IncidentKind::Robbery)
        .cloned()
        .expect("another robbery");
    let spot = inc.spot.unwrap();
    let crooks: Vec<_> = sim
        .world
        .query::<(bevy_ecs::entity::Entity, &Enemy)>()
        .iter(&sim.world)
        .filter(|(_, e)| e.spot == spot)
        .map(|(e, _)| e)
        .collect();
    assert!(!crooks.is_empty());
    for e in crooks {
        sim.world.despawn(e);
    }
    assert!(sim.world.resource::<Fights>().spots[spot].members > 0);
    run(&mut sim, 1.5, &mut news);
    assert!(
        !sim.incidents.open.iter().any(|i| i.id == inc.id),
        "a call with no robbers left stayed open"
    );
    assert!(news.iter().any(|n| n.0 == inc.id && n.3 == 2));
    assert_eq!(sim.world.resource::<Fights>().spots[spot].members, 0);
}

#[test]
#[ignore = "daily (gameplay): scripts/check.sh --daily, and CI's first run of the day"]
fn a_car_crash_traps_one_person_and_holds_up_the_traffic() {
    use hw_sim::incidents::IncidentKind;
    let town = GeneratedTown::generate(Seed(3), 20_000.0);
    let mut sim = Sim::for_town(Seed(3), &town);
    sim.spawn_hero(PlayerId(1), sim.spawn_point(1));
    sim.incidents.next_kind = Some(IncidentKind::CarCrash);
    let mut news = Vec::new();
    run(&mut sim, incidents::FIRST_SECONDS + 2.0, &mut news);
    let inc = sim.incidents.open[0].clone();
    assert_eq!(inc.kind, IncidentKind::CarCrash);
    // One: the hero can carry only one out.
    assert_eq!((inc.left, inc.victims().len()), (1, 1));
    // The wrecks block the street: cars stop short of them while it lasts.
    let at = glam::DVec2::new(inc.at.x, inc.at.z);
    assert!(
        sim.alarms
            .car_stops()
            .iter()
            .any(|(c, r)| c.distance(at) < 0.5 && *r > 6.0),
        "no car stop at the crash"
    );
}

/// Crooks stand on open ground in front of the place they hit, in sight of
/// it: never inside a house, a wall or a closed door, where they could not
/// get out and no hero could reach them.
#[test]
fn crooks_never_start_inside_a_house() {
    use hw_sim::combat::{room_to_stand, Enemy, Fighter};
    use hw_sim::Motion;
    let town = GeneratedTown::generate(Seed(1), 20_000.0);
    let mut sim = Sim::for_town(Seed(1), &town);
    let hero = sim.spawn_hero(PlayerId(1), sim.spawn_point(1));
    let solids = town.obstacles.clone();
    let mut news = Vec::new();
    run(&mut sim, 1.0, &mut news);
    let mut seen = std::collections::BTreeSet::new();
    let mut crooks = 0;
    for round in 0..40 {
        // Each time from somewhere else, so the places vary.
        let a = round as f64 * 2.4;
        let from = sim.spawn_point(1) + DVec3::new(a.cos(), 0.0, a.sin()) * (round as f64 * 9.0);
        sim.set_body(
            hero,
            Body {
                pos: DVec3::new(
                    from.x,
                    solids.ground_at(glam::DVec2::new(from.x, from.z)) + 0.1,
                    from.z,
                ),
                vel: DVec3::ZERO,
                grounded: false,
            },
        );
        sim.incidents.forced = Some(if round % 2 == 0 {
            incidents::IncidentKind::Robbery
        } else {
            incidents::IncidentKind::Mugging
        });
        run(&mut sim, 1.0, &mut news);
        let open: Vec<_> = sim
            .incidents
            .open
            .iter()
            .filter(|i| i.spot.is_some() && seen.insert(i.id))
            .cloned()
            .collect();
        for inc in &open {
            let spot = inc.spot.unwrap();
            let at = glam::DVec2::new(inc.at.x, inc.at.z);
            assert!(
                room_to_stand(&solids, at, inc.at.y),
                "{:?} {} marked inside something at {at:?}",
                inc.kind,
                inc.id
            );
            let mut q = sim.world.query::<(&Enemy, &Motion, &Fighter)>();
            for (e, m, _) in q.iter(&sim.world).filter(|(e, _, _)| e.spot == spot) {
                // Where it was put (it may have taken a step since).
                let p = e.home;
                assert!(m.0.pos.distance(p) < 3.0, "{:?} wandered off", e.kind);
                crooks += 1;
                assert!(
                    room_to_stand(&solids, glam::DVec2::new(p.x, p.z), p.y),
                    "{:?} {} has a {:?} inside something at {p:?}",
                    inc.kind,
                    inc.id,
                    e.kind
                );
                assert!(p.distance(inc.at) < 15.0, "{:?} far from its call", e.kind);
            }
        }
        // Clear them away for the next (the call ends with them gone).
        let gone: Vec<_> = sim
            .world
            .query::<(bevy_ecs::entity::Entity, &Enemy)>()
            .iter(&sim.world)
            .filter(|(_, e)| open.iter().any(|i| i.spot == Some(e.spot)))
            .map(|(x, _)| x)
            .collect();
        for x in gone {
            sim.world.despawn(x);
        }
        run(&mut sim, 1.5, &mut news);
    }
    assert!(seen.len() >= 20, "only {} fights started", seen.len());
    assert!(crooks >= 60, "only {crooks} crooks looked at");
}

#[test]
#[ignore = "daily (gameplay): scripts/check.sh --daily, and CI's first run of the day"]
fn unanswered_robbers_make_off_with_the_loot_and_a_hero_can_catch_them() {
    use hw_sim::combat::Enemy;
    use hw_sim::Motion;
    let town = GeneratedTown::generate(Seed(3), 20_000.0);
    let mut sim = Sim::for_town(Seed(3), &town);
    let hero = sim.spawn_hero(PlayerId(1), sim.spawn_point(1));
    let mut news = Vec::new();
    let start = |sim: &mut Sim, news: &mut Vec<_>| {
        sim.incidents.forced = Some(incidents::IncidentKind::Robbery);
        run(sim, 1.5, news);
        let inc = sim
            .incidents
            .open
            .iter()
            .rfind(|i| i.kind == incidents::IncidentKind::Robbery)
            .cloned()
            .expect("a robbery");
        // Nobody came in time.
        let i = sim
            .incidents
            .open
            .iter()
            .position(|i| i.id == inc.id)
            .unwrap();
        sim.incidents.open[i].expires = sim.tick + 1;
        inc
    };
    let inc = start(&mut sim, &mut news);
    let spot = inc.spot.unwrap();
    run(&mut sim, 1.5, &mut news);
    assert!(
        news.iter()
            .any(|n| n.0 == inc.id && n.3 == incidents::GETTING_AWAY),
        "nobody told they are getting away: {news:?}"
    );
    // Loot in hand, running off.
    let crew: Vec<(DVec3, DVec3, bool)> = sim
        .world
        .query::<(&Enemy, &Motion)>()
        .iter(&sim.world)
        .filter(|(e, _)| e.spot == spot)
        .map(|(e, m)| (m.0.pos, e.home, e.leaving))
        .collect();
    assert!(crew.iter().all(|c| c.2), "not all making off");
    assert!(
        crew.iter().all(|c| c.1.distance(inc.at) > 15.0),
        "not running anywhere: {crew:?}"
    );
    // Left alone, they get clean away; the call ends unanswered.
    let mut over = false;
    for _ in 0..60 {
        run(&mut sim, 1.0, &mut news);
        if !sim.incidents.open.iter().any(|i| i.id == inc.id) {
            over = true;
            break;
        }
    }
    assert!(over, "still getting away after a minute");
    assert!(news.iter().any(|n| n.0 == inc.id && n.3 == 2));
    assert_eq!(
        sim.world
            .query::<&Enemy>()
            .iter(&sim.world)
            .filter(|e| e.spot == spot)
            .count(),
        0
    );

    // The next lot: a hero runs after them and catches up. It is a fight
    // again, and beating them wins it.
    let inc = start(&mut sim, &mut news);
    let spot = inc.spot.unwrap();
    run(&mut sim, 4.0, &mut news);
    let runner = sim
        .world
        .query::<(&Enemy, &Motion)>()
        .iter(&sim.world)
        .find(|(e, _)| e.spot == spot)
        .map(|(_, m)| m.0.pos)
        .expect("a robber");
    sim.set_body(
        hero,
        Body {
            pos: runner + DVec3::new(6.0, 0.5, 0.0),
            vel: DVec3::ZERO,
            grounded: false,
        },
    );
    run(&mut sim, 1.5, &mut news);
    let now = sim
        .incidents
        .open
        .iter()
        .find(|i| i.id == inc.id)
        .expect("still on");
    assert!(now.caught && now.fleeing.is_none(), "not caught up");
    for (id, _, at, mut f) in sim.enemies() {
        if at.distance(runner) < 40.0 {
            f.health = 0.0;
            f.status = Status::Down;
            f.until = sim.tick;
            sim.set_fighter(id, f);
        }
    }
    run(&mut sim, 15.0, &mut news);
    assert!(
        news.iter().any(|n| n.0 == inc.id && n.3 == 1),
        "catching them did not win it: {news:?}"
    );
}

#[test]
#[ignore = "daily (gameplay): scripts/check.sh --daily, and CI's first run of the day"]
fn a_rampage_nobody_stops_smashes_up_the_street() {
    let town = GeneratedTown::generate(Seed(3), 20_000.0);
    let mut sim = Sim::for_town(Seed(3), &town);
    sim.spawn_hero(PlayerId(1), sim.spawn_point(1));
    let mut news = Vec::new();
    sim.incidents.forced = Some(incidents::IncidentKind::Rampage);
    run(&mut sim, 1.5, &mut news);
    let mut broke = 0;
    for _ in 0..40 {
        sim.step();
        for m in sim.take_news() {
            if let ToClient::PropsBroken { props, live: true } = m {
                broke += props.len();
            }
        }
        for _ in 1..TICK_HZ {
            sim.step();
            for m in sim.take_news() {
                if let ToClient::PropsBroken { props, live: true } = m {
                    broke += props.len();
                }
            }
        }
    }
    assert!(broke >= 2, "only {broke} props smashed in 40 s");
}
