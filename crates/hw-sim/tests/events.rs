//! City events: the alarm goes, the event's sites open as incidents of
//! their own, everyday trouble waits, and how the sites end decides how the
//! event does. Its machines are solid where every machine draws them.

use glam::DVec3;
use hw_core::Seed;
use hw_net::{FxKind, PlayerId, Status, ToClient};
use hw_sim::collision::Body;
use hw_sim::events::{self, EventKind, Phase};
use hw_sim::incidents::IncidentKind;
use hw_sim::{GeneratedTown, Sim, TICK_HZ};

/// The events' news as (kind, phase, won, lost).
type News = Vec<(u8, u8, u8, u8)>;

/// Runs `seconds`, gathering the events' news; a hero thanked by the town
/// is noted as a line of kind 255.
fn run(sim: &mut Sim, seconds: f64, news: &mut News) {
    for _ in 0..(seconds * TICK_HZ as f64) as u64 {
        sim.step();
        if sim
            .fx()
            .iter()
            .any(|e| e.kind == FxKind::CitySaved && e.amount > 0)
        {
            news.push((255, 0, 0, 0));
        }
        for m in sim.take_news() {
            if let ToClient::CityEvent {
                kind,
                phase,
                won,
                lost,
                ..
            } = m
            {
                news.push((kind, phase, won, lost));
            }
        }
    }
}

fn stand(sim: &mut Sim, hero: hw_core::NetId, at: DVec3) {
    sim.set_body(
        hero,
        Body {
            pos: at + DVec3::Y * 0.2,
            vel: DVec3::ZERO,
            grounded: true,
        },
    );
}

fn start(kind: EventKind) -> (Sim, hw_core::NetId, News) {
    let town = GeneratedTown::generate(Seed(3), 20_000.0);
    let mut sim = Sim::for_town(Seed(3), &town);
    let hero = sim.spawn_hero(PlayerId(1), sim.spawn_point(1));
    // No everyday trouble in the way.
    sim.incidents.first_after = 1e9;
    sim.events.forced = Some(kind);
    let mut news = Vec::new();
    run(&mut sim, 1.5, &mut news);
    (sim, hero, news)
}

/// Beats every villain within 60 m of each open site, the hero beside it.
fn win_sites(sim: &mut Sim, hero: hw_core::NetId, news: &mut News) {
    for _ in 0..8 {
        let Some(inc) = sim.incidents.open.first().cloned() else {
            return;
        };
        stand(sim, hero, inc.at + DVec3::new(0.0, 0.0, 14.0));
        sim.step();
        // Wide: the walking tank's weak points ride it, and a sentry
        // goes after whoever it saw.
        let reach = 60.0;
        for (id, _, at, mut f) in sim.enemies() {
            if at.distance(inc.at) < reach {
                f.health = 0.0;
                f.status = Status::Down;
                f.until = sim.tick;
                sim.set_fighter(id, f);
            }
        }
        run(sim, 3.0, news);
    }
}

fn an_event_won(kind: EventKind, site_kinds: &[IncidentKind]) {
    let (mut sim, hero, mut news) = start(kind);
    let me = PlayerId(1);
    let ev = sim.events.current.clone().expect("the event began");
    assert_eq!((ev.kind, ev.phase), (kind, Phase::Alarm));
    assert_eq!(news, vec![(kind.code(), 0, 0, 0)], "the alarm's news");
    assert!(
        sim.incidents.open.is_empty(),
        "sites before the alarm ended"
    );
    // The alarm over, its sites are open, and nothing else starts.
    run(&mut sim, events::ALARM_SECONDS + 1.0, &mut news);
    let ev = sim.events.current.clone().expect("the event is on");
    assert_eq!(ev.phase, Phase::Underway);
    assert!(ev.total >= 2, "{} sites", ev.total);
    assert!(sim.incidents.paused);
    let mut kinds: Vec<IncidentKind> = sim.incidents.open.iter().map(|i| i.kind).collect();
    kinds.dedup();
    assert_eq!(sim.incidents.open.len(), ev.total as usize);
    assert!(sim.incidents.open.iter().all(|i| i.event == Some(ev.id)));
    for k in site_kinds {
        assert!(kinds.contains(k), "no {k:?} among {kinds:?}");
    }
    let karma = sim.sheet(me).unwrap().karma;
    win_sites(&mut sim, hero, &mut news);
    run(&mut sim, 2.0, &mut news);
    assert!(
        news.contains(&(kind.code(), Phase::Won.code(), ev.total, 0)),
        "not won: {news:?}"
    );
    assert!(sim.sheet(me).unwrap().karma > karma, "no karma for it");
    assert!(
        news.iter().any(|n| n.0 == 255),
        "the town did not say thanks"
    );
    news.retain(|n| n.0 != 255);
    // Its machine leaves, and everyday trouble may start again.
    run(&mut sim, events::LEAVE_SECONDS + 1.5, &mut news);
    assert!(sim.events.current.is_none());
    assert!(!sim.incidents.paused);
    let last = news.last().unwrap().1;
    if kind == EventKind::Breach {
        // The stopped borer's wreck stays in the street while a hero is
        // near, solid, and is cleared away once nobody is.
        assert_eq!(last, Phase::Aftermath.code());
        let town = sim.incidents.town().cloned().unwrap();
        let mid = events::borer_axis(ev.at, ev.facing, 1.0, events::BORER_HULL * 0.6);
        let near = [ev.at];
        assert!(
            !sim.events.solids_near(&town, &near, sim.tick).is_empty(),
            "the wreck is not solid"
        );
        stand(&mut sim, hero, mid + DVec3::Y * 6.0);
        run(&mut sim, 3.0, &mut news);
        let p = sim.position(hero).unwrap();
        assert!(
            p.y > mid.y + 0.5,
            "the hero fell through the borer: {p} vs {mid}"
        );
        stand(
            &mut sim,
            hero,
            ev.at + DVec3::X * (events::REMAINS_REACH + 80.0),
        );
        run(&mut sim, events::REMAINS_LEAST + 2.0, &mut news);
        assert!(sim.events.remains.is_empty(), "the wreck is still there");
    }
    assert_eq!(news.last().unwrap().1, Phase::Over.code());
}

#[test]
#[ignore = "daily (gameplay): scripts/check.sh --daily, and CI's first run of the day"]
fn a_mothership_brings_saucer_raids_and_leaves_when_they_are_beaten() {
    an_event_won(EventKind::Invasion, &[IncidentKind::SaucerRaid]);
}

#[test]
#[ignore = "daily (gameplay): scripts/check.sh --daily, and CI's first run of the day"]
fn a_pirate_fleet_raids_several_shops_at_once() {
    an_event_won(EventKind::SkyRaid, &[IncidentKind::PirateRaid]);
}

#[test]
#[ignore = "daily (gameplay): scripts/check.sh --daily, and CI's first run of the day"]
fn the_colossus_marches_with_an_escort() {
    an_event_won(
        EventKind::March,
        &[IncidentKind::Colossus, IncidentKind::Breakout],
    );
}

#[test]
#[ignore = "daily (gameplay): scripts/check.sh --daily, and CI's first run of the day"]
fn the_borer_breaks_through_with_its_crew_and_drives_mole_folk_up() {
    an_event_won(
        EventKind::Breach,
        &[IncidentKind::Breakout, IncidentKind::Surfacing],
    );
}

#[test]
#[ignore = "daily (gameplay): scripts/check.sh --daily, and CI's first run of the day"]
fn raiders_fly_in_during_the_alarm_and_end_where_their_raids_hang() {
    for (kind, site) in [
        (EventKind::SkyRaid, IncidentKind::PirateRaid),
        (EventKind::Invasion, IncidentKind::SaucerRaid),
    ] {
        let (mut sim, _, mut news) = start(kind);
        let town = sim.incidents.town().cloned().unwrap();
        let ev = sim.events.current.clone().unwrap();
        assert!(ev.craft.len() >= 2, "{kind:?}: no craft on their way");
        for c in &ev.craft {
            // Far off (or out of sight) when the siren starts, nearer all
            // the time, and at its place when the alarm ends.
            let far = c.arriving(events::ALARM_SECONDS);
            let mid = c.arriving(3.0).unwrap();
            assert!(far.is_none_or(|p| p.distance(c.at) > 100.0), "{far:?}");
            assert!(mid.distance(c.at) > 1.0 && mid.y > c.at.y);
            assert!(c.arriving(0.0).unwrap().distance(c.at) < 1e-6);
        }
        run(&mut sim, events::ALARM_SECONDS + 1.0, &mut news);
        // Each raid's craft hangs where one flew in to.
        let raids: Vec<DVec3> = sim
            .incidents
            .open
            .iter()
            .filter(|i| i.kind == site)
            .map(|i| i.at)
            .collect();
        assert_eq!(raids.len(), ev.craft.len());
        for at in raids {
            let hang = if site == IncidentKind::PirateRaid {
                hw_sim::roosts::raid_mooring(&town, at).0
            } else {
                hw_sim::roosts::saucer_hover(&town, at)
            };
            assert!(
                ev.craft.iter().any(|c| c.at.distance(hang) < 0.01),
                "{kind:?}: no craft flew in to {hang}"
            );
        }
    }
}

#[test]
#[ignore = "daily (gameplay): scripts/check.sh --daily, and CI's first run of the day"]
fn the_borer_comes_up_clear_of_every_house() {
    let (sim, _, _) = start(EventKind::Breach);
    let ev = sim.events.current.clone().unwrap();
    let solids = sim.world.resource::<hw_sim::Solids>().0.clone();
    // Before it is out (nothing of its own is solid yet): along its whole
    // hull, and a hull's width to either side, no wall stands.
    let side = DVec3::new(ev.facing.y, 0.0, -ev.facing.x);
    let mut s = 0.0;
    while s <= events::BORER_LEN {
        let on = events::borer_axis(ev.at, ev.facing, 1.0, s);
        for off in [-1.0, 0.0, 1.0] {
            let p = on + side * (off * (events::BORER_R + 1.0));
            if p.y > ev.at.y + 0.5 {
                assert!(!solids.solid_at(p), "the borer's hull meets a wall at {p}");
            }
        }
        s += 0.75;
    }
}

#[test]
#[ignore = "daily (gameplay): scripts/check.sh --daily, and CI's first run of the day"]
fn the_mothership_is_solid_and_an_event_nobody_answers_is_lost() {
    let (mut sim, hero, mut news) = start(EventKind::Invasion);
    sim.events.site_wait = 20.0;
    let town = sim.incidents.town().cloned().unwrap();
    let ev = sim.events.current.clone().unwrap();
    run(&mut sim, events::ALARM_SECONDS + 1.0, &mut news);
    // It hangs high over the roofs; a hero dropped onto it stands on it.
    let hover = events::mothership_hover(&town, ev.at);
    assert!(hover.y - ev.at.y >= 95.0);
    stand(&mut sim, hero, hover + DVec3::new(6.0, 14.0, 0.0));
    run(&mut sim, 4.0, &mut news);
    let p = sim.position(hero).unwrap();
    assert!(
        p.y > hover.y,
        "the hero fell through the mothership: {p} vs {hover}"
    );
    // Far off, nobody answers: the raiders make off, and it is lost.
    stand(&mut sim, hero, ev.at + DVec3::X * 380.0);
    // (A site waits a while longer for a hero it saw coming nearer.)
    for _ in 0..42 {
        run(&mut sim, 10.0, &mut news);
        if news.iter().any(|n| n.1 == Phase::Lost.code()) {
            break;
        }
    }
    assert!(
        news.iter()
            .any(|n| n.1 == Phase::Lost.code() && n.2 == 0 && n.3 >= 2),
        "not lost: {news:?}"
    );
    assert!(!news.iter().any(|n| n.1 == Phase::Won.code()));
    run(&mut sim, events::LEAVE_SECONDS + 2.0, &mut news);
    assert_eq!(news.last().unwrap().1, Phase::Over.code());
    assert!(sim.events.current.is_none() && !sim.incidents.paused);
}

#[test]
#[ignore = "daily (gameplay): scripts/check.sh --daily, and CI's first run of the day"]
fn events_wait_for_a_team_that_can_take_them() {
    let town = GeneratedTown::generate(Seed(3), 20_000.0);
    let mut sim = Sim::for_town(Seed(3), &town);
    sim.spawn_hero(PlayerId(1), sim.spawn_point(1));
    sim.incidents.first_after = 1e9;
    sim.events.first_after = 2.0;
    let mut news = Vec::new();
    // A new hero's town has none.
    run(&mut sim, 5.0, &mut news);
    assert!(sim.events.current.is_none() && news.is_empty());
    // A team that has grown gets one, a way off.
    let mut sheet = sim.sheet(PlayerId(1)).unwrap();
    sheet.lifetime = hw_sim::progress::karma_for_level(3);
    sim.set_sheet(PlayerId(1), sheet);
    run(&mut sim, 62.0, &mut news);
    let ev = sim
        .events
        .current
        .clone()
        .expect("an event for a grown team");
    let d = sim.spawn_point(1).distance(ev.at);
    assert!(d > 150.0, "only {d:.0} m away");
}
