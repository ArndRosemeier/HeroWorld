//! City events: now and then something too big for one street comes to
//! town, and the whole town knows. The sirens go, flares go up over it, and
//! it can be seen from the far side of town, so heroes fly towards it.
//!
//! - **Invasion**: a Zorrak mothership comes down out of the sky and hangs
//!   high over a neighbourhood; its saucers raid the streets under it.
//! - **Sky raid**: the sky pirates come as a fleet, an airship over every
//!   shop of a street at once.
//! - **March**: the Doctor's colossus walks out of its gate with squads of
//!   his technicians ahead of it.
//! - **Breach**: the Doctor's borer drills up through a street to loot it.
//!   The mole folk whose tunnels it cut through flee up ahead of it; talked
//!   down, they walk back to their hole and climb home.
//!
//! One at a time, a quarter of an hour or more apart, and only once the
//! team can take it. An event is a short alarm (its machine arrives in
//! plain view), then its sites, each an incident of an existing kind
//! ([`crate::incidents`]) that belongs to the event: beat them all and the
//! town is saved, beat some and the raiders are driven off, none and they
//! take what they came for. Either way their machine leaves in plain view.
//! While an event is on, no everyday trouble starts.
//!
//! Which, when and where come from the world's seed and a running count.
//! The machines' places are pure functions of the event's news and the game
//! clock ([`mothership_at`], [`borer_out`]), so the server's solids and
//! every client's picture agree.

use crate::alarms::{AlarmKind, Alarms};
use crate::collision::Solid;
use crate::combat::ticks;
use crate::combat::{self, EnemyKind, Fighter, Fights};
use crate::incidents::{self, IncidentKind, Incidents};
use crate::progress;
use crate::roosts::{roofs_under, saucer_span, AIRSHIP_LENGTH, SAUCER_RADIUS};
use crate::{Hero, Motion, Net, Solids, DT, GROUND_Y, TICK_HZ};
use bevy_ecs::prelude::*;
use glam::{DVec2, DVec3};
use hw_core::{det, NetId, Seed};
use hw_gen::building::BuildingUse;
use hw_gen::urban::area::Area;
use hw_gen::urban::world::TownWorld;
use hw_net::{FxKind, ToClient};
use std::collections::BTreeSet;

/// The first event comes no sooner than this after the world starts (s).
pub const FIRST_SECONDS: f64 = 480.0;
/// From one event's end to the next: at least this long (s), and up to
/// [`GAP_MORE`] more.
pub const GAP_SECONDS: f64 = 900.0;
pub const GAP_MORE: f64 = 300.0;
/// With no room for one (or a team too green), it looks again after this (s).
const RETRY_SECONDS: f64 = 60.0;
/// The alarm: this long from the sirens to the first villains (s).
pub const ALARM_SECONDS: f64 = 25.0;
/// Its machine takes this long to leave once it is over (s).
pub const LEAVE_SECONDS: f64 = 16.0;
/// A site waits this long for heroes (s) before its raiders make off.
pub const SITE_WAIT: f64 = 300.0;
/// What a breach leaves (the hole, the borer's wreck) stays while a hero is
/// within this of it (m), and at least [`REMAINS_LEAST`] seconds: it is
/// cleared away off camera.
pub const REMAINS_REACH: f64 = 260.0;
pub const REMAINS_LEAST: f64 = 40.0;
/// Events come this far from a hero who flies or runs at super speed (m)...
const NEAREST: f64 = 320.0;
const FARTHEST: f64 = 950.0;
/// ...and this far from one on foot.
const NEAREST_AFOOT: f64 = 160.0;
const FARTHEST_AFOOT: f64 = 480.0;
/// Saving the town pays every hero who won one of its sites this many
/// villains' worth of karma on top (times the share of sites won).
pub const BONUS: f32 = 10.0;

/// What has come to town.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EventKind {
    Invasion,
    SkyRaid,
    March,
    Breach,
}

impl EventKind {
    pub const ALL: [EventKind; 4] = [
        EventKind::Invasion,
        EventKind::SkyRaid,
        EventKind::March,
        EventKind::Breach,
    ];

    pub fn code(self) -> u8 {
        self as u8
    }

    pub fn from_code(c: u8) -> Option<Self> {
        Self::ALL.get(c as usize).copied()
    }

    /// The name by which screenshots and the debug menu ask for it.
    pub fn from_name(s: &str) -> Option<Self> {
        Some(match s {
            "invasion" | "mothership" => EventKind::Invasion,
            "skyraid" | "fleet" => EventKind::SkyRaid,
            "march" | "colossus" => EventKind::March,
            "breach" | "borer" => EventKind::Breach,
            _ => return None,
        })
    }

    /// What the town's alarm calls it.
    pub fn name(self) -> &'static str {
        match self {
            EventKind::Invasion => "Zorrak mothership over the city",
            EventKind::SkyRaid => "Sky pirate fleet raiding the shops",
            EventKind::March => "The colossus marches on the city",
            EventKind::Breach => "The Doctor's borer has broken through",
        }
    }

    /// The team's level it waits for.
    pub fn level(self) -> u8 {
        match self {
            EventKind::March => incidents::COLOSSUS_LEVEL,
            EventKind::Invasion => incidents::SAUCER_LEVEL,
            EventKind::SkyRaid | EventKind::Breach => 2,
        }
    }

    /// How often it is the one, against the others.
    fn weight(self) -> f64 {
        match self {
            EventKind::Invasion => 0.3,
            EventKind::SkyRaid => 0.3,
            EventKind::Breach => 0.25,
            EventKind::March => 0.15,
        }
    }
}

/// How an event stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// The sirens go; its machine is arriving.
    Alarm,
    /// Its sites are open.
    Underway,
    /// Over, with at least one site won: the raiders leave.
    Won,
    /// Over, with none won: they leave with what they came for.
    Lost,
    /// A breach's hole (and, won, the borer's wreck) left in the street.
    Aftermath,
    /// Gone.
    Over,
}

impl Phase {
    pub fn code(self) -> u8 {
        match self {
            Phase::Alarm => 0,
            Phase::Underway => 1,
            Phase::Won => 2,
            Phase::Lost => 3,
            Phase::Aftermath => 4,
            Phase::Over => 5,
        }
    }

    pub fn from_code(c: u8) -> Option<Self> {
        Some(match c {
            0 => Phase::Alarm,
            1 => Phase::Underway,
            2 => Phase::Won,
            3 => Phase::Lost,
            4 => Phase::Aftermath,
            5 => Phase::Over,
            _ => return None,
        })
    }
}

/// An event in town (or what is left of one).
#[derive(Clone, Debug, PartialEq)]
pub struct CityEvent {
    pub id: u32,
    pub kind: EventKind,
    /// Its middle, on the ground: under the mothership, where the borer
    /// comes up, the first shop, the colossus's gate.
    pub at: DVec3,
    /// Which way its machine points (the borer: along its street).
    pub facing: DVec2,
    pub phase: Phase,
    /// The tick its phase began.
    pub since: u64,
    pub level: u8,
    /// The sites to open when the alarm is over.
    planned: Vec<(IncidentKind, DVec2, DVec2)>,
    /// The raiders' craft, flying in during the alarm.
    pub craft: Vec<Craft>,
    /// Its open sites (incident numbers).
    pub sites: Vec<u32>,
    pub total: u8,
    pub won: u8,
    pub lost: u8,
    /// Heroes who were there when a site was won.
    credited: BTreeSet<NetId>,
}

impl CityEvent {
    fn news(&self) -> ToClient {
        ToClient::CityEvent {
            id: self.id,
            kind: self.kind.code(),
            at: self.at.as_vec3().to_array(),
            yaw: crate::props::yaw_to_byte(self.facing.x.atan2(self.facing.y)),
            phase: self.phase.code(),
            since: self.since.min(u32::MAX as u64) as u32,
            sites: self.total,
            won: self.won,
            lost: self.lost,
            level: self.level,
            craft: if self.phase == Phase::Alarm {
                self.craft
                    .iter()
                    .take(hw_net::protocol::MAX_EVENT_CRAFT)
                    .map(|c| hw_net::protocol::EventCraft {
                        saucer: c.saucer,
                        at: c.at.as_vec3().to_array(),
                        yaw: c.yaw as f32,
                        clear: c.clear as f32,
                    })
                    .collect()
            } else {
                Vec::new()
            },
        }
    }

    /// Seconds into its phase at `tick`.
    fn age(&self, tick: u64) -> f64 {
        tick.saturating_sub(self.since) as f64 * DT
    }
}

/// A raider's craft that comes with an event: a sky pirates' airship or a
/// Zorrak saucer, where it will hang over its site (as the raid itself
/// has it: [`crate::roosts::raid_mooring`], [`crate::roosts::saucer_hover`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Craft {
    pub saucer: bool,
    pub at: DVec3,
    /// An airship's heading (radians, 0 = +z, towards +x); the way a
    /// saucer comes down out of the sky.
    pub yaw: f64,
    /// The height an airship sails in at before it sinks to its place.
    pub clear: f64,
}

impl Craft {
    /// Where it is `left` seconds before the alarm ends; `None` while it
    /// is not in sight yet.
    pub fn arriving(&self, left: f64) -> Option<DVec3> {
        if self.saucer {
            crate::roosts::saucer_arrival(self.at, det::dir2(self.yaw), left)
        } else {
            Some(crate::roosts::raid_arrival(
                self.at, self.yaw, self.clear, left,
            ))
        }
    }
}

/// The craft the raids at `sites` will hang under, worked out as the raids
/// themselves will (a fight's spot is moved onto open ground the same way).
fn craft_for(
    w: &TownWorld,
    solids: &crate::collision::Obstacles,
    sites: &[(IncidentKind, DVec2, DVec2)],
) -> Vec<Craft> {
    use crate::roosts::{raid_mooring, raid_sail_height, saucer_hover};
    sites
        .iter()
        .enumerate()
        .filter_map(|(k, &(kind, p, _))| {
            let y = solids.ground_at(p).max(GROUND_Y);
            let p = combat::open_stand(solids, DVec3::new(p.x, y, p.y), p, &[]);
            let street = DVec3::new(p.x, solids.ground_at(p).max(GROUND_Y), p.y);
            match kind {
                IncidentKind::PirateRaid => {
                    let (at, yaw) = raid_mooring(w, street);
                    // What stands astern, on its way in.
                    let clear = raid_sail_height(w, at, yaw + std::f64::consts::PI);
                    Some(Craft {
                        saucer: false,
                        at,
                        yaw,
                        clear,
                    })
                }
                IncidentKind::SaucerRaid => Some(Craft {
                    saucer: true,
                    at: saucer_hover(w, street),
                    yaw: k as f64 * 2.1 + 0.6,
                    clear: 0.0,
                }),
                _ => None,
            }
        })
        .collect()
}

/// The town's city events.
#[derive(Default)]
pub struct CityEvents {
    /// The one that is on.
    pub current: Option<CityEvent>,
    /// The one that starts at the next step, and its raiders' craft as
    /// their worker sends them (see `begin`).
    coming: Option<(CityEvent, std::sync::mpsc::Receiver<Vec<Craft>>)>,
    /// What breaches left behind, until nobody is near.
    pub remains: Vec<CityEvent>,
    /// How many have started (seeds the next).
    pub count: u32,
    /// The next is due at this tick (set when the last one ended).
    next_at: Option<u64>,
    last_kind: Option<EventKind>,
    /// Seconds before the first one (default [`FIRST_SECONDS`]).
    pub first_after: f64,
    /// Start one of this kind at the next second, whatever the team's
    /// level (the debug menu, `HW_EVENT`, tests).
    pub forced: Option<EventKind>,
    /// No events start on their own (tests of other things).
    pub off: bool,
    /// Seconds a site waits for heroes (default [`SITE_WAIT`]).
    pub site_wait: f64,
    news: Vec<ToClient>,
}

/// A hero as events see them: who, where, their level, on foot or not.
type Seen = (NetId, DVec3, u8, bool);

fn seen_heroes(world: &mut World) -> Vec<Seen> {
    let mut heroes: Vec<Seen> = world
        .query::<(&Hero, &Net, &Motion, &Fighter)>()
        .iter(world)
        .map(|(_, n, m, f)| {
            let afoot = !f.kit.travels(crate::powers::travel::FLY)
                && !f.kit.travels(crate::powers::travel::SPEED);
            (n.0, m.0.pos, f.level, afoot)
        })
        .collect();
    heroes.sort_by_key(|h| h.0);
    heroes
}

impl CityEvents {
    pub fn new() -> Self {
        Self {
            first_after: FIRST_SECONDS,
            site_wait: SITE_WAIT,
            ..Default::default()
        }
    }

    /// Once a second: the event's alarm, sites and end, and the next one.
    pub(crate) fn step(
        &mut self,
        world: &mut World,
        tick: u64,
        incidents: &mut Incidents,
        alarms: &mut Alarms,
    ) {
        if !tick.is_multiple_of(TICK_HZ as u64) {
            return;
        }
        let heroes = seen_heroes(world);
        self.clear_remains(tick, &heroes);
        self.note_sites(incidents, &heroes);
        if let Some((mut ev, craft)) = self.coming.take() {
            // Planned a second ago: its raiders' ways in are worked out by
            // now (were they not, this waits for them, as it always did).
            ev.craft = craft.recv().unwrap_or_default();
            ev.since = tick;
            self.news.push(ev.news());
            self.current = Some(ev);
        }
        if self.current.is_some() {
            self.run(world, tick, incidents, alarms, &heroes);
        } else {
            incidents.ended.clear();
            self.begin(world, tick, incidents, &heroes);
        }
        incidents.paused = self.current.is_some() || self.coming.is_some();
    }

    /// What a breach left is cleared away once nobody is near.
    fn clear_remains(&mut self, tick: u64, heroes: &[Seen]) {
        let mut k = 0;
        while k < self.remains.len() {
            let r = &self.remains[k];
            let seen = heroes.iter().any(|h| h.1.distance(r.at) < REMAINS_REACH);
            if seen || r.age(tick) < REMAINS_LEAST {
                k += 1;
                continue;
            }
            let mut r = self.remains.remove(k);
            r.phase = Phase::Over;
            r.since = tick;
            self.news.push(r.news());
        }
    }

    /// Sites that ended since the last second: won or lost, and who was
    /// there.
    fn note_sites(&mut self, incidents: &mut Incidents, heroes: &[Seen]) {
        let ended = std::mem::take(&mut incidents.ended);
        let Some(ev) = self.current.as_mut() else {
            return;
        };
        let mut changed = false;
        for e in ended.iter().filter(|e| e.event == ev.id) {
            ev.sites.retain(|s| *s != e.id);
            if e.won {
                ev.won += 1;
                ev.credited.extend(
                    heroes
                        .iter()
                        .filter(|h| h.1.distance(e.at) < incidents::REWARD)
                        .map(|h| h.0),
                );
            } else {
                ev.lost += 1;
            }
            changed = true;
        }
        if changed {
            self.news.push(ev.news());
        }
    }

    fn run(
        &mut self,
        world: &mut World,
        tick: u64,
        incidents: &mut Incidents,
        alarms: &mut Alarms,
        heroes: &[Seen],
    ) {
        let wait = self.site_wait;
        let Some(ev) = self.current.as_mut() else {
            return;
        };
        match ev.phase {
            Phase::Alarm => {
                // The street clears: people run from where it comes down.
                alarms.raise_or_refresh(AlarmKind::Fight, ev.at, tick, TICK_HZ);
                if ev.age(tick) + 1e-9 < ALARM_SECONDS {
                    return;
                }
                for (kind, p, face) in std::mem::take(&mut ev.planned) {
                    if let Some(id) =
                        incidents.start_site(world, tick, kind, (p, face), ev.id, wait)
                    {
                        ev.sites.push(id);
                    }
                }
                ev.total = ev.sites.len() as u8;
                ev.since = tick;
                if ev.sites.is_empty() {
                    // No room after all: called off.
                    ev.phase = Phase::Over;
                    self.news.push(ev.news());
                    self.current = None;
                    self.next_at = Some(tick + ticks(RETRY_SECONDS));
                    return;
                }
                ev.phase = Phase::Underway;
                if ev.kind == EventKind::Breach {
                    alarms.raise_or_refresh(AlarmKind::Explosion, ev.at, tick, TICK_HZ);
                }
                self.news.push(ev.news());
            }
            Phase::Underway => {
                if !ev.sites.is_empty() {
                    return;
                }
                ev.phase = if ev.won > 0 { Phase::Won } else { Phase::Lost };
                ev.since = tick;
                self.news.push(ev.news());
                if ev.won == 0 {
                    return;
                }
                // The town thanks whoever fought for it.
                let share = ev.won as f32 / ev.total.max(1) as f32;
                let base = combat::enemy_spec(EnemyKind::Brute).karma;
                let mut f = world.resource_mut::<Fights>();
                for h in heroes.iter().filter(|h| ev.credited.contains(&h.0)) {
                    let one = progress::defeat_karma(base, ev.level, h.2) as f32;
                    let karma = ((one * BONUS * share).round() as u32).max(1);
                    f.rewards.push(combat::Reward { hero: h.0, karma });
                    let mut e = combat::event(tick, FxKind::CitySaved, h.0, h.0, h.1);
                    e.amount = karma.min(u16::MAX as u32) as u16;
                    f.events.push(e);
                }
            }
            Phase::Won | Phase::Lost => {
                if ev.age(tick) + 1e-9 < LEAVE_SECONDS {
                    return;
                }
                let mut ev = self.current.take().expect("an event is on");
                self.last_kind = Some(ev.kind);
                let seed = Seed(world.resource::<Fights>().seed)
                    .child("events gap")
                    .child(ev.id as u64);
                self.next_at = Some(tick + ticks(GAP_SECONDS + seed.unit() * GAP_MORE));
                ev.since = tick;
                if ev.kind == EventKind::Breach {
                    // The hole stays, and the borer's wreck if it was
                    // stopped (driven off, it went back down).
                    ev.won = (ev.phase == Phase::Won) as u8;
                    ev.phase = Phase::Aftermath;
                    self.news.push(ev.news());
                    self.remains.push(ev);
                } else {
                    ev.phase = Phase::Over;
                    self.news.push(ev.news());
                }
            }
            Phase::Aftermath | Phase::Over => {
                self.current = None;
            }
        }
    }

    /// Starts the next one when it is due and there is room for it.
    fn begin(&mut self, world: &mut World, tick: u64, incidents: &Incidents, heroes: &[Seen]) {
        let forced = self.forced.take();
        let due = tick >= self.next_at.unwrap_or(ticks(self.first_after));
        if heroes.is_empty() || (forced.is_none() && (self.off || !due)) {
            self.forced = forced;
            return;
        }
        let Some(town) = incidents.town().cloned() else {
            return;
        };
        let team = world.resource::<Fights>().team_level;
        let seed = Seed(world.resource::<Fights>().seed)
            .child("events")
            .child(self.count as u64);
        let mut rng = seed.rng();
        // The one the dice pick first, then the others in turn: whichever
        // has room in this part of town.
        let mut kinds: Vec<EventKind> = match forced {
            Some(k) => vec![k],
            None => EventKind::ALL
                .into_iter()
                .filter(|k| team >= k.level() && Some(*k) != self.last_kind)
                .collect(),
        };
        if kinds.is_empty() {
            self.next_at = Some(tick + ticks(RETRY_SECONDS));
            return;
        }
        let weights: Vec<f64> = kinds.iter().map(|k| k.weight()).collect();
        let first = rng.weighted(&weights);
        kinds.swap(0, first);
        let &(_, hero, _, afoot) = rng.pick(heroes);
        let me = DVec2::new(hero.x, hero.z);
        let plan = kinds.iter().find_map(|k| {
            // Forced, it may be nearer (a screenshot's hero stands still).
            let ring = match (forced.is_some(), afoot) {
                (true, _) => (60.0, FARTHEST),
                (false, true) => (NEAREST_AFOOT, FARTHEST_AFOOT),
                (false, false) => (NEAREST, FARTHEST),
            };
            plan(*k, &town, world, incidents, &mut rng, me, ring).map(|p| (*k, p))
        });
        let Some((kind, plan)) = plan else {
            self.next_at = Some(tick + ticks(RETRY_SECONDS));
            return;
        };
        self.count += 1;
        let solids = world.resource::<Solids>().0.clone();
        let y = solids.ground_at(plan.at).max(GROUND_Y);
        let level = team
            .saturating_add(2)
            .max(kind.level())
            .min(progress::MAX_LEVEL);
        let ev = CityEvent {
            id: self.count,
            kind,
            at: DVec3::new(plan.at.x, y, plan.at.y),
            facing: plan.facing.normalize_or(DVec2::Y),
            phase: Phase::Alarm,
            since: tick,
            level,
            craft: Vec::new(),
            planned: plan.sites.clone(),
            sites: Vec::new(),
            total: 0,
            won: 0,
            lost: 0,
            credited: BTreeSet::new(),
        };
        // Where the raiders' craft moor and how high they sail in takes a
        // search over the roofs for each (20 to 50 ms): on a worker, not in
        // the tick. The event starts at the next second's step whatever
        // the worker's pace, so the same game gives the same event tick.
        let (tx, rx) = std::sync::mpsc::channel();
        let sites = plan.sites;
        let work = move || {
            let _ = tx.send(craft_for(&town, &solids, &sites));
        };
        let spawned = std::thread::Builder::new()
            .name("event craft".into())
            .spawn(work.clone());
        if spawned.is_err() {
            // No thread to be had: here and now, as before.
            work();
        }
        self.coming = Some((ev, rx));
    }

    /// The solids of the events' machines at `tick`, those near any of
    /// `heroes` only: the mothership where it hangs (or comes down, or
    /// leaves), the borer as far as it is out of the ground.
    pub fn solids_near(&self, w: &TownWorld, heroes: &[DVec3], tick: u64) -> Vec<Solid> {
        let mut out = Vec::new();
        for ev in self.current.iter().chain(self.remains.iter()) {
            let age = ev.age(tick);
            if ev.phase == Phase::Alarm {
                // The raiders' craft on their way in are as solid as the
                // ones that hang there afterwards.
                for c in &ev.craft {
                    let Some(at) = c.arriving(ALARM_SECONDS - age) else {
                        continue;
                    };
                    let reach = if c.saucer {
                        SAUCER_RADIUS
                    } else {
                        AIRSHIP_LENGTH
                    } + 40.0;
                    if heroes.iter().any(|h| h.distance(at) < reach) {
                        if c.saucer {
                            out.extend(crate::airships::saucer_solids(at));
                        } else {
                            out.extend(crate::airships::pirate_solids(at, c.yaw));
                        }
                    }
                }
            }
            match ev.kind {
                EventKind::Invasion => {
                    let hover = mothership_hover(w, ev.at);
                    let Some(at) = mothership_at(hover, ev.id, ev.phase, age) else {
                        continue;
                    };
                    let reach = MOTHERSHIP_RADIUS + 40.0;
                    if heroes.iter().any(|h| h.distance(at) < reach) {
                        out.extend(mothership_solids(at));
                    }
                }
                EventKind::Breach => {
                    let shown = borer_out(ev.phase, age, ev.won > 0);
                    if shown > 0.02 && heroes.iter().any(|h| h.distance(ev.at) < 60.0) {
                        out.extend(borer_solids(ev.at, ev.facing, shown));
                    }
                }
                EventKind::SkyRaid | EventKind::March => {}
            }
        }
        out
    }

    /// The event that is on and what is left of earlier ones, for a player
    /// who joins.
    pub fn snapshot(&self) -> Vec<ToClient> {
        self.current
            .iter()
            .chain(self.remains.iter())
            .map(CityEvent::news)
            .collect()
    }

    pub fn take_news(&mut self) -> Vec<ToClient> {
        std::mem::take(&mut self.news)
    }
}

/// Where an event comes and its sites.
struct Plan {
    at: DVec2,
    facing: DVec2,
    sites: Vec<(IncidentKind, DVec2, DVec2)>,
}

/// Sites of one event stand at least this far apart (m).
const SITES_APART: f64 = 75.0;

/// Up to `n` of `from` (in order), each at least `apart` from the others
/// and from `taken`.
fn spread(from: &[(DVec2, DVec2)], taken: &[DVec2], n: usize, apart: f64) -> Vec<(DVec2, DVec2)> {
    let mut got: Vec<(DVec2, DVec2)> = Vec::new();
    for c in from {
        if got.len() == n {
            break;
        }
        let clear = |p: &DVec2| p.distance(c.0) >= apart;
        if taken.iter().all(clear) && got.iter().all(|g| clear(&g.0)) {
            got.push(*c);
        }
    }
    got
}

/// A place for an event of `kind` in `town`, `ring` (nearest, farthest, m)
/// from the hero at `me`; none if this part of town has no room for it.
fn plan(
    kind: EventKind,
    town: &Area,
    world: &World,
    incidents: &Incidents,
    rng: &mut hw_core::Rng,
    me: DVec2,
    ring: (f64, f64),
) -> Option<Plan> {
    let in_ring = |p: DVec2| (ring.0..ring.1).contains(&p.distance(me));
    let solids = world.resource::<Solids>().0.clone();
    let quarter = town.town.dystopia.as_ref();
    let held = |p: DVec2| quarter.is_some_and(|d| d.contains(p));
    // Clear of the trouble already open.
    let open: Vec<DVec2> = incidents
        .open
        .iter()
        .map(|i| DVec2::new(i.at.x, i.at.z))
        .collect();
    let free = |p: DVec2| open.iter().all(|o| o.distance(p) >= SITES_APART);
    // Street points and the way across the street there.
    let mut streets: Vec<(DVec2, DVec2)> = town
        .roads
        .iter()
        .filter(|r| !r.main)
        .flat_map(|r| r.pts.windows(2).map(|w| (w[0], (w[1] - w[0]).perp())))
        .filter(|(p, _)| free(*p))
        .collect();
    let mut shops: Vec<(DVec2, DVec2)> = town
        .buildings
        .iter()
        .filter(|b| b.site.usage == BuildingUse::ShopsAndOffices)
        .map(|b| {
            let s = &b.site;
            let front = s.origin + s.along * s.size.x * 0.5 - s.inward * 3.0;
            (front, -s.inward)
        })
        .filter(|(p, _)| !held(*p) && free(*p))
        .collect();
    rng.shuffle(&mut streets);
    rng.shuffle(&mut shops);
    let near = |from: &[(DVec2, DVec2)], c: DVec2, lo: f64, hi: f64| -> Vec<(DVec2, DVec2)> {
        from.iter()
            .filter(|(p, _)| (lo..hi).contains(&p.distance(c)))
            .copied()
            .collect()
    };
    match kind {
        EventKind::Invasion => {
            // Three saucers round the place the mothership hangs over.
            let open_streets: Vec<_> = streets.iter().filter(|s| !held(s.0)).copied().collect();
            open_streets
                .iter()
                .filter(|(p, _)| in_ring(*p))
                .take(12)
                .find_map(|&(c, face)| {
                    let sites = spread(&near(&open_streets, c, 45.0, 210.0), &[], 3, SITES_APART);
                    (sites.len() >= 2).then(|| Plan {
                        at: c,
                        facing: face,
                        sites: sites
                            .into_iter()
                            .map(|(p, f)| (IncidentKind::SaucerRaid, p, f))
                            .collect(),
                    })
                })
        }
        EventKind::SkyRaid => {
            // An airship over each of three shops: far enough apart to hang
            // clear of each other.
            let apart = SITES_APART.max(AIRSHIP_LENGTH + 20.0);
            shops
                .iter()
                .filter(|(p, _)| in_ring(*p))
                .take(12)
                .find_map(|&first| {
                    let more = spread(&near(&shops, first.0, apart, 280.0), &[first.0], 2, apart);
                    (!more.is_empty()).then(|| Plan {
                        at: first.0,
                        facing: first.1,
                        sites: std::iter::once(first)
                            .chain(more)
                            .map(|(p, f)| (IncidentKind::PirateRaid, p, f))
                            .collect(),
                    })
                })
        }
        EventKind::March => {
            // Out of its gate, wherever that is, squads ahead of it.
            if incidents
                .open
                .iter()
                .any(|i| i.kind == IncidentKind::Colossus)
            {
                return None;
            }
            let gate = incidents::colossus_gate(town, world)?;
            if !free(gate.0) {
                return None;
            }
            let escorts = spread(
                &near(&streets, gate.0, SITES_APART, 220.0),
                &[gate.0],
                2,
                SITES_APART,
            );
            Some(Plan {
                at: gate.0,
                facing: gate.1,
                sites: std::iter::once((IncidentKind::Colossus, gate.0, gate.1))
                    .chain(
                        escorts
                            .into_iter()
                            .map(|(p, f)| (IncidentKind::Breakout, p, f)),
                    )
                    .collect(),
            })
        }
        EventKind::Breach => {
            // Up through a street; its crew behind it, and the mole folk
            // it drove up a little way down the street.
            let open_streets: Vec<_> = streets.iter().filter(|s| !held(s.0)).copied().collect();
            open_streets
                .iter()
                .filter(|(p, _)| in_ring(*p))
                .take(12)
                .find_map(|&(c, face)| {
                    // Along the street, whichever way keeps its whole hull
                    // clear of the houses.
                    let street = -face.perp().normalize_or(DVec2::Y);
                    let along = [street, -street]
                        .into_iter()
                        .find(|a| borer_clear(&solids, c, *a))?;
                    let crew = c - along * BORER_CREW_BACK;
                    let moles = near(&open_streets, c, 26.0, 60.0)
                        .into_iter()
                        .find(|m| m.0.distance(crew) >= incidents::SAME_EVENT_APART + 2.0)?;
                    Some(Plan {
                        at: c,
                        facing: along,
                        sites: vec![
                            (IncidentKind::Breakout, crew, face),
                            (IncidentKind::Surfacing, moles.0, moles.1),
                        ],
                    })
                })
        }
    }
}

// The mothership ------------------------------------------------------

/// How many times a raiding saucer's size the mothership is.
pub const MOTHERSHIP_SCALE: f64 = 4.0;
/// Its rim's radius (m).
pub const MOTHERSHIP_RADIUS: f64 = SAUCER_RADIUS * MOTHERSHIP_SCALE;
/// Its rim hangs at least this high over the street, and over any roof
/// under it (m).
const MOTHERSHIP_OVER_STREET: f64 = 95.0;
const MOTHERSHIP_OVER_ROOFS: f64 = 40.0;
/// It comes down from this far up (m).
const MOTHERSHIP_FROM: f64 = 700.0;
/// The largest side of a solid tile (m): small enough to count as a mover.
const TILE: f64 = 4.6;

/// Where the mothership hangs (its rim's middle) over the event at
/// `centre`: clear of every roof under it. Straight from the town plan, so
/// server and clients agree.
pub fn mothership_hover(w: &TownWorld, centre: DVec3) -> DVec3 {
    let c = DVec2::new(centre.x, centre.z);
    let r = MOTHERSHIP_RADIUS + 4.0;
    let roofs = roofs_under(w, c, DVec2::X, r, r).max(centre.y);
    let y = (centre.y + MOTHERSHIP_OVER_STREET).max(roofs + MOTHERSHIP_OVER_ROOFS);
    DVec3::new(centre.x, y, centre.z)
}

/// Where the mothership of event `id` is, `age` seconds into `phase`: it
/// comes down out of the sky during the alarm, hangs at `hover`, and when
/// it is over lifts a little, thinks, and is off up into the sky faster and
/// faster. `None` when there is none.
pub fn mothership_at(hover: DVec3, id: u32, phase: Phase, age: f64) -> Option<DVec3> {
    match phase {
        Phase::Alarm => {
            let s = (1.0 - age / ALARM_SECONDS).clamp(0.0, 1.0);
            Some(hover + DVec3::Y * (MOTHERSHIP_FROM * s * s))
        }
        Phase::Underway => Some(hover),
        Phase::Won | Phase::Lost => {
            if age > LEAVE_SECONDS {
                return None;
            }
            let dir = det::dir2(id as f64 * 2.4);
            let hop = 14.0 * (age / 2.5).min(1.0);
            let t = (age - 4.0).max(0.0);
            let off = 2.2 * t * t * t;
            let up = hop + 9.0 * t * t;
            Some(hover + DVec3::new(dir.x * off, up, dir.y * off))
        }
        Phase::Aftermath | Phase::Over => None,
    }
}

/// The mothership whose rim's middle is at `at`, as upright tiles over its
/// disc: a raiding saucer's shape ([`saucer_span`]), [`MOTHERSHIP_SCALE`]
/// times the size.
pub fn mothership_solids(at: DVec3) -> Vec<Solid> {
    let big = MOTHERSHIP_RADIUS;
    let n = ((2.0 * big) / (TILE - 0.3)).ceil() as usize;
    let side = 2.0 * big / n as f64;
    let mut out = Vec::new();
    for i in 0..n {
        for k in 0..n {
            let x0 = -big + side * i as f64;
            let z0 = -big + side * k as f64;
            let near = |a: f64, b: f64| {
                if a < 0.0 && b > 0.0 {
                    0.0
                } else {
                    a.abs().min(b.abs())
                }
            };
            let r = near(x0, x0 + side).hypot(near(z0, z0 + side));
            let Some((under, over)) = saucer_span(r / MOTHERSHIP_SCALE) else {
                continue;
            };
            out.push(Solid {
                origin: DVec2::new(at.x + x0 + side * 0.5, at.z + z0 + side * 0.5),
                along: DVec2::X,
                inward: DVec2::Y,
                min: DVec2::splat(-side * 0.5),
                max: DVec2::splat(side * 0.5),
                y0: at.y + under * MOTHERSHIP_SCALE,
                y1: at.y + over * MOTHERSHIP_SCALE,
            });
        }
    }
    out
}

// The borer -----------------------------------------------------------

/// The Doctor's borer: a riveted iron hull with a fluted drill for a nose,
/// come up through the street at a slant. Sizes along its axis from its
/// tail (m): the hull, then the drill's cone.
pub const BORER_HULL: f64 = 13.0;
pub const BORER_NOSE: f64 = 6.5;
pub const BORER_LEN: f64 = BORER_HULL + BORER_NOSE;
/// The hull's radius (m).
pub const BORER_R: f64 = 2.3;
/// How steeply it comes up (radians from the level).
pub const BORER_PITCH: f64 = 0.52;
/// Fully out, this much of its tail is still in the ground (m along it).
pub const BORER_SUNK: f64 = 4.5;
/// It comes up in the last this many seconds of the alarm, and goes back
/// down in as long when it is driven off unbeaten.
pub const BORER_RISE: f64 = 9.0;
/// Its crew stands this far behind where it comes up (m).
pub const BORER_CREW_BACK: f64 = 11.0;

/// How far the borer is out of the ground (0 not at all, 1 all the way),
/// `age` seconds into `phase`; `stopped` is whether heroes won a site
/// (then its wreck stays where it is).
pub fn borer_out(phase: Phase, age: f64, stopped: bool) -> f64 {
    let ease = |s: f64| {
        let s = s.clamp(0.0, 1.0);
        s * s * (3.0 - 2.0 * s)
    };
    match phase {
        Phase::Alarm => ease((age - (ALARM_SECONDS - BORER_RISE)) / BORER_RISE),
        Phase::Underway | Phase::Won => 1.0,
        Phase::Lost => 1.0 - ease((age - 2.0) / BORER_RISE),
        Phase::Aftermath => stopped as u8 as f64,
        Phase::Over => 0.0,
    }
}

/// The borer's radius `s` metres along its axis from its tail.
pub fn borer_r(s: f64) -> f64 {
    if !(0.0..=BORER_LEN).contains(&s) {
        0.0
    } else if s < 0.8 {
        // The tail's rounded end.
        BORER_R * (0.55 + 0.45 * (s / 0.8))
    } else if s <= BORER_HULL {
        BORER_R
    } else {
        // The drill: a cone a little wider than the hull at its root.
        (BORER_R + 0.25) * (1.0 - (s - BORER_HULL) / BORER_NOSE).max(0.0)
    }
}

/// Where the point `s` metres along the borer's axis from its tail is,
/// for a borer come up at `at` (on the ground) along `facing`, `out` of
/// the ground (see [`borer_out`]).
pub fn borer_axis(at: DVec3, facing: DVec2, out: f64, s: f64) -> DVec3 {
    let (sp, cp) = det::sin_cos(BORER_PITCH);
    // Fully in, its nose is just under the street.
    let slide = (1.0 - out) * (BORER_LEN - BORER_SUNK + 2.0);
    let d = s - BORER_SUNK - slide;
    at + DVec3::new(facing.x * cp * d, sp * d, facing.y * cp * d)
}

/// Whether a borer coming up at `c` heading `facing` keeps its whole
/// hull, and a walker's width beside it, clear of every building.
fn borer_clear(solids: &crate::collision::Obstacles, c: DVec2, facing: DVec2) -> bool {
    let (_, cp) = det::sin_cos(BORER_PITCH);
    let room = BORER_R + 2.0;
    let near = solids.buildings_near(c, BORER_LEN + 30.0);
    let steps = (BORER_LEN / 1.5).ceil() as usize;
    (0..=steps).all(|k| {
        let s = BORER_LEN * k as f64 / steps as f64;
        let q = c + facing * ((s - BORER_SUNK) * cp);
        near.iter().all(|&b| {
            solids.building_bounds(b).is_none_or(|(lo, hi)| {
                let d = (lo - q).max(q - hi).max(DVec2::ZERO);
                d.length() >= room
            })
        })
    })
}

/// The borer as upright boxes: its hull sliced along its length, each
/// slice from the street up to the hull's top there.
pub fn borer_solids(at: DVec3, facing: DVec2, out: f64) -> Vec<Solid> {
    let (_, cp) = det::sin_cos(BORER_PITCH);
    let facing = facing.normalize_or(DVec2::Y);
    let slices = (BORER_LEN / 1.5).ceil() as usize;
    let long = BORER_LEN / slices as f64;
    let mut solids = Vec::new();
    for i in 0..slices {
        let s = long * (i as f64 + 0.5);
        let r = borer_r(s).max(borer_r(s - long * 0.5));
        let c = borer_axis(at, facing, out, s);
        let top = c.y + r / cp;
        if r < 0.1 || top < at.y + 0.3 {
            continue;
        }
        // Where the hull has left the street, it is solid from its
        // underside up (one can walk under the drill).
        let under = (c.y - r / cp - 0.4).max(at.y - 1.0);
        solids.push(Solid {
            origin: DVec2::new(c.x, c.z),
            along: -facing.perp(),
            inward: facing,
            min: DVec2::new(-r, -long * cp * 0.5),
            max: DVec2::new(r, long * cp * 0.5),
            y0: under,
            y1: top,
        });
    }
    solids
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mothership_comes_down_hangs_and_leaves() {
        let hover = DVec3::new(10.0, 120.0, -5.0);
        let at = |p, age| mothership_at(hover, 3, p, age);
        assert!(at(Phase::Alarm, 0.0).unwrap().y > hover.y + 600.0);
        assert_eq!(at(Phase::Alarm, ALARM_SECONDS), Some(hover));
        assert_eq!(at(Phase::Underway, 50.0), Some(hover));
        let going = at(Phase::Won, LEAVE_SECONDS - 0.1).unwrap();
        assert!(going.y > hover.y + 900.0, "{going:?}");
        assert_eq!(at(Phase::Lost, LEAVE_SECONDS + 1.0), None);
        assert_eq!(at(Phase::Over, 0.0), None);
    }

    #[test]
    fn the_mothership_is_solid_under_its_whole_disc() {
        let at = DVec3::new(0.0, 100.0, 0.0);
        let solids = mothership_solids(at);
        let inside = |p: DVec3| {
            solids.iter().any(|s| {
                let d = DVec2::new(p.x, p.z) - s.origin;
                d.x.abs() <= s.max.x && d.y.abs() <= s.max.y && (s.y0..=s.y1).contains(&p.y)
            })
        };
        assert!(inside(at));
        assert!(inside(at + DVec3::X * (MOTHERSHIP_RADIUS - 3.0)));
        assert!(!inside(at + DVec3::X * (MOTHERSHIP_RADIUS + 3.0)));
        assert!(!inside(at - DVec3::Y * 12.0));
        assert!(solids
            .iter()
            .all(|s| s.max.x * 2.0 <= TILE && s.max.y * 2.0 <= TILE));
    }

    #[test]
    fn the_borer_comes_up_late_in_the_alarm_and_stays_when_stopped() {
        assert_eq!(borer_out(Phase::Alarm, 0.0, false), 0.0);
        assert_eq!(borer_out(Phase::Alarm, ALARM_SECONDS, false), 1.0);
        assert_eq!(borer_out(Phase::Lost, 60.0, false), 0.0);
        assert_eq!(borer_out(Phase::Aftermath, 60.0, true), 1.0);
        assert_eq!(borer_out(Phase::Aftermath, 60.0, false), 0.0);
        // Out, its drill's tip stands well over the street; in, nothing
        // of it does.
        let at = DVec3::new(0.0, 4.0, 0.0);
        let tip = borer_axis(at, DVec2::Y, 1.0, BORER_LEN);
        assert!(tip.y > at.y + 6.0 && tip.z > 10.0, "{tip:?}");
        assert!(borer_axis(at, DVec2::Y, 0.0, BORER_LEN).y < at.y);
        assert!(borer_solids(at, DVec2::Y, 0.0).is_empty());
        let solids = borer_solids(at, DVec2::Y, 1.0);
        assert!(solids.len() > 6);
        assert!(solids.iter().all(|s| s.y1 > at.y && s.y0 >= at.y - 1.0));
    }
}
