//! The nemesis: one villain who takes a famous hero personally.
//!
//! Villains leave an unknown hero be (Arnd, 2026-11-08). A hero whose name
//! is in the papers ([`crate::fame::Fame::Local`] and up) is another matter:
//! the next time they beat one of a gang's people, that one does not forget.
//! From then on the hero has a nemesis, with a name and a costume of their
//! own, who:
//!
//! - **taunts** the hero over the wrist radio between meetings;
//! - **strikes when the hero is busy**: once their patience runs out they
//!   wait for the hero to be in the middle of a street fight, say so over
//!   the radio a few seconds ahead, and come round the corner with a crew of
//!   their old gang (nobody is that busy for a few minutes? Then they come
//!   anyway);
//! - **escapes arrest**: beaten, they are lifted away like anyone else, and
//!   a minute later the Patrol's bulletin says they are out again;
//! - **come back stronger**: tougher each time, with a bigger crew, and with
//!   a trick they did not have before (see [`combat::EnemyKind::Nemesis`]);
//! - make a **last stand** the fourth time. Beaten then, the Sky Patrol
//!   comes for them in person and they are put away for good: a big reward,
//!   and after a while of peace (about a level) someone new takes offence.
//!
//! A hero who goes down to their nemesis is not robbed of anything: the
//! villain gloats, leaves, and comes back sooner.
//!
//! The feud is the hero's own and is kept in their hero file
//! ([`hw_net::Feud`] on the sheet), so it goes with them from world to
//! world. Everything the client needs to draw it comes as
//! [`ToClient::Nemesis`] news; the names and lines are here, so both sides
//! say the same.

use crate::collision::Obstacles;
use crate::combat::{self, EnemyKind, Fighter, Fights, Spot};
use crate::fame::Fame;
use crate::{progress, Hero, Motion, Net, Progress, Solids, GROUND_Y, TICK_HZ};
use bevy_ecs::prelude::*;
use glam::{DVec2, DVec3};
use hw_core::{det, NetId, Seed};
use hw_net::{Faction, Feud, PlayerId, Sheet, Status, ToClient};
use std::collections::BTreeMap;

/// What a [`ToClient::Nemesis`] says happened.
pub mod event {
    /// Someone took offence: their first word over the radio.
    pub const BORN: u8 = 1;
    /// A taunt over the radio, between meetings.
    pub const TAUNT: u8 = 2;
    /// They are about to strike (a few seconds ahead, over the radio).
    pub const COMING: u8 = 3;
    /// They are in the street, with their crew (`id` is theirs).
    pub const HERE: u8 = 4;
    /// As [`HERE`], for the last stand.
    pub const LAST_STAND: u8 = 5;
    /// Half beaten, and angry about it.
    pub const HURT: u8 = 6;
    /// Beaten: the Patrol takes them away. For now.
    pub const BEATEN: u8 = 7;
    /// Out again (the Patrol's bulletin, and their word on it).
    pub const ESCAPED: u8 = 8;
    /// The hero went down: they gloat and leave.
    pub const GLOATS: u8 = 9;
    /// The hero got away from the fight: they call after them and leave.
    pub const GONE: u8 = 10;
    /// Beaten at their last stand: put away for good.
    pub const LOCKED: u8 = 11;
    /// How things stand, for a player who joins (nothing happened).
    pub const STANDS: u8 = 12;
}

/// The gangs a nemesis can come from: those whose people are people (no
/// machines, no invaders) and who read the papers.
pub const GANGS: [Faction; 4] = [
    Faction::Jackets,
    Faction::Syndicate,
    Faction::Lab,
    Faction::SkyPirates,
];

/// A hero this well known can make one.
pub const FAME: Fame = Fame::Local;
/// Beaten this often, the next meeting is their last stand.
pub const LAST: u8 = 3;
/// How much tougher they are for each time beaten (times their health).
pub const TOUGHER: [f32; 4] = [1.0, 1.05, 1.15, 1.6];
/// The crew they bring for each time beaten, alone against one hero (one
/// more for every further hero).
pub const CREW: [u32; 4] = [2, 2, 2, 2];

/// How many come with the nemesis of `gang` at meeting `grudge`, against
/// `heroes` heroes. The syndicate's gunsels shoot from where they stand,
/// so every one of them counts for more than a brawler who has to walk up:
/// one fewer of them.
pub fn crew_for(gang: Faction, grudge: u8, heroes: usize) -> u32 {
    let own = CREW[grudge.min(LAST) as usize];
    let own = if gang == Faction::Syndicate {
        own - 1
    } else {
        own
    };
    own + heroes.saturating_sub(1) as u32
}
/// Karma for beating them, on top of their own, for each time beaten.
pub const BONUS: [f32; 4] = [60.0, 90.0, 120.0, 400.0];

/// Seconds from the deed that made them to their first word.
pub const BORN_DELAY: f64 = 25.0;
/// Seconds of quiet before the first strike, between strikes, after they
/// won, and for a hero who comes into a world with a feud on: (least, most).
pub const FIRST_WAIT: (f64, f64) = (240.0, 420.0);
pub const WAIT: (f64, f64) = (540.0, 900.0);
pub const WON_WAIT: (f64, f64) = (300.0, 480.0);
pub const JOIN_WAIT: (f64, f64) = (150.0, 300.0);
/// Their patience over, they wait this long at most for the hero to be
/// busy (s); busy is this long in a fight (s), and still this fit (a share
/// of health: they want a fight, not a walkover).
pub const LURK_MOST: f64 = 200.0;
pub const BUSY_SECONDS: f64 = 6.0;
pub const BUSY_FIT: f32 = 0.4;
/// A hero counts as in a fight this long after the last blow (s).
const IN_A_FIGHT: f64 = 3.0;
/// Seconds between their word that they are coming and their coming.
pub const WARNING: f64 = 5.0;
/// How far from the hero they come round the corner (m), nearest first
/// choice.
const AMBUSH: [f64; 3] = [34.0, 26.0, 42.0];
/// Beaten, they are out again after this long (s).
pub const ESCAPE: f64 = 55.0;
/// A hero this far from the fight for this long has got away (m, s).
pub const FAR: f64 = 140.0;
pub const FAR_SECONDS: f64 = 12.0;
/// The longest a meeting lasts (s).
pub const FIGHT_MOST: f64 = 360.0;
/// Leaving, they are gone out of sight ([`UNSEEN`] m from every hero), or
/// after this long (s).
const LEAVE_SECONDS: f64 = 30.0;
const UNSEEN: f64 = 50.0;
/// They keep away from Hero Hall (m).
pub const HALL_CLEAR: f64 = 150.0;

/// The names a nemesis from each of [`GANGS`] can have, and whether it is
/// a woman's.
const NAMES: [[(&str, bool); 8]; 4] = [
    // The Chrome Jackets: hot rods, switchblades, hair grease.
    [
        ("Johnny Chrome", false),
        ("The Switchblade", false),
        ("Kid Gasoline", false),
        ("Roxy Redline", true),
        ("Duke Detonator", false),
        ("Miss Misfire", true),
        ("Rex Rivet", false),
        ("Hubcap Hattie", true),
    ],
    // The Velvet Syndicate: silk gloves and bad manners.
    [
        ("Madame Midnight", true),
        ("The Velvet Glove", false),
        ("Mister Marble", false),
        ("Countess Cobra", true),
        ("Silk Sinclair", false),
        ("The Gentleman Ghoul", false),
        ("Lady Larceny", true),
        ("Baron Blackout", false),
    ],
    // The Doctor's lab: science with the safety off.
    [
        ("Professor Peril", false),
        ("Doctor Dynamo", true),
        ("The Human Isotope", false),
        ("Madame Mercury", true),
        ("The Brain Wave", false),
        ("Nurse Nitro", true),
        ("Captain Cathode", false),
        ("The Mad Magnet", false),
    ],
    // The sky pirates: the scourge of the upper air.
    [
        ("Captain Cumulus", false),
        ("Black Zeppelin Bess", true),
        ("Commodore Cutlass", false),
        ("The Sky Shark", false),
        ("Stormalong Sal", true),
        ("Admiral Albatross", false),
        ("Thunderhead Jack", false),
        ("Lady Lightning", true),
    ],
];

/// What they are to the hero, by how often beaten (under their name).
pub const STANDING: [&str; 4] = ["Sworn enemy", "Bitter rival", "Arch-enemy", "Nemesis"];

/// The index of `gang` in [`GANGS`] (the Jackets' for any other).
fn gang_index(gang: u8) -> usize {
    GANGS
        .iter()
        .position(|g| g.index() == gang as usize)
        .unwrap_or(0)
}

/// Which of their gang's names the nemesis `seed` has.
fn name_index(seed: u32) -> usize {
    (Seed(seed as u64).child("name").0 % NAMES[0].len() as u64) as usize
}

/// The name of the nemesis `seed` of `gang`, and whether it is a woman.
pub fn name(seed: u32, gang: u8) -> (&'static str, bool) {
    NAMES[gang_index(gang)][name_index(seed)]
}

/// The looks they wear (rides on the entity: see [`combat::Enemy::look`]):
/// their gang in the top two bits, which of its names in the next three,
/// and one of eight cuts of costume, so the same nemesis looks the same on
/// every machine and whoever draws them knows who they are.
pub fn look(seed: u32, gang: u8) -> u8 {
    let cut = (Seed(seed as u64).child("look").0 & 7) as u8;
    (gang_index(gang) as u8) << 6 | (name_index(seed) as u8) << 3 | cut
}

/// What a look byte says: (the gang, the name, a woman, the cut of the
/// costume, 0-7).
pub fn of_look(look: u8) -> (Faction, &'static str, bool, u8) {
    let gang = (look >> 6) as usize;
    let (name, woman) = NAMES[gang][(look >> 3 & 7) as usize];
    (GANGS[gang], name, woman, look & 7)
}

/// What they say at `event`, `k` picking one of the lines (it wraps).
/// `{hero}` stands for the hero's name and `{name}` for their own.
pub fn line(event: u8, k: u8) -> &'static str {
    let lines: &[&str] = match event {
        event::BORN => &[
            "So YOU are {hero}. The papers love you. I do not. Remember the name: {name}.",
            "You cost me everything today, {hero}. {name} always collects.",
            "Enjoy the applause, {hero}. {name} is in the audience now.",
            "They print your name in the Comet, {hero}. Soon they will print mine beside it: {name}.",
        ],
        event::TAUNT => &[
            "Still signing autographs, {hero}? I am closer than you think.",
            "I watched you today, {hero}. Sloppy. Very sloppy.",
            "Tick, tock, {hero}. Pick a quiet street. Or do not: I will pick one for you.",
            "Do your little fans know how this ends, {hero}?",
            "Sleep well, {hero}. One of us should.",
            "I have a new trick, {hero}. You will be the first to see it.",
        ],
        event::COMING => &[
            "Busy, {hero}? Good. Do not get up.",
            "Look behind you, {hero}.",
            "What a lovely spot for a reunion, {hero}.",
            "Hands full, {hero}? Let me help.",
        ],
        event::HERE => &[
            "{hero}! Remember me?",
            "Surprise, {hero}!",
            "Nobody leaves until I say so!",
            "This time YOU go in the wagon, {hero}!",
        ],
        event::LAST_STAND => &[
            "No more running, {hero}! Tonight ONE of us is finished!",
            "This town is too small for both of us, {hero}!",
        ],
        event::HURT => &[
            "Is that all? I have been practising!",
            "Lucky shot!",
            "You have learnt nothing, {hero}!",
        ],
        event::BEATEN => &[
            "No cell holds {name}...",
            "This is not over, {hero}!",
            "I will be out before the ink dries...",
        ],
        event::ESCAPED => &[
            "Did you miss me, {hero}? The Patrol's locks are a joke.",
            "Out again, {hero}. And I have had time to think about you.",
            "They really should feed their prisoners better, {hero}. I left.",
        ],
        event::GLOATS => &[
            "Ha! Tell the Comet who did this: {name}!",
            "Stay down, {hero}. It suits you.",
            "And THAT is for last time!",
        ],
        event::GONE => &[
            "Running, {hero}? I will tell the papers.",
            "Another day, then, {hero}. I have plenty.",
        ],
        event::LOCKED => &[
            "Impossible... not by YOU...",
            "The Vault? You would not dare!",
        ],
        _ => &[""],
    };
    lines[k as usize % lines.len()]
}

/// Can the hero of `sheet` make a nemesis now? Famous enough, none yet,
/// and (after one was put away) about a level of peace since.
pub fn ready_for_one(sheet: &Sheet) -> bool {
    let f = &sheet.nemesis;
    if f.seed != 0 || Fame::of(sheet) < FAME {
        return false;
    }
    f.locked == 0
        || sheet.lifetime
            >= f.since
                .saturating_add(progress::karma_to_next(progress::level_of(f.since)))
}

/// A new nemesis for a hero, of `gang`, made by a deed at `tick`.
fn born(world_seed: Seed, sheet: &Sheet, gang: Faction, tick: u64) -> Feud {
    let seed = world_seed
        .child("nemesis")
        .child(sheet.lifetime as u64)
        .child(tick)
        .0 as u32;
    Feud {
        // (0 means nobody.)
        seed: seed.max(1),
        gang: gang.index() as u8,
        beaten: 0,
        won: 0,
        ..sheet.nemesis
    }
}

fn ticks(seconds: f64) -> u64 {
    (seconds * TICK_HZ as f64).round() as u64
}

/// Where one hero's feud is.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    /// No nemesis.
    None,
    /// Made: their first word comes at this tick.
    Brewing { word_at: u64 },
    /// Quiet from `from` until `until` (a taunt at half time).
    Quiet {
        from: u64,
        until: u64,
        taunted: bool,
    },
    /// Waiting for the hero to be busy, until this tick at the latest.
    Lurking { until: u64 },
    /// Said they are coming: they come round the corner at `at`.
    Coming {
        strike_at: u64,
        at: DVec3,
        facing: DVec2,
    },
    /// In the street: their spot, their entity.
    Fighting {
        spot: usize,
        id: NetId,
        since: u64,
        far_since: Option<u64>,
        hurt_said: bool,
    },
    /// Walking off (gone at `until` at the latest); quiet again after.
    Leaving {
        spot: usize,
        until: u64,
        wait: (f64, f64),
    },
    /// Beaten and taken away: out again at this tick.
    Arrested { until: u64 },
}

#[derive(Clone, Copy, Debug)]
struct Watch {
    phase: Phase,
    /// The tick the hero's present fight began.
    busy_since: Option<u64>,
}

/// One hero, as a step sees them.
#[derive(Clone, Debug)]
struct Seen {
    owner: PlayerId,
    id: NetId,
    at: DVec3,
    grounded: bool,
    f: Fighter,
    feud: Feud,
    lifetime: u32,
    bot: bool,
}

/// Every hero's feud in a world (see the module's words).
#[derive(Default)]
pub struct Nemeses {
    watches: BTreeMap<PlayerId, Watch>,
    news: Vec<ToClient>,
    /// Spots of meetings that are over, to use again.
    free: Vec<usize>,
    /// Spots whose crew is still about after its meeting.
    used: Vec<usize>,
    /// The Sky Patrol is wanted: (where the villain lies, which way is
    /// clear). The simulation calls it.
    pub police_calls: Vec<(DVec3, DVec2)>,
    /// Tests and screenshots: every wait is a few seconds.
    pub hurry: bool,
}

impl Nemeses {
    /// News for every client since the last call.
    pub fn take_news(&mut self) -> Vec<ToClient> {
        std::mem::take(&mut self.news)
    }

    /// Where a meeting is on (for a player who joins): told again.
    pub fn snapshot(&self, world: &mut World) -> Vec<ToClient> {
        let heroes = seen(world);
        self.watches
            .iter()
            .filter_map(|(owner, w)| {
                let h = heroes.iter().find(|h| h.owner == *owner)?;
                let (id, at) = match w.phase {
                    Phase::Fighting { id, .. } => (id.0, position(world, id).unwrap_or(h.at)),
                    Phase::None | Phase::Brewing { .. } => return None,
                    _ => (0, h.at),
                };
                Some(news(h, event::STANDS, 0, id, at))
            })
            .collect()
    }

    /// Is the nemesis of `owner`'s hero in the street now? Its entity.
    pub fn fighting(&self, owner: PlayerId) -> Option<NetId> {
        match self.watches.get(&owner)?.phase {
            Phase::Fighting { id, .. } => Some(id),
            _ => None,
        }
    }

    /// Why nobody comes for `owner`'s hero just now, in words (tests).
    pub fn why_not(&self, world: &mut World, owner: PlayerId) -> String {
        let heroes = seen(world);
        let Some(h) = heroes.iter().find(|h| h.owner == owner) else {
            return "no such hero".into();
        };
        let solids = world.resource::<Solids>().0.clone();
        let p = DVec2::new(h.at.x, h.at.z);
        let f = world.resource::<Fights>();
        format!(
            "phase {:?}; at {:.0?}, hall at {:.0?}; standing {}, grounded {}, y {:.1} over street {:.1}, inside {}, hall {:?}; a place: {:?}",
            self.watches.get(&owner).map(|w| w.phase),
            h.at,
            f.home,
            h.f.status == Status::Standing,
            h.grounded,
            h.at.y,
            solids.ground_at(p).max(GROUND_Y),
            solids.inside(h.at + DVec3::Y).is_some(),
            f.home.filter(|_| f.home_is_hall).map(|x| x.distance(h.at)),
            ambush_place(&solids, h.at, &[h.at], 0),
        )
    }

    /// Has `owner`'s nemesis said they are coming, or come?
    pub fn striking(&self, owner: PlayerId) -> bool {
        matches!(
            self.watches.get(&owner).map(|w| w.phase),
            Some(Phase::Coming { .. } | Phase::Fighting { .. })
        )
    }

    /// Tests, screenshots and the debug menu: `owner`'s hero has a nemesis
    /// from now (of `gang`, beaten `beaten` times), whatever their fame,
    /// who strikes as soon as they can.
    pub fn force(
        &mut self,
        world: &mut World,
        owner: PlayerId,
        gang: Faction,
        beaten: u8,
        tick: u64,
    ) {
        let world_seed = Seed(world.resource::<Fights>().seed);
        for (h, mut p) in world.query::<(&Hero, &mut Progress)>().iter_mut(world) {
            if h.owner != owner {
                continue;
            }
            if p.sheet.nemesis.seed == 0 {
                p.sheet.nemesis = born(world_seed, &p.sheet, gang, tick);
            }
            p.sheet.nemesis.gang = gang.index() as u8;
            p.sheet.nemesis.beaten = beaten.min(LAST);
            p.changed = true;
        }
        self.watches.insert(
            owner,
            Watch {
                phase: Phase::Lurking { until: tick },
                busy_since: None,
            },
        );
    }

    fn wait(&self, world_seed: Seed, feud: &Feud, range: (f64, f64), tick: u64) -> u64 {
        if self.hurry {
            return ticks(3.0);
        }
        let roll = world_seed
            .child("nemesis wait")
            .child(feud.seed as u64)
            .child(tick)
            .unit();
        ticks(range.0 + (range.1 - range.0) * roll)
    }

    /// One tick: deeds make nemeses, and every feud goes its way.
    pub fn step(&mut self, world: &mut World, tick: u64) {
        let world_seed = Seed(world.resource::<Fights>().seed);
        self.make(world, world_seed, tick);
        // The rest a few times a second is plenty.
        if !tick.is_multiple_of(6) {
            return;
        }
        let heroes = seen(world);
        // A hero who left takes their feud along; a crew left without its
        // quarrel goes home.
        let gone: Vec<PlayerId> = self
            .watches
            .keys()
            .filter(|o| !heroes.iter().any(|h| h.owner == **o))
            .copied()
            .collect();
        for owner in gone {
            if let Some(Watch {
                phase: Phase::Fighting { spot, .. } | Phase::Leaving { spot, .. },
                ..
            }) = self.watches.remove(&owner)
            {
                send_off(world, spot, None);
                self.used.push(spot);
            }
        }
        for h in &heroes {
            if h.bot {
                continue;
            }
            let mut w = self.watches.get(&h.owner).copied().unwrap_or(Watch {
                phase: Phase::None,
                busy_since: None,
            });
            // In a fight, and since when.
            let busy = h.f.standing() && tick.saturating_sub(h.f.last_combat) < ticks(IN_A_FIGHT);
            w.busy_since = match (busy, w.busy_since) {
                (true, None) => Some(tick),
                (true, since) => since,
                (false, _) => None,
            };
            w.phase = self.advance(world, world_seed, tick, h, &heroes, w);
            self.watches.insert(h.owner, w);
        }
        // Crews whose last one is beaten or gone: their spot is free again.
        let spots = &world.resource::<Fights>().spots;
        let (done, left): (Vec<usize>, Vec<usize>) =
            self.used.iter().partition(|s| spots[**s].members == 0);
        self.used = left;
        self.free.extend(done);
    }

    /// Deeds of this tick: a famous hero beat one of a gang's people, and
    /// that one takes it personally.
    fn make(&mut self, world: &mut World, world_seed: Seed, tick: u64) {
        let deeds = world.resource::<Fights>().deeds.clone();
        for d in deeds {
            if !GANGS.contains(&d.beaten) {
                continue;
            }
            let mut made = None;
            for (n, h, mut p, bot) in world
                .query::<(&Net, &Hero, &mut Progress, Has<crate::herobots::BotHero>)>()
                .iter_mut(world)
            {
                if n.0 != d.hero || bot || !ready_for_one(&p.sheet) {
                    continue;
                }
                p.sheet.nemesis = born(world_seed, &p.sheet, d.beaten, tick);
                p.changed = true;
                made = Some(h.owner);
            }
            if let Some(owner) = made {
                let delay = if self.hurry { 1.0 } else { BORN_DELAY };
                self.watches.insert(
                    owner,
                    Watch {
                        phase: Phase::Brewing {
                            word_at: tick + ticks(delay),
                        },
                        busy_since: None,
                    },
                );
            }
        }
    }

    /// One hero's feud, a step on.
    fn advance(
        &mut self,
        world: &mut World,
        world_seed: Seed,
        tick: u64,
        h: &Seen,
        heroes: &[Seen],
        w: Watch,
    ) -> Phase {
        let feud = h.feud;
        let pick = |salt: &str| {
            (world_seed.child(salt).child(feud.seed as u64).child(tick).0 & 0xff) as u8
        };
        match w.phase {
            // A hero who came with a feud on (or whose hero file just came
            // in): quiet for a while first.
            Phase::None if feud.seed != 0 => Phase::Quiet {
                from: tick,
                until: tick + self.wait(world_seed, &feud, JOIN_WAIT, tick),
                taunted: false,
            },
            Phase::None => Phase::None,
            // The feud was taken away (the debug menu): nothing to wait for.
            Phase::Brewing { .. }
            | Phase::Quiet { .. }
            | Phase::Lurking { .. }
            | Phase::Coming { .. }
            | Phase::Arrested { .. }
                if feud.seed == 0 =>
            {
                Phase::None
            }
            Phase::Brewing { word_at } => {
                if tick < word_at {
                    return w.phase;
                }
                self.news.push(news(h, event::BORN, pick("born"), 0, h.at));
                Phase::Quiet {
                    from: tick,
                    until: tick + self.wait(world_seed, &feud, FIRST_WAIT, tick),
                    taunted: false,
                }
            }
            Phase::Quiet {
                from,
                until,
                taunted,
            } => {
                if tick >= until {
                    let lurk = if self.hurry { 0.0 } else { LURK_MOST };
                    return Phase::Lurking {
                        until: tick + ticks(lurk),
                    };
                }
                // A word at half time, so the hero knows they are not
                // forgotten (not in the middle of something else).
                if !taunted && tick >= from + (until - from) / 2 && h.f.standing() && !self.hurry {
                    self.news
                        .push(news(h, event::TAUNT, pick("taunt"), 0, h.at));
                    return Phase::Quiet {
                        from,
                        until,
                        taunted: true,
                    };
                }
                w.phase
            }
            Phase::Lurking { until } => {
                let solids = world.resource::<Solids>().0.clone();
                if !in_the_street(world, &solids, h) {
                    return w.phase;
                }
                let busy = w
                    .busy_since
                    .is_some_and(|b| tick >= b + ticks(BUSY_SECONDS))
                    && h.f.health >= h.f.max_health * BUSY_FIT;
                if !busy && tick < until {
                    return w.phase;
                }
                let others: Vec<DVec3> = heroes.iter().map(|o| o.at).collect();
                match ambush_place(&solids, h.at, &others, pick("place")) {
                    Some((at, facing)) => {
                        self.news
                            .push(news(h, event::COMING, pick("coming"), 0, at));
                        let warning = if self.hurry { 1.0 } else { WARNING };
                        Phase::Coming {
                            strike_at: tick + ticks(warning),
                            at,
                            facing,
                        }
                    }
                    // Nowhere to come from here: a little later, then.
                    None => w.phase,
                }
            }
            Phase::Coming {
                strike_at,
                at,
                facing,
            } => {
                if tick < strike_at {
                    return w.phase;
                }
                let solids = world.resource::<Solids>().0.clone();
                // The hero left in those seconds (flew off, went indoors):
                // another time.
                if !in_the_street(world, &solids, h) || h.at.distance(at) > 80.0 {
                    return Phase::Lurking {
                        until: tick + ticks(LURK_MOST * 0.5),
                    };
                }
                let (spot, id) = self.strike(world, tick, h, heroes.len(), at, facing);
                let last = feud.beaten >= LAST;
                let what = if last { event::LAST_STAND } else { event::HERE };
                self.news.push(news(h, what, pick("here"), id.0, at));
                Phase::Fighting {
                    spot,
                    id,
                    since: tick,
                    far_since: None,
                    hurt_said: false,
                }
            }
            Phase::Fighting {
                spot,
                id,
                since,
                far_since,
                hurt_said,
            } => {
                let them = world
                    .query::<(&Net, &Motion, &Fighter)>()
                    .iter(world)
                    .find(|(n, ..)| n.0 == id)
                    .map(|(_, m, f)| (m.0.pos, *f));
                let beaten = them.is_none_or(|(_, f)| !f.fighting());
                if beaten {
                    let at = them.map_or(h.at, |t| t.0);
                    self.used.push(spot);
                    return self.beaten(world, world_seed, tick, h, id, at);
                }
                let (at, f) = them.expect("still there");
                // The hero is down: that is what they came for.
                if !h.f.fighting() {
                    self.news
                        .push(news(h, event::GLOATS, pick("gloats"), id.0, at));
                    change_feud(world, h.owner, |f| f.won = f.won.saturating_add(1));
                    send_off(world, spot, Some((h.at, tick)));
                    return Phase::Leaving {
                        spot,
                        until: tick + ticks(LEAVE_SECONDS),
                        wait: WON_WAIT,
                    };
                }
                // The hero got away, or it goes on for ever.
                let far = h.at.distance(at) > FAR;
                let far_since = match (far, far_since) {
                    (true, None) => Some(tick),
                    (true, s) => s,
                    (false, _) => None,
                };
                if far_since.is_some_and(|s| tick >= s + ticks(FAR_SECONDS))
                    || tick >= since + ticks(FIGHT_MOST)
                {
                    self.news.push(news(h, event::GONE, pick("gone"), 0, at));
                    send_off(world, spot, Some((h.at, tick)));
                    return Phase::Leaving {
                        spot,
                        until: tick + ticks(LEAVE_SECONDS),
                        wait: WON_WAIT,
                    };
                }
                let mut hurt_said = hurt_said;
                if !hurt_said && f.health < f.max_health * 0.5 {
                    hurt_said = true;
                    self.news.push(news(h, event::HURT, pick("hurt"), id.0, at));
                }
                Phase::Fighting {
                    spot,
                    id,
                    since,
                    far_since,
                    hurt_said,
                }
            }
            Phase::Leaving { spot, until, wait } => {
                let others: Vec<DVec3> = heroes.iter().map(|o| o.at).collect();
                if !gone_out_of_sight(world, spot, &others, tick >= until) {
                    return w.phase;
                }
                self.used.push(spot);
                if feud.seed == 0 {
                    return Phase::None;
                }
                Phase::Quiet {
                    from: tick,
                    until: tick + self.wait(world_seed, &feud, wait, tick),
                    taunted: false,
                }
            }
            Phase::Arrested { until } => {
                if tick < until {
                    return w.phase;
                }
                self.news
                    .push(news(h, event::ESCAPED, pick("escaped"), 0, h.at));
                Phase::Quiet {
                    from: tick,
                    until: tick + self.wait(world_seed, &feud, WAIT, tick),
                    taunted: false,
                }
            }
        }
    }

    /// They come round the corner at `at` with their crew: the spot and
    /// their entity.
    fn strike(
        &mut self,
        world: &mut World,
        tick: u64,
        h: &Seen,
        heroes: usize,
        at: DVec3,
        facing: DVec2,
    ) -> (usize, NetId) {
        let grudge = h.feud.beaten.min(LAST);
        let crew = crew_for(GANGS[gang_index(h.feud.gang)], grudge, heroes);
        let (only, their_crew) = match GANGS[gang_index(h.feud.gang)] {
            Faction::Jackets => (Some(EnemyKind::Greaser), None),
            Faction::Syndicate => (Some(EnemyKind::Gunsel), None),
            Faction::SkyPirates => (None, Some((EnemyKind::Buccaneer, EnemyKind::Gunner))),
            // The lab's brutes and technicians.
            _ => (None, None),
        };
        let spot = Spot {
            size: Some(crew + 1),
            only,
            crew: their_crew,
            once: true,
            lead: Some(EnemyKind::Nemesis),
            provoke: Some(f64::INFINITY),
            ..Spot::corner(at, facing)
        };
        let index = {
            let mut f = world.resource_mut::<Fights>();
            match combat::take_free_spot(&mut self.free, &f.spots) {
                Some(i) => {
                    let groups = f.spots[i].groups;
                    f.spots[i] = Spot { groups, ..spot };
                    i
                }
                None => {
                    f.spots.push(spot);
                    f.spots.len() - 1
                }
            }
        };
        combat::spawn_group(world, tick, index, heroes.max(1));
        // The one in front is the nemesis: as tough as their grudge, in
        // their own looks, and all of them after their hero.
        let mut id = NetId(0);
        for (n, mut en, mut f) in world
            .query::<(&Net, &mut combat::Enemy, &mut Fighter)>()
            .iter_mut(world)
        {
            if en.spot != index {
                continue;
            }
            f.target = Some(h.id);
            if en.kind == EnemyKind::Nemesis {
                id = n.0;
                en.grudge = grudge;
                en.look = Some(look(h.feud.seed, h.feud.gang));
                f.max_health *= TOUGHER[grudge as usize];
                f.health = f.max_health;
            }
        }
        (index, id)
    }

    /// The hero beat them: karma on top, and either they are out again in
    /// a minute, or (their last stand) the Sky Patrol comes for them.
    fn beaten(
        &mut self,
        world: &mut World,
        world_seed: Seed,
        tick: u64,
        h: &Seen,
        id: NetId,
        at: DVec3,
    ) -> Phase {
        let grudge = h.feud.beaten.min(LAST);
        let karma = progress::defeat_karma(BONUS[grudge as usize], h.f.level, h.f.level);
        let last = grudge >= LAST;
        {
            let mut f = world.resource_mut::<Fights>();
            f.rewards.push(combat::Reward { hero: h.id, karma });
            if last {
                // Something worth keeping, from their own pocket.
                f.drops.push(combat::Drop {
                    hero: h.id,
                    from: id,
                    at: at + DVec3::Y,
                    carried: None,
                    level: h.f.level,
                });
            }
        }
        let salt = if last { "locked" } else { "beaten" };
        let k = (world_seed
            .child(salt)
            .child(h.feud.seed as u64)
            .child(tick)
            .0
            & 0xff) as u8;
        if last {
            self.news.push(news(h, event::LOCKED, k, id.0, at));
            let lifetime = h.lifetime_after(karma);
            change_feud(world, h.owner, |f| {
                *f = Feud {
                    locked: f.locked.saturating_add(1),
                    since: lifetime,
                    ..Feud::default()
                };
            });
            let out = DVec2::new(h.at.x - at.x, h.at.z - at.z).normalize_or(DVec2::X);
            self.police_calls.push((at, out));
            Phase::None
        } else {
            self.news.push(news(h, event::BEATEN, k, id.0, at));
            change_feud(world, h.owner, |f| f.beaten = f.beaten.saturating_add(1));
            let escape = if self.hurry { 3.0 } else { ESCAPE };
            Phase::Arrested {
                until: tick + ticks(escape),
            }
        }
    }
}

impl Seen {
    /// The hero's lifetime karma once `karma` more is paid.
    fn lifetime_after(&self, karma: u32) -> u32 {
        self.lifetime.saturating_add(karma)
    }
}

/// News of `h`'s nemesis.
fn news(h: &Seen, event: u8, line: u8, id: u32, at: DVec3) -> ToClient {
    ToClient::Nemesis {
        owner: h.owner,
        seed: h.feud.seed,
        gang: h.feud.gang,
        beaten: h.feud.beaten,
        event,
        line,
        id,
        at: at.as_vec3().to_array(),
    }
}

fn seen(world: &mut World) -> Vec<Seen> {
    let mut heroes: Vec<Seen> = world
        .query::<(
            &Hero,
            &Net,
            &Motion,
            &Fighter,
            &Progress,
            Has<crate::herobots::BotHero>,
        )>()
        .iter(world)
        .map(|(h, n, m, f, p, bot)| Seen {
            owner: h.owner,
            id: n.0,
            at: m.0.pos,
            grounded: m.0.grounded,
            f: *f,
            feud: p.sheet.nemesis,
            lifetime: p.sheet.lifetime,
            bot,
        })
        .collect();
    heroes.sort_by_key(|h| h.id);
    heroes
}

fn position(world: &mut World, id: NetId) -> Option<DVec3> {
    world
        .query::<(&Net, &Motion)>()
        .iter(world)
        .find(|(n, _)| n.0 == id)
        .map(|(_, m)| m.0.pos)
}

fn change_feud(world: &mut World, owner: PlayerId, f: impl FnOnce(&mut Feud)) {
    let mut f = Some(f);
    for (h, mut p) in world.query::<(&Hero, &mut Progress)>().iter_mut(world) {
        if h.owner != owner {
            continue;
        }
        if let Some(f) = f.take() {
            f(&mut p.sheet.nemesis);
            p.changed = true;
        }
    }
}

/// Is the hero where a villain can walk up to them: on their feet in the
/// open air at street level, not flying, not in a building or under the
/// town, and not at Hero Hall's door?
fn in_the_street(world: &World, solids: &Obstacles, h: &Seen) -> bool {
    if h.f.status != Status::Standing || !h.grounded {
        return false;
    }
    let p = DVec2::new(h.at.x, h.at.z);
    let street = solids.ground_at(p).max(GROUND_Y);
    if (h.at.y - street).abs() > 2.5 || solids.inside(h.at + DVec3::Y).is_some() {
        return false;
    }
    let f = world.resource::<Fights>();
    !(f.home_is_hall && f.home.is_some_and(|hall| hall.distance(h.at) < HALL_CLEAR))
}

/// Where a nemesis and their crew come from: open street some 30 m from
/// the hero, round a corner if there is one (out of every hero's sight),
/// with a way to walk to the hero. `turn` varies the side they come from.
fn ambush_place(
    solids: &Obstacles,
    hero: DVec3,
    heroes: &[DVec3],
    turn: u8,
) -> Option<(DVec3, DVec2)> {
    let here = DVec2::new(hero.x, hero.z);
    let chest = DVec3::Y * 1.2;
    let open = |p: DVec2| {
        let y = solids.ground_for(p, hero.y).max(GROUND_Y);
        let at = DVec3::new(p.x, y, p.y);
        ((y - hero.y).abs() < 3.0
            && combat::room_to_stand(solids, p, y)
            && solids.inside(at + DVec3::Y).is_none())
        .then_some(at)
    };
    let mut seen: Option<DVec3> = None;
    let mut tries = 0;
    for far in AMBUSH {
        for k in 0..12u32 {
            let a = (k as f64 + turn as f64 / 256.0 * 12.0) * std::f64::consts::TAU / 12.0;
            let d = DVec2::new(det::cos(a), det::sin(a));
            let Some(at) = open(here + d * far) else {
                continue;
            };
            let hidden = heroes
                .iter()
                .all(|h| !combat::in_sight(solids, *h + chest, at + chest));
            if !hidden {
                seen.get_or_insert(at);
                continue;
            }
            // Round a corner: but can they walk from there? (A few
            // searches at most: each is about a millisecond.)
            tries += 1;
            if crate::nav::find_path(solids, at, hero).is_some() {
                return Some((at, (here - DVec2::new(at.x, at.z)).normalize_or(DVec2::X)));
            }
            if tries >= 4 {
                break;
            }
        }
    }
    // An open square: then they come in plain sight.
    let at = seen?;
    crate::nav::find_path(solids, at, hero)
        .map(|_| (at, (here - DVec2::new(at.x, at.z)).normalize_or(DVec2::X)))
}

/// The villains of `spot` who are still on their feet leave: with a point
/// to walk off to (away from the hero at `from`), or at once.
fn send_off(world: &mut World, spot: usize, from: Option<(DVec3, u64)>) {
    let solids = world.resource::<Solids>().0.clone();
    let mut there: Vec<(NetId, Entity, DVec3)> = world
        .query::<(Entity, &Net, &combat::Enemy, &Motion, &Fighter)>()
        .iter(world)
        .filter(|(_, _, en, _, f)| en.spot == spot && f.fighting())
        .map(|(e, n, _, m, _)| (n.0, e, m.0.pos))
        .collect();
    there.sort_by_key(|t| t.0);
    for (id, e, pos) in there {
        match from {
            Some((hero, _)) => {
                let away = DVec2::new(pos.x - hero.x, pos.z - hero.z).normalize_or(DVec2::X);
                let to = crate::incidents::flee_point(&solids, pos, away);
                if let Some(mut en) = world.get_mut::<combat::Enemy>(e) {
                    en.home = to;
                    en.leaving = true;
                    en.calm = true;
                    en.windup = None;
                    en.storm = None;
                }
                if let Some(mut f) = world.get_mut::<Fighter>(e) {
                    f.target = None;
                }
            }
            None => {
                let mut f = world.resource_mut::<Fights>();
                f.paths.remove(&id);
                f.spots[spot].members = f.spots[spot].members.saturating_sub(1);
                world.despawn(e);
            }
        }
    }
}

/// Takes away the leaving villains of `spot` no hero can see any more
/// (all of them, `now`). True once none is left on their feet.
fn gone_out_of_sight(world: &mut World, spot: usize, heroes: &[DVec3], now: bool) -> bool {
    let mut there: Vec<(NetId, Entity, DVec3)> = world
        .query::<(Entity, &Net, &combat::Enemy, &Motion, &Fighter)>()
        .iter(world)
        .filter(|(_, _, en, _, f)| en.spot == spot && f.fighting())
        .map(|(e, n, _, m, _)| (n.0, e, m.0.pos))
        .collect();
    there.sort_by_key(|t| t.0);
    let mut left = 0;
    for (id, e, pos) in there {
        if !now && heroes.iter().any(|h| h.distance(pos) < UNSEEN) {
            left += 1;
            continue;
        }
        let mut f = world.resource_mut::<Fights>();
        f.paths.remove(&id);
        f.spots[spot].members = f.spots[spot].members.saturating_sub(1);
        world.despawn(e);
    }
    left == 0
}
