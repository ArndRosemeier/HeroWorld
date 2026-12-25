//! The citizens on screen: the ones near the camera (worked out from the
//! town seed and the game time, see `hw_sim::citizens`) shown with Engine
//! crowds, one crowd per look. The nearest become full characters, which
//! can be knocked over.

use crate::people::Built;
use engine::prelude::*;
use glam::DVec2;
use hw_core::Act;
use hw_sim::alarms::Alarms;
use hw_sim::citizens::{Citizen, Citizens, Indoor};
use hw_sim::fame::{self, Fame, Greeting};
use std::collections::{BTreeMap, BTreeSet};

/// Citizens are shown within this distance of the camera...
pub const SHOW_RADIUS: f64 = 260.0;
/// ...and at most this many at once (the nearest).
pub const MAX_SHOWN: usize = 600;
/// Running from trouble: how fast a citizen's clock goes (forwards, or
/// backwards to run back the way it came).
const RUN: f64 = 2.6;
/// Full characters (the rest are drawn instanced).
const NEAR_M: f32 = 22.0;
const NEAR_MAX: usize = 20;

/// The looks a hero's fans go about in (see [`CrowdView::add_fan_look`])
/// are numbered from here, clear of the citizens' and the mole folk's.
pub const FAN_LOOK: u32 = 1000;

/// What townsfolk do for a hero they know, as crowd poses.
pub const FAME_POSES: [&str; 5] = ["wave", "clap", "cheer", "autograph", "thanks"];

/// A hero in the street, as the townsfolk see them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Star {
    /// The hero's number (their entity's).
    pub id: u32,
    /// Feet, in the town's frame.
    pub at: glam::DVec3,
    /// How fast they move (m/s).
    pub speed: f64,
    pub fame: Fame,
}

/// Someone who stopped for a hero.
#[derive(Clone, Copy, Debug)]
struct Admirer {
    star: u32,
    how: Greeting,
    /// When they go on their way (the town's clock).
    until: f64,
    /// Their book is signed: they cheer.
    signed: bool,
}

/// Something an admirer did this frame, for the words over their head.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Greeted {
    pub citizen: u64,
    pub star: u32,
    /// Where the citizen stands.
    pub at: glam::DVec3,
    pub how: Greeting,
    /// One of the hero's fans, in the colours.
    pub fan: bool,
    /// Their book was just signed (the greeting is the thanks).
    pub signed: bool,
}

/// A citizen on screen: the agent it is, in the crowd of the look it had
/// when it was added. The crowd is kept with the agent, so the agent is
/// always used with the crowd that holds it.
struct Shown {
    look: u32,
    crowd: CrowdId,
    agent: CrowdAgentId,
    /// The pose it is held in (what it does where it stands).
    pose: Option<&'static str>,
}

pub struct CrowdView {
    crowds: BTreeMap<u32, CrowdId>,
    /// Looks that fit in a car seat (`Built::sits`).
    sits: BTreeMap<u32, bool>,
    shown: BTreeMap<u64, Shown>,
    /// Seconds a citizen is behind the town's clock (it spent them lying
    /// on the ground after a knock).
    delay: BTreeMap<u64, f64>,
    /// Citizens knocked over and not up yet, with their character.
    down: BTreeMap<u64, EntityId>,
    /// Running from trouble: how fast each one's clock goes (see [`RUN`]).
    running: BTreeMap<u64, f64>,
    /// Who is near enough to show (looked up twice a second; their places
    /// are worked out every frame).
    near: Vec<u64>,
    refresh: f64,
    /// Where the citizens shown stood this frame.
    placed: Vec<glam::DVec3>,
    /// People indoors to show next update (see [`Self::set_indoor`]).
    indoor: Vec<Indoor>,
    /// The heroes about, and how well the town knows them.
    stars: Vec<Star>,
    /// Our own hero's fame, and the town's seed: who is a fan.
    fans: (hw_core::Seed, Fame),
    /// Citizens who stopped for a hero, and when each may stop again.
    admirers: BTreeMap<u64, Admirer>,
    met: BTreeMap<u64, f64>,
    /// Where each admirer stands.
    admired_at: BTreeMap<u64, glam::DVec3>,
    /// Who stopped, cheered or got their book signed this frame.
    pub greeted: Vec<Greeted>,
}

impl Default for CrowdView {
    fn default() -> Self {
        Self::new()
    }
}

/// How close to someone who has stopped for a hero nobody else stops (m):
/// two people side by side, not one inside the other.
const ADMIRER_ROOM: f64 = 0.8;

/// The room a hero in the street has to themselves (m): whoever would walk
/// or stand nearer goes round.
const HERO_ROOM: f64 = 0.9;

/// Where someone at `pos` is drawn so that no hero stands inside them.
/// A walker (`along`: their heading) steps sideways off their line, on the
/// side they are already on, just far enough to pass the hero's room, so
/// they slide round without a jump; someone standing is put straight back
/// to the room's edge.
fn make_way(stars: &[Star], pos: glam::DVec3, along: Option<DVec2>) -> glam::DVec3 {
    let mut p = DVec2::new(pos.x, pos.z);
    for s in stars {
        if (s.at.y - pos.y).abs() > 2.0 {
            continue;
        }
        let from = p - DVec2::new(s.at.x, s.at.z);
        let d = from.length();
        if d >= HERO_ROOM {
            continue;
        }
        match along.and_then(|a| a.try_normalize()) {
            Some(a) => {
                let side = DVec2::new(a.y, -a.x);
                let (ahead, beside) = (from.dot(a), from.dot(side));
                let clear = (HERO_ROOM * HERO_ROOM - ahead * ahead).max(0.0).sqrt();
                let to = if beside < 0.0 { -clear } else { clear };
                p += side * (to - beside);
            }
            None => p += from.try_normalize().unwrap_or(DVec2::X) * (HERO_ROOM - d),
        }
    }
    glam::DVec3::new(p.x, pos.y, p.y)
}

impl CrowdView {
    pub fn new() -> Self {
        Self {
            crowds: BTreeMap::new(),
            sits: BTreeMap::new(),
            shown: BTreeMap::new(),
            delay: BTreeMap::new(),
            down: BTreeMap::new(),
            running: BTreeMap::new(),
            near: Vec::new(),
            refresh: 0.0,
            placed: Vec::new(),
            indoor: Vec::new(),
            stars: Vec::new(),
            fans: (hw_core::Seed(0), Fame::Nobody),
            admirers: BTreeMap::new(),
            met: BTreeMap::new(),
            admired_at: BTreeMap::new(),
            greeted: Vec::new(),
        }
    }

    /// The heroes in the street this frame, and our own hero's fame in
    /// the town of `seed` (who goes about in their colours).
    pub fn set_stars(&mut self, stars: Vec<Star>, seed: hw_core::Seed, mine: Fame) {
        self.stars = stars;
        self.fans = (seed, mine);
    }

    /// The one waiting with an autograph book for hero `star`, if any:
    /// who, and where they stand.
    pub fn autograph_seeker(&self, world: &World, star: u32) -> Option<(u64, Vec3)> {
        self.admirers
            .iter()
            .find(|(_, a)| a.star == star && a.how == Greeting::Autograph && !a.signed)
            .and_then(|(id, _)| {
                let s = self.shown.get(id)?;
                let p = world.crowd_agent_place(s.crowd, s.agent).ok()?;
                Some((*id, p.position))
            })
    }

    /// Hero `star` signed `citizen`'s book: they cheer a moment longer.
    pub fn signed(&mut self, citizen: u64, time: f64) {
        if let Some(a) = self.admirers.get_mut(&citizen) {
            if !a.signed {
                a.signed = true;
                a.until = time + 3.5;
                if let Some(at) = self.admired_at.get(&citizen).copied() {
                    self.greeted.push(Greeted {
                        citizen,
                        star: a.star,
                        at,
                        how: a.how,
                        fan: false,
                        signed: true,
                    });
                }
            }
        }
    }

    /// How many people have stopped for a hero right now.
    pub fn admirers(&self) -> usize {
        self.admirers.len()
    }

    /// A fan look of our hero is built: it becomes a crowd like the
    /// citizens' (look number [`FAN_LOOK`] + `k`). Returns whether a crowd
    /// was made.
    pub fn add_fan_look(&mut self, world: &mut World, k: u8, built: &Built) -> EngineResult<bool> {
        self.add_look(world, FAN_LOOK + k as u32, built)
    }

    /// The fans' crowds go (our hero changed their looks, or another hero
    /// is played): the fans on screen leave them first, so no agent
    /// outlives its crowd, and come back as the townsfolk they are until
    /// the new looks are built. Only this view holds agents of fan crowds.
    pub fn drop_fan_looks(&mut self, world: &mut World) {
        let fans: Vec<u64> = self
            .shown
            .iter()
            .filter(|(_, s)| s.look >= FAN_LOOK)
            .map(|(id, _)| *id)
            .collect();
        for id in fans {
            if let Some(s) = self.shown.remove(&id) {
                world.remove_crowd_agent(s.crowd, s.agent);
            }
            self.down.remove(&id);
        }
        let looks: Vec<u32> = self.crowds.range(FAN_LOOK..).map(|(l, _)| *l).collect();
        for look in looks {
            if let Some(c) = self.crowds.remove(&look) {
                world.remove_crowd(c);
            }
            self.sits.remove(&look);
        }
    }

    /// The fan look citizen `id` goes about in, if they are a fan of our
    /// hero and that look is built.
    fn fan_look(&self, id: u64) -> Option<u32> {
        let (seed, mine) = self.fans;
        if mine.fans() <= 0.0 || !fame::is_fan(seed, id, mine) {
            return None;
        }
        let looks: Vec<u32> = self.crowds.range(FAN_LOOK..).map(|(l, _)| *l).collect();
        if looks.is_empty() {
            return None;
        }
        let k = seed.child("fan look").child(id).0 % looks.len() as u64;
        Some(looks[k as usize])
    }

    /// The citizen shown nearest `eye`, where they stand (for the
    /// `HW_VIEW=citizen` close-up).
    pub fn nearest(&self, world: &World, eye: Vec3) -> Option<Place> {
        self.shown
            .values()
            .filter_map(|s| world.crowd_agent_place(s.crowd, s.agent).ok())
            .min_by(|a, b| {
                a.position
                    .distance(eye)
                    .total_cmp(&b.position.distance(eye))
            })
    }

    /// The crowd of `look`, once it is ready (people in cars are agents
    /// of it too, see `riderview`).
    pub fn crowd_of(&self, look: u32) -> Option<CrowdId> {
        self.crowds.get(&look).copied()
    }

    /// Whether look `look` fits in a car seat; `None` until it is ready.
    pub fn sits(&self, look: u32) -> Option<bool> {
        self.sits.get(&look).copied()
    }

    /// How many looks are ready.
    pub fn looks(&self) -> usize {
        self.crowds.len()
    }

    pub fn shown(&self) -> usize {
        self.shown.len()
    }

    /// Seconds citizen `id` is drawn behind the town's clock (after a
    /// knock or a stare), so what goes with them (a pet on its lead) can
    /// keep to the same time.
    pub fn delay_of(&self, id: u64) -> f64 {
        self.delay.get(&id).copied().unwrap_or(0.0)
    }

    /// Where citizen `id`'s right hand is, while they are drawn as a full
    /// character.
    pub fn hand_of(&self, world: &World, id: u64) -> Option<Vec3> {
        let s = self.shown.get(&id)?;
        let body = world.crowd_agent_character(s.crowd, s.agent)?;
        let hand = world.bone_transform(body, "hand_r").ok()?;
        Some(hand.w_axis.truncate())
    }

    /// Where bone `bone` of citizen `id` is, while they are drawn as a
    /// full character.
    pub fn bone_of(&self, world: &World, id: u64, bone: &str) -> Option<Vec3> {
        let s = self.shown.get(&id)?;
        let body = world.crowd_agent_character(s.crowd, s.agent)?;
        let m = world.bone_transform(body, bone).ok()?;
        Some(m.w_axis.truncate())
    }

    /// How many citizens shown this frame stand within `r` of `p` (the
    /// soundscape's crowd).
    pub fn within(&self, p: Vec3, r: f64) -> usize {
        let p = p.as_dvec3();
        self.placed
            .iter()
            .filter(|c| (DVec2::new(c.x - p.x, c.z - p.z)).length() <= r)
            .count()
    }

    /// Takes everyone off the streets (another town comes).
    pub fn clear(&mut self, world: &mut World) {
        self.admirers.clear();
        self.admired_at.clear();
        self.met.clear();
        self.greeted.clear();
        self.placed.clear();
        for (_, s) in std::mem::take(&mut self.shown) {
            world.remove_crowd_agent(s.crowd, s.agent);
        }
        self.near.clear();
        self.delay.clear();
        self.running.clear();
        self.down.clear();
        self.refresh = 0.0;
    }

    /// A finished citizen look becomes a crowd. A look has one crowd for
    /// good: the people at bus stops, in cars and on the streets hold agents
    /// of it by its id, so a look built a second time (asked for again)
    /// keeps the crowd it has. Returns whether a crowd was made.
    pub fn add_look(&mut self, world: &mut World, look: u32, built: &Built) -> EngineResult<bool> {
        if self.crowds.contains_key(&look) {
            return Ok(false);
        }
        let profile = CrowdProfile::new("idle", built.walk.clone())
            .walk_speed(crate::people::WALK_MPS * built.stride)
            .near(NEAR_M, NEAR_MAX / 4)
            .far(SHOW_RADIUS as f32)
            .shadows_within(70.0)
            .far_detail(0.06)
            // Drivers and passengers (see `riderview`).
            .poses(
                [crate::riderview::DRIVE, crate::riderview::RIDE]
                    .into_iter()
                    .chain(crate::people::indoor_poses())
                    // Stopping for a hero they know (see `hw_sim::fame`).
                    .chain(FAME_POSES),
            );
        let id = world.add_crowd(built.model.clone(), profile)?;
        self.crowds.insert(look, id);
        self.sits.insert(look, built.sits);
        Ok(true)
    }

    /// Moves everyone to `time`; `camera` is where they are seen from.
    /// Near trouble (`alarms`) people run off along their way, or back the
    /// way they came, whichever is away from it; a little further off they
    /// stop and stare.
    /// The people indoors near the camera, for the next [`Self::update`]
    /// (from `Citizens::indoors`).
    pub fn set_indoor(&mut self, people: Vec<Indoor>) {
        self.indoor = people;
    }

    pub fn update(
        &mut self,
        world: &mut World,
        citizens: &Citizens,
        alarms: &Alarms,
        camera: DVec2,
        time: f64,
        dt: f64,
    ) -> EngineResult<()> {
        if self.crowds.is_empty() {
            return Ok(());
        }
        // The knocked down lie still; their clock waits until they're up.
        let mut up = Vec::new();
        for (id, e) in &self.down {
            if world.ragdoll_state(*e).is_none() {
                up.push(*id);
            }
        }
        for id in up {
            self.down.remove(&id);
        }
        self.refresh -= dt;
        if self.refresh <= 0.0 {
            self.refresh = 0.5;
            // Robot sweepers are drawn by `sweeperview`.
            self.near = citizens
                .near(camera, SHOW_RADIUS, time, MAX_SHOWN)
                .iter()
                .map(|c| c.id)
                .filter(|id| !citizens.is_sweeper(*id))
                .collect();
        }
        let mut seen = BTreeSet::new();
        self.placed.clear();
        // People indoors are at their places (see `Citizens::indoors`).
        let inside: BTreeMap<u64, Indoor> = std::mem::take(&mut self.indoor)
            .into_iter()
            .map(|i| (i.citizen.id, i))
            .collect();
        for id in self.near.clone().into_iter().chain(inside.keys().copied()) {
            let delay = self.delay.get(&id).copied().unwrap_or(0.0);
            let found = match inside.get(&id) {
                Some(i) => Some((i.citizen, i.act)),
                None => citizens.citizen(id, time - delay).map(|c| {
                    // Waiting on the street: not just standing there.
                    let act = (c.speed < 0.05).then(|| citizens.standing_act(&c, time - delay));
                    (c, act)
                }),
            };
            let Some((mut c, mut act)): Option<(Citizen, Option<Act>)> = found else {
                continue;
            };
            let outdoors = !inside.contains_key(&id);
            // A fan of our hero wears the colours wherever they go (the
            // mole people keep their own looks).
            if outdoors && c.look < hw_sim::citizens::LOOKS {
                if let Some(look) = self.fan_look(id) {
                    c.look = look;
                }
            }
            let mut pose = None;
            if !self.down.contains_key(&id) {
                if let Some(r) = self.react(citizens, alarms, &c, time - delay, dt) {
                    c = r;
                    // Running from trouble, or staring at it.
                    act = None;
                    self.admirers.remove(&id);
                } else if outdoors {
                    // A hero they know: they stop, turn and wave.
                    if let Some((r, p)) = self.admire(citizens, &c, time, dt) {
                        c = r;
                        act = None;
                        pose = Some(p);
                    }
                }
            }
            if outdoors {
                // An admirer has turned to the hero: they stand.
                let along = (pose.is_none() && c.speed > 0.05).then_some(c.facing);
                c.pos = make_way(&self.stars, c.pos, along);
            }
            if !self.crowds.contains_key(&c.look) {
                continue;
            }
            seen.insert(c.id);
            self.placed.push(c.pos);
            if self.down.contains_key(&c.id) {
                *self.delay.entry(c.id).or_insert(0.0) += dt;
                if let Some(s) = self.shown.get(&c.id) {
                    let p = world.crowd_agent_place(s.crowd, s.agent)?;
                    world.set_crowd_agent(s.crowd, s.agent, p, 0.0)?;
                }
                continue;
            }
            let pose = pose.or(act.map(crate::people::pose_of));
            self.put_posed(world, &c, pose)?;
        }
        self.admirers.retain(|id, _| seen.contains(id));
        self.admired_at
            .retain(|id, _| self.admirers.contains_key(id));
        self.met.retain(|_, until| *until > time);
        let gone: Vec<u64> = self
            .shown
            .keys()
            .filter(|id| !seen.contains(id))
            .copied()
            .collect();
        for id in gone {
            if let Some(s) = self.shown.remove(&id) {
                world.remove_crowd_agent(s.crowd, s.agent);
            }
            self.down.remove(&id);
        }
        Ok(())
    }

    /// Shows citizen `c` where it is now. Someone can come back under the
    /// same id with another look (people indoors at a shop or office are a
    /// new visitor every visit, see `Citizens::indoors`): they leave the
    /// old look's crowd and join the new one's, so an agent is never used
    /// with a crowd that does not hold it.
    #[cfg(test)]
    fn put(&mut self, world: &mut World, c: &Citizen, act: Option<Act>) -> EngineResult<()> {
        self.put_posed(world, c, act.map(crate::people::pose_of))
    }

    /// [`Self::put`], held in `pose` (a clip of the crowd's poses).
    fn put_posed(
        &mut self,
        world: &mut World,
        c: &Citizen,
        pose: Option<&'static str>,
    ) -> EngineResult<()> {
        let Some(&crowd) = self.crowds.get(&c.look) else {
            return Ok(());
        };
        let yaw = c.facing.x.atan2(c.facing.y).to_degrees() as f32;
        let place = Place::new(c.pos.x as f32, c.pos.y as f32, c.pos.z as f32).with_yaw_deg(yaw);
        if let Some(s) = self.shown.get_mut(&c.id) {
            if s.look == c.look {
                if s.pose != pose {
                    world.set_crowd_agent_pose(s.crowd, s.agent, pose)?;
                    s.pose = pose;
                }
                return world.set_crowd_agent(s.crowd, s.agent, place, c.speed as f32);
            }
        }
        if let Some(old) = self.shown.remove(&c.id) {
            world.remove_crowd_agent(old.crowd, old.agent);
        }
        let agent = world.add_crowd_agent(crowd, place)?;
        world.set_crowd_agent(crowd, agent, place, c.speed as f32)?;
        world.set_crowd_agent_pose(crowd, agent, pose)?;
        self.shown.insert(
            c.id,
            Shown {
                look: c.look,
                crowd,
                agent,
                pose,
            },
        );
        Ok(())
    }

    /// How citizen `c` (at its own clock `t`) reacts to the nearest
    /// trouble, if any: running (its clock sped up, or run backwards) or
    /// standing to stare. Moves its clock on.
    fn react(
        &mut self,
        citizens: &Citizens,
        alarms: &Alarms,
        c: &Citizen,
        t: f64,
        dt: f64,
    ) -> Option<Citizen> {
        let p = DVec2::new(c.pos.x, c.pos.z);
        let near = alarms
            .active()
            .filter(|a| (c.pos.y - a.at.y).abs() < 30.0)
            .map(|a| (a.flat().distance(p) / a.radius.max(1.0), a))
            .min_by(|x, y| x.0.total_cmp(&y.0));
        let Some((ratio, a)) = near.filter(|n| n.0 < 2.0) else {
            self.running.remove(&c.id);
            return None;
        };
        let away = (p - a.flat()).normalize_or(DVec2::Y);
        let delay = self.delay.entry(c.id).or_insert(0.0);
        if ratio < 1.0 && a.kind.frightens() {
            // Run: along its way if that leads away, else back.
            let rate = *self.running.entry(c.id).or_insert_with(|| {
                let next = citizens
                    .citizen(c.id, t + 1.0)
                    .map_or(p, |n| DVec2::new(n.pos.x, n.pos.z));
                if (next - a.flat()).length() >= (p - a.flat()).length() {
                    RUN
                } else {
                    -RUN
                }
            });
            *delay += dt * (1.0 - rate);
            let mut r = citizens.citizen(c.id, t + dt * rate)?;
            if r.speed > 0.0 {
                r.speed *= rate.abs();
                if rate < 0.0 {
                    r.facing = -r.facing;
                }
            } else {
                // Held up (at a kerb, or one who stands about): turned away.
                r.facing = away;
            }
            return Some(r);
        }
        // Stop and stare.
        *delay += dt;
        Some(Citizen {
            facing: -away,
            speed: 0.0,
            ..*c
        })
    }

    /// A hero the townsfolk know is near citizen `c` (see `hw_sim::fame`):
    /// some stop, turn to the hero and wave, clap or cheer, a few hold out
    /// an autograph book. Their clock waits meanwhile (they go on where
    /// they were). Returns the citizen as they stand and the pose they
    /// hold; `None` for someone who walks on. Nobody stops in the road.
    fn admire(
        &mut self,
        citizens: &Citizens,
        c: &Citizen,
        time: f64,
        dt: f64,
    ) -> Option<(Citizen, &'static str)> {
        let p = DVec2::new(c.pos.x, c.pos.z);
        let flat = |s: &Star| DVec2::new(s.at.x, s.at.z);
        if let Some(a) = self.admirers.get(&c.id).copied() {
            let star = self.stars.iter().find(|s| s.id == a.star).copied();
            let stays = star.filter(|s| {
                time < a.until && flat(s).distance(p) < fame::LOSE && (s.at.y - c.pos.y).abs() < 4.0
            });
            let Some(star) = stays else {
                self.admirers.remove(&c.id);
                self.met.insert(c.id, time + fame::AGAIN);
                return None;
            };
            *self.delay.entry(c.id).or_insert(0.0) += dt;
            self.admired_at.insert(c.id, c.pos);
            let pose = match a.how {
                Greeting::Autograph if a.signed => "cheer",
                Greeting::Autograph => "autograph",
                Greeting::Wave => "wave",
                Greeting::Clap => "clap",
                Greeting::Cheer => "cheer",
            };
            let facing = (flat(&star) - p).normalize_or(c.facing);
            return Some((
                Citizen {
                    facing,
                    speed: 0.0,
                    ..*c
                },
                pose,
            ));
        }
        if self.stars.is_empty() || self.met.contains_key(&c.id) {
            return None;
        }
        let star = self
            .stars
            .iter()
            .filter(|s| {
                s.fame > Fame::Nobody && s.speed < fame::TOO_FAST && (s.at.y - c.pos.y).abs() < 2.5
            })
            .map(|s| (flat(s).distance(p), *s))
            .filter(|(d, _)| *d < fame::NOTICE)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, s)| s)?;
        // Nobody stops in the road.
        if citizens.on_carriageway(p, 0.3) {
            return None;
        }
        // Nor where someone already stands: a step on there is room.
        let taken = self.admirers.keys().any(|o| {
            self.admired_at
                .get(o)
                .is_some_and(|q| DVec2::new(q.x, q.z).distance(p) < ADMIRER_ROOM)
        });
        if taken {
            self.met.insert(c.id, time + 0.5);
            return None;
        }
        let (seed, mine) = self.fans;
        let seed = seed.child(star.id as u64);
        let meeting = (time / fame::AGAIN) as u64;
        let Some(mut how) = fame::greeting(seed, c.id, meeting, star.fame) else {
            // Not this time: they look again at the next meeting.
            self.met.insert(c.id, time + 30.0);
            return None;
        };
        // One autograph hunter at a time per hero.
        let hunted = self
            .admirers
            .values()
            .any(|a| a.star == star.id && a.how == Greeting::Autograph);
        if how == Greeting::Autograph && hunted {
            how = Greeting::Clap;
        }
        let until = time
            + match how {
                Greeting::Autograph => fame::AUTOGRAPH_WAIT,
                _ => fame::stay(seed, c.id, meeting),
            };
        self.admirers.insert(
            c.id,
            Admirer {
                star: star.id,
                how,
                until,
                signed: false,
            },
        );
        self.admired_at.insert(c.id, c.pos);
        self.greeted.push(Greeted {
            citizen: c.id,
            star: star.id,
            at: c.pos,
            how,
            fan: fame::is_fan(self.fans.0, c.id, mine),
            signed: false,
        });
        // From the next frame on they stand and wave.
        None
    }

    /// Knocks over every full-character citizen within `radius` of
    /// `center`, thrown away from it. Returns how many fell.
    pub fn knock_down(&mut self, world: &mut World, center: Vec3, radius: f32) -> usize {
        let mut n = 0;
        for (id, s) in &self.shown {
            let crowd = s.crowd;
            let Some(e) = world.crowd_agent_character(crowd, s.agent) else {
                continue;
            };
            let Ok(p) = world.crowd_agent_place(crowd, s.agent) else {
                continue;
            };
            let to = p.position + Vec3::Y * 0.9 - center;
            let d = to.length();
            if d > radius {
                continue;
            }
            let fall = 1.0 - d / radius;
            let dir = (to.normalize_or_zero() + Vec3::Y * 0.6).normalize_or(Vec3::Y);
            let knock = engine::ragdoll::Knock::new(Vec3::ZERO).velocity(dir * (4.0 + 6.0 * fall));
            if world.knock_down(e, knock).is_ok() {
                self.down.insert(*id, e);
                n += 1;
            }
        }
        n
    }
}

#[cfg(test)]
mod tests {

    /// Nobody is drawn inside a hero: a walker's line through the hero's
    /// spot bends round it without a jump.
    #[test]
    fn people_go_round_a_hero() {
        let star = Star {
            id: 1,
            at: glam::DVec3::new(10.0, 0.0, 5.0),
            speed: 0.0,
            fame: Fame::Nobody,
        };
        let mut last: Option<glam::DVec3> = None;
        for i in 0..400 {
            let x = 8.0 + i as f64 * 0.01;
            let at = glam::DVec3::new(x, 0.0, 5.05);
            let q = make_way(&[star], at, Some(DVec2::X));
            let d = DVec2::new(q.x - 10.0, q.z - 5.0).length();
            assert!(d > HERO_ROOM - 1e-6, "{d} m from the hero at x {x}");
            if let Some(l) = last {
                assert!(l.distance(q) < 0.25, "a jump of {} m", l.distance(q));
            }
            last = Some(q);
        }
        // Someone on another storey is left alone.
        let up = glam::DVec3::new(10.0, 4.0, 5.0);
        assert_eq!(make_way(&[star], up, None), up);
        // Someone standing in the hero is put at arm's length.
        let q = make_way(&[star], glam::DVec3::new(10.2, 0.0, 5.0), None);
        assert!((q.x - 10.0 - HERO_ROOM).abs() < 1e-9 && q.z == 5.0);
    }
    use super::*;
    use crate::people::Who;
    use engine::anim::{AnimatedModel, AnimationClip, JointChannels, Skeleton, SkinMesh};
    use glam::{DVec3, Mat4, Quat};
    use std::sync::Arc;

    /// A one-bone person with the clips a citizen's crowd asks for.
    fn built(look: u32) -> Built {
        let clip = |name: &str| AnimationClip {
            name: name.into(),
            duration: 1.0,
            channels: vec![JointChannels::default()].into(),
        };
        let model = AnimatedModel {
            skeleton: Skeleton {
                joint_names: vec!["root".into()],
                parents: vec![None],
                inverse_bind: vec![Mat4::IDENTITY],
                joint_node_indices: vec![0],
                root_transforms: vec![Mat4::IDENTITY],
            },
            meshes: vec![SkinMesh {
                positions: vec![Vec3::ZERO, Vec3::X, Vec3::Y].into(),
                normals: vec![Vec3::Z; 3].into(),
                colors: vec![glam::Vec4::ONE; 3].into(),
                uvs: vec![[0.0; 2]; 3].into(),
                joints: vec![[0; 4]; 3].into(),
                weights: vec![[1.0, 0.0, 0.0, 0.0]; 3].into(),
                indices: vec![0, 1, 2].into(),
                double_sided: false,
                albedo: None,
                maps: Default::default(),
                morphs: vec![],
                push: Vec::new().into(),
                material: String::new(),
            }],
            clips: [
                "idle",
                "walk",
                crate::riderview::DRIVE,
                crate::riderview::RIDE,
            ]
            .into_iter()
            .chain(crate::people::indoor_poses())
            .chain(FAME_POSES)
            .map(clip)
            .collect(),
            bind_local: vec![(Vec3::ZERO, Quat::IDENTITY, Vec3::ONE)],
            morph_targets: vec![],
            colliders: Vec::new(),
            cloth: None,
        };
        Built {
            who: Who::Citizen(look),
            model: Arc::new(model),
            walk: "walk".into(),
            sits: true,
            stride: 1.0,
            initial_morphs: Vec::new(),
        }
    }

    fn citizen(id: u64, look: u32) -> Citizen {
        Citizen {
            id,
            pos: DVec3::new(id as f64, 0.0, 0.0),
            facing: DVec2::Y,
            speed: 1.0,
            look,
        }
    }

    /// "no crowd agent 0" (0.171): the street acts asked for a citizen look
    /// again, and the second build replaced the look's crowd with an empty
    /// one while the people at bus stops and in cars still held agents of
    /// the first.
    #[test]
    fn a_look_built_twice_keeps_its_crowd_and_its_agents() {
        let mut world = World::new();
        let mut crowd = CrowdView::new();
        assert!(crowd.add_look(&mut world, 3, &built(3)).unwrap());
        let id = crowd.crowd_of(3).unwrap();
        // Someone waiting at a bus stop (busview holds the agent).
        let waiting = world
            .add_crowd_agent(id, Place::new(1.0, 0.0, 0.0))
            .unwrap();
        // The look comes again.
        assert!(!crowd.add_look(&mut world, 3, &built(3)).unwrap());
        assert_eq!(crowd.crowd_of(3), Some(id));
        let again = crowd.crowd_of(3).unwrap();
        world
            .set_crowd_agent(again, waiting, Place::new(2.0, 0.0, 0.0), 1.0)
            .expect("the waiting one is still in its look's crowd");
    }

    /// A shop's visitor comes back under the same id with another look
    /// (`Citizens::indoors`): it moves to the new look's crowd.
    #[test]
    fn a_citizen_whose_look_changes_moves_to_that_looks_crowd() {
        let mut world = World::new();
        let mut crowd = CrowdView::new();
        for look in [1, 2] {
            crowd.add_look(&mut world, look, &built(look)).unwrap();
        }
        let (one, two) = (crowd.crowd_of(1).unwrap(), crowd.crowd_of(2).unwrap());
        // Look 1's crowd has more people than look 2's, so the visitor's
        // agent number does not exist in look 2's crowd.
        crowd.put(&mut world, &citizen(10, 1), None).unwrap();
        crowd.put(&mut world, &citizen(11, 1), None).unwrap();
        crowd
            .put(&mut world, &citizen(11, 2), None)
            .expect("a new look");
        crowd
            .put(&mut world, &citizen(11, 2), Some(Act::Read))
            .expect("and on with it");
        assert_eq!(world.crowd_agent_count(one), 1);
        assert_eq!(world.crowd_agent_count(two), 1);
        crowd.clear(&mut world);
        assert_eq!(world.crowd_agent_count(one), 0);
        assert_eq!(world.crowd_agent_count(two), 0);
    }
}
