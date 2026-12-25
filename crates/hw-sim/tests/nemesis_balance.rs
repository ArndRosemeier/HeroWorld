//! How hard the nemesis is: all four meetings, against heroes built as a
//! player has them at that level (all their karma spent on powers they can
//! unlock), alone and with one or two Herobots, played by the balance bot.
//! The bot is a middling player: it never steps out of a storm ring and
//! fights whoever is nearest. Prints the win rates; holds them to the
//! bounds the nemesis was tuned to.

use glam::{DVec2, DVec3};
use hw_core::Seed;
use hw_net::{Faction, PlayerId, ToClient};
use hw_sim::balance::bot_input;
use hw_sim::collision::Obstacles;
use hw_sim::nemesis::{self, event};
use hw_sim::{herobot, progress, Sim, GROUND_Y, TICK_HZ};
use std::sync::Arc;

/// The hero's level at each meeting: the first comes soon after they are
/// a local hero (6), and the feud runs over about a level per meeting.
const LEVELS: [u8; 4] = [6, 7, 8, 9];
/// Builds per gang and meeting (each a different hero file).
const BUILDS: u64 = 10;

#[derive(Clone, Copy, Default)]
struct Tally {
    fights: u32,
    won: u32,
    seconds: f64,
}

/// One meeting: `true` when the nemesis is beaten, and how long it took.
fn meeting(gang: Faction, beaten: u8, build: u64, bots: u8) -> (bool, f64) {
    let mut sim = Sim::with_solids(Seed(100 + build), Arc::new(Obstacles::flat(GROUND_Y)));
    sim.set_spawn((DVec2::ZERO, DVec2::X));
    let karma = progress::karma_for_level(LEVELS[beaten as usize]);
    let me = PlayerId(1);
    let mut team = Vec::new();
    for k in 0..=bots {
        let owner = PlayerId(1 + k as u16);
        // As woken Herobots are: each of an element the team has not yet
        // (so their blows set combos off on each other's).
        let taken = sim.elements();
        let seed = build * 31 + k as u64 * 7 + gang.index() as u64;
        let sheet = herobot::make_sheet_apart(karma, seed, &taken);
        let at = DVec3::new(0.0, GROUND_Y, k as f64 * 3.0);
        let id = sim.spawn_hero_with(owner, at, sheet);
        if k > 0 {
            sim.tag_herobot(owner, k - 1);
        }
        team.push((owner, id));
    }
    sim.step();
    sim.nemesis.hurry = true;
    let tick = sim.tick;
    sim.nemesis.force(&mut sim.world, me, gang, beaten, tick);
    let limit = TICK_HZ as u64 * 480;
    for t in 0..limit {
        for &(owner, id) in &team {
            let input = bot_input(&mut sim, id, t, None);
            sim.set_input(owner, input);
        }
        sim.step();
        for m in sim.take_news() {
            if let ToClient::Nemesis { event: e, .. } = m {
                let seconds = t as f64 / TICK_HZ as f64;
                match e {
                    event::BEATEN | event::LOCKED => return (true, seconds),
                    event::GLOATS | event::GONE => return (false, seconds),
                    _ => {}
                }
            }
        }
    }
    (false, 480.0)
}

/// Win rates per meeting, for a team with `bots` Herobots.
fn rates(bots: u8) -> [Tally; 4] {
    let handles: Vec<_> = nemesis::GANGS
        .into_iter()
        .map(|gang| {
            std::thread::spawn(move || {
                let mut out = [Tally::default(); 4];
                for (beaten, tally) in out.iter_mut().enumerate() {
                    for build in 0..BUILDS {
                        let (won, seconds) = meeting(gang, beaten as u8, build, bots);
                        tally.fights += 1;
                        tally.won += won as u32;
                        tally.seconds += seconds;
                    }
                }
                (gang, out)
            })
        })
        .collect();
    let mut all = [Tally::default(); 4];
    for h in handles {
        let (gang, out) = h.join().expect("a gang's fights");
        let row: Vec<String> = out
            .iter()
            .map(|t| format!("{:>2}/{:<2}", t.won, t.fights))
            .collect();
        println!("  {bots} bots {gang:?}: {}", row.join("  "));
        for (a, t) in all.iter_mut().zip(out) {
            a.fights += t.fights;
            a.won += t.won;
            a.seconds += t.seconds;
        }
    }
    all
}

fn share(t: Tally) -> f64 {
    t.won as f64 / t.fights as f64
}

#[test]
#[ignore = "on demand (balance): scripts/check.sh --on-demand"]
fn a_hero_alone_can_beat_their_nemesis_and_can_lose() {
    let mut solo = [Tally::default(); 4];
    for bots in 0..=2 {
        let r = rates(bots);
        let row: Vec<String> = r
            .iter()
            .map(|t| {
                format!(
                    "{:>3.0} % ({:>3.0} s)",
                    share(*t) * 100.0,
                    t.seconds / t.fights as f64
                )
            })
            .collect();
        println!("{bots} Herobots: {}", row.join("   "));
        if bots == 0 {
            solo = r;
        }
    }
    for (i, t) in solo.iter().enumerate() {
        let s = share(*t);
        assert!(
            (0.25..=0.95).contains(&s),
            "meeting {i}: a hero alone wins {:.0} % of the time",
            s * 100.0
        );
    }
    let last = share(solo[3]);
    assert!(
        solo[..3].iter().all(|t| share(*t) > last),
        "the last stand is the hardest"
    );
}
