//! Destruction as a toy: heroes tear real things out of the street (a
//! parked car, a lamp post, a bench) and throw them; what they throw
//! crashes for real (it breaks walls, props and cars where it lands and
//! hurts every villain under it); a villain knocked into a wall breaks it
//! and flies on through; a post or tree that topples lands on whoever
//! stands in its way. And the town sends the bill: what a hero breaks
//! costs karma, so power needs care.
//!
//! What can be lifted and broken stays a matter of strength: a hero's
//! [`heft`] against a prop's [`crate::props::toughness`], their punch
//! ([`crate::destruction::hero_power`]) against a wall.

use crate::combat::{self, Carried, Fighter, Fights, Rubble};
use crate::destruction;
use crate::physics::PropState;
use crate::powers::Fields;
use crate::props::{self, Fallen};
use crate::tube::flat;
use crate::{
    alarms, combat_event, karma_rate, Hero, LastChange, Motion, Net, Orientation, Progress, Prop,
    Sim, DT, TICK_HZ,
};
use bevy_ecs::prelude::*;
use glam::{DVec2, DVec3, Quat, Vec3};
use hw_core::NetId;
use hw_gen::urban::footprint::Footprint;
use hw_gen::urban::props::PropKind;
use hw_net::protocol::ImpactKind;
use hw_net::{FxKind, PlayerId, ToClient};
use std::collections::BTreeMap;

/// A chunk of street just torn up to throw: if a real street thing stands
/// in the hero's reach, the hero lifts that instead ([`Sim::heave_lifts`]).
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fresh;

/// A street thing a hero tore loose: it is a loose body now, in the shape
/// of what it was.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Heaved {
    pub kind: PropKind,
    /// The kind's place in [`PropKind::all`] (what clients are told).
    pub code: u16,
    pub scale: f32,
    /// The prop it was, in the town.
    pub prop: u64,
    /// The tick it was torn loose.
    pub since: u64,
    /// How much higher than a crate it rides over the hero's head (m).
    pub raise: f64,
}

/// Something a hero threw, on its way: the first thing it runs into takes
/// the crash ([`Sim::heave_crashes`]).
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Hurled {
    /// The thrower's player (who the town bills).
    pub by: Option<PlayerId>,
    pub hero: NetId,
    pub level: u8,
    /// What the throw does to the one it was aimed at.
    pub damage: f32,
    /// Who it was aimed at: the throw itself hits them, the crash the rest.
    pub target: Option<NetId>,
    /// After this tick it is just a thing lying about.
    pub until: u64,
    /// Its velocity after the last tick.
    pub vel: DVec3,
}

/// A thrown thing is dangerous this long (s).
pub const FLIGHT_SECONDS: f64 = 4.0;
/// A thrown thing whose velocity is this far (m/s) from where free fall
/// would have it after a tick ran into something. (Physics takes a few
/// ticks to stop a body, so the first touch is a small change.)
const JOLT: f64 = 1.0;
/// A thing that broke through a wall keeps this share of its speed.
const THROUGH: f64 = 0.55;
/// Most torn-loose things lying about at once: the oldest goes first.
pub const LOOSE_LIMIT: usize = 16;
/// A torn-loose thing nobody is this near (m) is cleared away.
pub const LOOSE_SIGHT: f64 = 160.0;
/// What a toppling post does to whoever is under it, at level 1.
pub const TOPPLE_DAMAGE: f32 = 40.0;
/// A falling water tower hits this many times as hard as a post.
pub const TOWER_WEIGHT: f32 = 4.0;
/// A toppling post catches those this near its line (m).
const TOPPLE_REACH: f64 = 1.3;

/// A blow at the city a hero is to blame for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CityBlow {
    pub at: DVec3,
    /// The way it went (props fall along it).
    pub dir: DVec3,
    pub radius: f32,
    pub power: f32,
    pub by: Option<PlayerId>,
    /// A villain that was knocked into the wall here: if the wall gives
    /// way it flies on at this velocity.
    pub through: Option<(NetId, DVec3)>,
}

impl CityBlow {
    /// A blast straight down at `at`.
    pub fn of(at: DVec3, radius: f32, power: f32, by: Option<PlayerId>) -> Self {
        Self {
            at,
            dir: DVec3::NEG_Y,
            radius,
            power,
            by,
            through: None,
        }
    }
}

/// Something came down among the villains: everyone within `radius` of
/// the line from `at` to `to` is hit by hero `from`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crash {
    pub from: NetId,
    pub at: DVec3,
    pub to: DVec3,
    pub radius: f64,
    pub damage: f32,
    pub skip: Option<NetId>,
}

impl Crash {
    /// The point of its line nearest `p`.
    pub fn nearest(&self, p: DVec3) -> DVec3 {
        let d = self.to - self.at;
        let l = d.length_squared();
        if l < 1e-9 {
            return self.at;
        }
        self.at + d * ((p - self.at).dot(d) / l).clamp(0.0, 1.0)
    }
}

/// How a thrown thing crashes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Weight {
    /// Half its size as a box (x, y, z; its foot is at the bottom).
    pub half: Vec3,
    /// Villains within this of the crash are hit (m).
    pub splash: f64,
    /// Its share of the throw's damage for them.
    pub hurt: f32,
    /// How hard it hits the city, as a share of the thrower's punch.
    pub smash: f32,
}

/// A crate, and a chunk of street.
pub const CRATE: Weight = Weight {
    half: Vec3::splat(crate::physics::CRATE_HALF as f32),
    splash: 2.0,
    hurt: 0.5,
    smash: 0.6,
};
pub const RUBBLE: Weight = Weight {
    splash: 2.5,
    hurt: 0.6,
    smash: 0.9,
    ..CRATE
};

/// How a street prop of `kind` (at `scale`) crashes when thrown: its size
/// is what stops a body where it stands ([`hw_gen::urban::props::Prop::footprints`]),
/// its weight goes by how hard it is to break.
pub fn weight(kind: PropKind, scale: f64) -> Weight {
    let p = hw_gen::urban::props::Prop {
        kind,
        pos: DVec2::ZERO,
        y: 0.0,
        dir: DVec2::Y,
        scale,
    };
    let (mut hx, mut hz, mut top) = (0.0f64, 0.0f64, 0.0f64);
    for f in p.footprints() {
        let (x, z) = match f {
            Footprint::Disc { at, r, .. } => (at.x.abs() + r, at.y.abs() + r),
            Footprint::Box { at, half, .. } => (at.x.abs() + half.x, at.y.abs() + half.y),
        };
        hx = hx.max(x);
        hz = hz.max(z);
        top = top.max(f.span().1);
    }
    if top <= 0.0 {
        // Soft things (shrubs) stop nobody: sized as they are hit.
        let (r, h) = props::trunk(kind);
        (hx, hz, top) = (r * scale, r * scale, h * scale);
    }
    let half = Vec3::new(hx as f32, (top * 0.5) as f32, hz as f32).max(Vec3::splat(0.1));
    let tough = props::toughness(kind).map_or(100.0, |t| t.0);
    let (splash, hurt, smash) = if tough >= 800.0 {
        (5.0, 1.4, 2.2)
    } else if tough >= 300.0 {
        (4.0, 1.0, 1.5)
    } else if tough >= 120.0 {
        (3.0, 0.8, 0.9)
    } else {
        (2.0, 0.5, 0.5)
    };
    Weight {
        half,
        splash,
        hurt,
        smash,
    }
}

/// How tough a thing a hero of `level` can tear loose with a lifting power
/// of `fields` (against [`crate::props::toughness`]): a level 1 hero lifts
/// bins, benches, lamp posts and phone booths; a parked car takes level 2,
/// a tree level 3, a bollard level 7, a bronze statue level 8. A power that
/// hurls cars (more damage, or one that wrecks the street) lifts half as
/// much again.
pub fn heft(level: u8, fields: &Fields) -> f32 {
    let strong = fields.damage > 60.0 || fields.wreck > 0.0;
    destruction::hero_power(level).punch * if strong { 0.9 } else { 0.6 }
}

/// How street prop `kind` rides over the hero who holds it: how far its
/// middle is raised over [`combat::CARRY_HEIGHT`] (less than nothing for a
/// thin post), and how it is turned ([`held`]).
pub fn held_over(kind: PropKind, scale: f64) -> (f64, [f32; 4]) {
    let w = weight(kind, scale);
    let rot = held(kind, &w);
    // Its box as it is held: lying level, its thickness is up.
    let up = if rot == hw_net::protocol::NO_ROTATION {
        w.half.y
    } else {
        w.half.z
    };
    // Its underside rests on the raised hands ([`HANDS_UP`]); a car is
    // held by its floor, which is higher than its wheels.
    let sag = match kind {
        PropKind::Car(..) => 0.24,
        _ => 0.0,
    };
    (HANDS_UP + up as f64 - sag - combat::CARRY_HEIGHT, rot)
}

/// How high over the feet a hero's hands are, both arms up (m): where the
/// underside of a held thing rides (the client's "heave" clips reach it).
pub const HANDS_UP: f64 = 2.1;

/// How a lifted thing is held: long things (posts) lie level, the rest
/// stays upright. A tree is held upright by its trunk, like a club: lying
/// level, its crown would drag on the ground. (x, y, z, w)
fn held(kind: PropKind, w: &Weight) -> [f32; 4] {
    let tree = matches!(kind, PropKind::Tree(..) | PropKind::Bloom(..));
    if !tree && w.half.y > 1.2 * w.half.x.max(w.half.z) {
        Quat::from_rotation_x(std::f32::consts::FRAC_PI_2).to_array()
    } else {
        hw_net::protocol::NO_ROTATION
    }
}

/// What clients are told of a heaved thing ([`hw_net::EntityKind::Heaved`]'s
/// mount): its kind's code and its scale in sixteenths.
pub fn mount_of(h: &Heaved) -> (NetId, u8) {
    (
        NetId(h.code as u32),
        (h.scale * 16.0).round().clamp(1.0, 255.0) as u8,
    )
}

/// The kind and scale a heaved thing's mount stands for (`kinds`:
/// [`PropKind::all`]).
pub fn of_mount(kinds: &[PropKind], mount: (NetId, u8)) -> Option<(PropKind, f64)> {
    Some((*kinds.get(mount.0 .0 as usize)?, mount.1 as f64 / 16.0))
}

/// The town's bills: what each player broke and has not paid for yet.
///
/// A bill is made out once a player has broken nothing new for
/// [`BILL_QUIET`] seconds, so one fight's damage is one bill. The first
/// [`BILL_FREE`] credits of it are on the house (a window or two, a lamp
/// post: the same allowance as the careful-hero bonus); the rest costs
/// [`BILL_PER_1000`] karma per 1 000 credits, at most [`BILL_MOST`] a bill.
/// Karma is taken from what the hero has not spent; the level never drops.
/// What they cannot pay is owed and taken from what they earn next.
#[derive(Default)]
pub struct Bills {
    /// Per player: the tally already billed, the tally last seen, and the
    /// tick it last grew.
    seen: BTreeMap<PlayerId, (f64, f64, u64)>,
    /// Karma owed.
    pub owed: BTreeMap<PlayerId, u32>,
}

pub const BILL_QUIET: f64 = 6.0;
pub const BILL_FREE: f64 = 2_000.0;
pub const BILL_PER_1000: f64 = 0.7;
pub const BILL_MOST: u32 = 120;

/// The karma a bill of `credits` costs at the game's karma `rate`.
pub fn bill_karma(credits: f64, rate: f32) -> u32 {
    let karma = ((credits - BILL_FREE).max(0.0) / 1000.0 * BILL_PER_1000).round() as u32;
    karma_rate::scale(karma.min(BILL_MOST), rate)
}

impl Bills {
    /// The bills due at `tick`, from every player's collateral `tally`:
    /// (player, credits).
    pub fn due(&mut self, tally: &BTreeMap<PlayerId, f64>, tick: u64) -> Vec<(PlayerId, f64)> {
        let quiet = (BILL_QUIET * TICK_HZ as f64) as u64;
        let mut out = Vec::new();
        for (&p, &now) in tally {
            let s = self.seen.entry(p).or_insert((0.0, 0.0, tick));
            if now > s.1 {
                s.1 = now;
                s.2 = tick;
            } else if now > s.0 && tick >= s.2 + quiet {
                out.push((p, now - s.0));
                s.0 = now;
            }
        }
        out
    }

    /// Forgets a player who left.
    pub fn forget(&mut self, p: PlayerId) {
        self.seen.remove(&p);
        self.owed.remove(&p);
    }
}

/// Where a hero stands beside prop `p` (its feet), and the way from there
/// to the nearest house wall 5 to 14 m off at the height a thrown thing
/// flies, if there is one: a spot to throw `p` at a house from (tests and
/// screenshots).
pub fn throwing_spot(
    solids: &crate::collision::Obstacles,
    p: &hw_gen::urban::props::Prop,
) -> Option<(DVec3, DVec3)> {
    let side = DVec2::new(p.dir.y, -p.dir.x);
    let at = p.pos + side * 2.2;
    let feet = DVec3::new(at.x, p.y, at.y);
    let from = feet + DVec3::Y * combat::CARRY_HEIGHT;
    (0..32)
        .map(|k| {
            let a = k as f64 / 32.0 * std::f64::consts::TAU;
            DVec3::new(a.cos(), 0.0, a.sin())
        })
        .filter_map(|d| {
            let hit = destruction::raycast(solids, from, d, 14.0)?;
            let far = hit.distance(from);
            let house = !solids.buildings_near(flat(hit + d * 0.5), 0.5).is_empty();
            (house && far > 5.0).then_some((d, far))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(d, _)| (feet, d))
}

impl Sim {
    /// Heroes who just tore up the street to throw: where a real street
    /// thing stands in reach that they are strong enough for, they lift
    /// that instead. It is gone from where it stood, and it is on their
    /// bill.
    pub(crate) fn heave_lifts(&mut self) {
        let fresh: Vec<(Entity, NetId)> = self
            .world
            .query_filtered::<(Entity, &Carried), With<Fresh>>()
            .iter(&self.world)
            .map(|(e, c)| (e, c.0))
            .collect();
        for (e, hero) in fresh {
            self.world.entity_mut(e).remove::<Fresh>();
            let Some((at, owner, heft)) = self
                .world
                .query::<(&Net, &Motion, &Fighter, Option<&Hero>)>()
                .iter(&self.world)
                .find(|(n, ..)| n.0 == hero)
                .map(|(_, m, f, h)| {
                    (
                        m.0.pos,
                        h.map(|h| h.owner),
                        heft(f.level, &f.kit.fields(f.lifted_with)),
                    )
                })
            else {
                continue;
            };
            let near = self
                .street
                .liftable_near(flat(at), combat::LIFT_REACH, heft);
            // Only what stands about where the hero does (not a lamp on
            // the street from a balcony).
            let Some(&(i, _)) = near.iter().find(|(_, p)| (p.y - at.y).abs() < 2.5) else {
                continue;
            };
            self.tear_loose(e, i, owner);
        }
    }

    /// The chunk of street `e` a hero holds becomes street prop `i`, torn
    /// loose: gone from where it stood, and on `owner`'s bill. False if
    /// the prop cannot be taken.
    fn tear_loose(&mut self, e: Entity, i: u64, owner: Option<PlayerId>) -> bool {
        let tick = self.tick;
        let Some((p, cost)) = self.street.take(i, tick) else {
            return false;
        };
        props::charge(&mut self.damage.collateral, owner, cost);
        let (raise, rot) = held_over(p.kind, p.scale);
        let code = PropKind::all().binary_search(&p.kind).unwrap_or(0) as u16;
        let mut em = self.world.entity_mut(e);
        em.remove::<Rubble>();
        em.insert((
            Heaved {
                kind: p.kind,
                code,
                scale: p.scale as f32,
                prop: i,
                since: tick,
                raise,
            },
            Orientation(rot),
            LastChange(tick),
        ));
        true
    }

    /// For screenshots and trying things out (`HW_HEAVE`): the hero of
    /// `player` goes to the nearest street prop `want` picks within 2.5 km
    /// that stands before a house ([`throwing_spot`]), lifts it whatever
    /// their strength, and holds it until [`Sim::demo_throw`]. Returns
    /// what they lifted and the way to the house.
    pub fn demo_lift(
        &mut self,
        player: PlayerId,
        want: impl Fn(PropKind) -> bool,
    ) -> Option<(PropKind, DVec3)> {
        let tick = self.tick;
        let (hero, at) = self
            .world
            .query::<(&Net, &Hero, &Motion)>()
            .iter(&self.world)
            .find(|(_, h, _)| h.owner == player)
            .map(|(n, _, m)| (n.0, m.0.pos))?;
        let solids = self.solids();
        let (i, p, at, aim) = self
            .street
            .liftable_near(flat(at), 2500.0, f32::MAX)
            .into_iter()
            .filter(|(_, p)| want(p.kind))
            .find_map(|(i, p)| {
                let (feet, aim) = throwing_spot(&solids, &p)?;
                Some((i, p, feet, aim))
            })?;
        self.set_body(
            hero,
            crate::collision::Body {
                pos: at,
                vel: DVec3::ZERO,
                grounded: true,
            },
        );
        let id = self.world.resource_mut::<crate::Ids>().0.allocate();
        let e = self
            .world
            .spawn((
                Net(id),
                Motion(crate::collision::Body {
                    pos: at + DVec3::Y * combat::CARRY_HEIGHT,
                    vel: DVec3::ZERO,
                    grounded: false,
                }),
                Orientation(hw_net::protocol::NO_ROTATION),
                Prop,
                Rubble { gone_at: None },
                Carried(hero),
                LastChange(tick),
            ))
            .id();
        if !self.tear_loose(e, i, Some(player)) {
            self.world.despawn(e);
            return None;
        }
        for (n, mut f) in self
            .world
            .query::<(&Net, &mut Fighter)>()
            .iter_mut(&mut self.world)
        {
            if n.0 == hero {
                f.carrying = Some(id);
                f.carry_until = u64::MAX;
            }
        }
        Some((p.kind, aim))
    }

    /// For screenshots (`HW_FELL`): the water tower nearest `eye` (within
    /// 600 m) is knocked off its legs, falling across the view from there.
    /// True if one fell.
    pub fn demo_fell(&mut self, eye: DVec3) -> bool {
        let towers = self.street.whole_near(flat(eye), 600.0);
        let Some(p) = towers
            .into_iter()
            .find(|(_, p)| p.kind == PropKind::WaterTower)
            .map(|(_, p)| p)
        else {
            return false;
        };
        let foot = DVec3::new(p.pos.x, p.y + 1.0, p.pos.y);
        let side = (foot - eye).cross(DVec3::Y).normalize_or(DVec3::X);
        let blow = CityBlow {
            at: foot - side * 2.0,
            dir: side,
            radius: 3.0,
            power: 5_000.0,
            by: None,
            through: None,
        };
        self.city_blow(&blow, None);
        true
    }

    /// The hero of `player` throws what [`Sim::demo_lift`] gave them along
    /// `aim` (flat), as a hero of `level` would.
    pub fn demo_throw(&mut self, player: PlayerId, aim: DVec3, level: u8) -> bool {
        let tick = self.tick;
        let Some((hero, carried)) = self
            .world
            .query::<(&Net, &Hero, &Fighter)>()
            .iter(&self.world)
            .find(|(_, h, _)| h.owner == player)
            .and_then(|(n, _, f)| Some((n.0, f.carrying?)))
        else {
            return false;
        };
        let aim = DVec3::new(aim.x, 0.0, aim.z).normalize_or(DVec3::X);
        let vel = aim * combat::THROW_SPEED + DVec3::Y * 2.0;
        let found = self
            .world
            .query::<(Entity, &Net)>()
            .iter(&self.world)
            .find(|(_, n)| n.0 == carried)
            .map(|(e, _)| e);
        let Some(e) = found else {
            return false;
        };
        let mut em = self.world.entity_mut(e);
        em.remove::<Carried>();
        if let Some(mut m) = em.get_mut::<Motion>() {
            m.0.vel = vel;
        }
        em.insert(Hurled {
            by: Some(player),
            hero,
            level,
            damage: 60.0 * combat::level_scale(level),
            target: None,
            until: tick + combat::ticks(FLIGHT_SECONDS),
            vel,
        });
        for (n, mut f) in self
            .world
            .query::<(&Net, &mut Fighter)>()
            .iter_mut(&mut self.world)
        {
            if n.0 == hero {
                f.carrying = None;
            }
        }
        true
    }

    /// Breaks the city at `b` and bills who did it. Returns how many
    /// building elements broke.
    pub(crate) fn city_blow(&mut self, b: &CityBlow, hero: Option<(NetId, u8)>) -> usize {
        let tick = self.tick;
        let (props, spent) = self.street.hit(b.at, b.dir, b.radius, b.power, tick);
        props::charge(&mut self.damage.collateral, b.by, spent);
        let (cars, spent) = self.wrecks.hit(b.at, b.dir, b.radius, b.power, tick);
        props::charge(&mut self.damage.collateral, b.by, spent);
        let hit = self.hit_buildings(b.at, b.radius, b.power, b.by);
        self.alarm_for_damage(b.at, hit.broken + props + cars, !hit.collapsed.is_empty());
        if hit.broken + props + cars > 0 {
            self.damage.tell(ToClient::Impact {
                at: b.at.as_vec3().to_array(),
                dir: b.dir.as_vec3().to_array(),
                kind: ImpactKind::Blast,
                broke: true,
            });
        }
        self.fallen_crush(hero);
        hit.broken
    }

    /// Posts and trees toppled just now come down on whoever stands in
    /// their way: `hero` (and their level) felled them. With no hero to
    /// blame they hurt nobody.
    pub(crate) fn fallen_crush(&mut self, hero: Option<(NetId, u8)>) {
        let fallen: Vec<Fallen> = self.street.take_fallen();
        let Some((from, level)) = hero else {
            return;
        };
        let mut fights = self.world.resource_mut::<Fights>();
        for f in fallen {
            let w = weight(f.kind, 1.0);
            let along = DVec3::new(f.along.x, 0.0, f.along.y);
            // A water tower comes down with its tank: as wide as that,
            // and far heavier than a post.
            let (radius, heavy) = match f.kind {
                PropKind::WaterTower => (hw_gen::urban::props::WATER_TOWER.3, TOWER_WEIGHT),
                _ => (TOPPLE_REACH, 1.0),
            };
            fights.crashes.push(Crash {
                from,
                at: f.foot + DVec3::Y * 0.8,
                to: f.foot + along * f.length + DVec3::Y * 0.8,
                radius,
                damage: TOPPLE_DAMAGE * combat::level_scale(level) * w.hurt.max(0.8) * heavy,
                skip: None,
            });
        }
    }

    /// The hero of `player`: its id and level.
    pub(crate) fn blamed(&mut self, player: Option<PlayerId>) -> Option<(NetId, u8)> {
        let player = player?;
        self.world
            .query::<(&Net, &Hero, &Fighter)>()
            .iter(&self.world)
            .find(|(_, h, _)| h.owner == player)
            .map(|(n, _, f)| (n.0, f.level))
    }

    /// Blows at the city that heroes are to blame for this tick: powers
    /// that wreck the street, villains knocked into walls.
    pub(crate) fn heroes_break_the_city(&mut self) {
        let blows = std::mem::take(&mut self.world.resource_mut::<Fights>().hero_city);
        for b in blows {
            let hero = self.blamed(b.by);
            let broke = self.city_blow(&b, hero);
            if let (Some(through), true) = (b.through, broke > 0) {
                self.world.resource_mut::<Fights>().through.push(through);
            }
        }
    }

    /// Thrown things in the air: the first thing one runs into takes the
    /// crash. Walls, props and cars there break (as far as the thrower's
    /// strength and the thing's weight go), every villain near is hit, and
    /// a thing that broke a wall flies on through the hole. Runs right
    /// after the physics step.
    pub(crate) fn heave_crashes(&mut self) {
        let tick = self.tick;
        let flying: Vec<_> = self
            .world
            .query_filtered::<(
                Entity,
                &Net,
                &Hurled,
                &Motion,
                &Orientation,
                Option<&Heaved>,
                Has<Rubble>,
            ), With<Prop>>()
            .iter(&self.world)
            .map(|(e, n, h, m, o, hv, r)| (e, n.0, *h, *m, o.0, hv.copied(), r))
            .collect();
        for (e, id, mut h, m, rot, heaved, rubble) in flying {
            let now = m.0.vel;
            let expected = h.vel - DVec3::Y * 9.81 * DT;
            let jolted = (now - expected).length() > JOLT;
            if !self.physics.is_awake(id) || !jolted {
                if tick >= h.until {
                    self.world.entity_mut(e).remove::<Hurled>();
                } else {
                    h.vel = now;
                    self.world.entity_mut(e).insert(h);
                }
                continue;
            }
            self.world.entity_mut(e).remove::<Hurled>();
            let w = match (heaved, rubble) {
                (Some(hv), _) => weight(hv.kind, hv.scale as f64),
                (None, true) => RUBBLE,
                (None, false) => CRATE,
            };
            let speed = h.vel.length();
            let dir = h.vel.normalize_or(DVec3::NEG_Y);
            let fast = (speed / combat::THROW_SPEED).clamp(0.5, 1.3) as f32;
            let blow = CityBlow {
                at: m.0.pos + dir * 0.6,
                dir,
                radius: (w.splash * 0.6) as f32,
                power: destruction::hero_power(h.level).punch * w.smash * fast,
                by: h.by,
                through: None,
            };
            let broke = self.city_blow(&blow, Some((h.hero, h.level)));
            self.alarms
                .raise_or_refresh(alarms::AlarmKind::Explosion, m.0.pos, tick, TICK_HZ);
            self.world.resource_mut::<Fights>().crashes.push(Crash {
                from: h.hero,
                at: m.0.pos,
                to: m.0.pos,
                radius: w.splash,
                damage: h.damage * w.hurt,
                skip: h.target,
            });
            if broke > 0 {
                // The wall gave way: on through the hole.
                let vel = h.vel * THROUGH;
                self.physics.add_box(
                    id,
                    PropState {
                        pos: m.0.pos,
                        rot,
                        vel: vel.as_vec3().to_array(),
                    },
                    w.half,
                );
                if let Some(mut mo) = self.world.entity_mut(e).get_mut::<Motion>() {
                    mo.0.vel = vel;
                }
            }
        }
    }

    /// Torn-loose things are cleared away once nobody is near, when the
    /// town has put the prop back where it stood, or when too many lie
    /// about (the oldest first). Once a second.
    pub(crate) fn heave_sweep(&mut self, heroes: &[DVec3]) {
        let mut loose: Vec<(Entity, NetId, Heaved, DVec3)> = self
            .world
            .query_filtered::<(Entity, &Net, &Heaved, &Motion), Without<Carried>>()
            .iter(&self.world)
            .map(|(e, n, h, m)| (e, n.0, *h, m.0.pos))
            .collect();
        loose.sort_by_key(|l| (l.2.since, l.1));
        let over = loose.len().saturating_sub(LOOSE_LIMIT);
        for (k, (e, id, h, at)) in loose.into_iter().enumerate() {
            let seen = heroes.iter().any(|p| p.distance(at) < LOOSE_SIGHT);
            let back = !self.street.broken.contains_key(&h.prop);
            if k < over || !seen || back {
                self.physics.remove_prop(id);
                self.world.despawn(e);
            }
        }
    }

    /// The town bills heroes for what they broke (see [`Bills`]), and
    /// takes what is owed from karma earned since.
    pub(crate) fn send_bills(&mut self) {
        let tick = self.tick;
        let due = self.bills.due(&self.damage.collateral, tick);
        let rate = self.karma_rate;
        let mut fx = Vec::new();
        for (player, credits) in due {
            let cost = bill_karma(credits, rate);
            if cost == 0 {
                continue;
            }
            let Some((id, mut p, m)) = self
                .world
                .query::<(&Net, &Hero, &mut Progress, &Motion)>()
                .iter_mut(&mut self.world)
                .find(|(_, h, ..)| h.owner == player)
                .map(|(n, _, p, m)| (n.0, p, m.0.pos))
            else {
                continue;
            };
            let paid = cost.min(p.sheet.karma);
            p.sheet.karma -= paid;
            p.changed = true;
            let rest = cost - paid;
            if rest > 0 {
                *self.bills.owed.entry(player).or_default() += rest;
            }
            let mut e = combat_event(tick, FxKind::Bill, id, m + DVec3::Y * 1.2);
            e.amount = paid.min(u16::MAX as u32) as u16;
            e.theme = (credits / 1000.0).round().clamp(1.0, 255.0) as u8;
            e.knock = rest > 0;
            fx.push(e);
        }
        // Old debts, from what was earned since.
        if !self.bills.owed.is_empty() {
            for (n, h, mut p, m) in self
                .world
                .query::<(&Net, &Hero, &mut Progress, &Motion)>()
                .iter_mut(&mut self.world)
            {
                let Some(owed) = self.bills.owed.get_mut(&h.owner) else {
                    continue;
                };
                let paid = (*owed).min(p.sheet.karma);
                if paid == 0 {
                    continue;
                }
                p.sheet.karma -= paid;
                p.changed = true;
                *owed -= paid;
                let mut e = combat_event(tick, FxKind::Bill, n.0, m.0.pos + DVec3::Y * 1.2);
                e.amount = paid.min(u16::MAX as u32) as u16;
                e.knock = *owed > 0;
                fx.push(e);
            }
            self.bills.owed.retain(|_, o| *o > 0);
        }
        self.world.resource_mut::<Fights>().events.extend(fx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_fights_damage_is_one_bill_after_the_dust_settles() {
        let mut bills = Bills::default();
        let p = PlayerId(1);
        let mut tally = BTreeMap::new();
        tally.insert(p, 5_000.0);
        assert!(bills.due(&tally, 0).is_empty());
        tally.insert(p, 12_000.0);
        assert!(bills.due(&tally, 100).is_empty());
        // Not quiet for long enough yet.
        assert!(bills.due(&tally, 200).is_empty());
        let quiet = (BILL_QUIET * TICK_HZ as f64) as u64;
        assert_eq!(bills.due(&tally, 100 + quiet), vec![(p, 12_000.0)]);
        // Paid for: nothing more until something else breaks.
        assert!(bills.due(&tally, 100 + 3 * quiet).is_empty());
        tally.insert(p, 13_000.0);
        assert!(bills.due(&tally, 100 + 4 * quiet).is_empty());
        assert_eq!(bills.due(&tally, 100 + 5 * quiet), vec![(p, 1_000.0)]);
    }

    #[test]
    fn a_window_is_on_the_house_and_a_car_is_not() {
        assert_eq!(bill_karma(900.0, 1.0), 0);
        assert_eq!(bill_karma(BILL_FREE, 1.0), 0);
        assert_eq!(bill_karma(12_000.0, 1.0), 7);
        assert_eq!(bill_karma(5_000_000.0, 1.0), BILL_MOST);
    }

    #[test]
    fn strength_decides_what_a_hero_lifts() {
        let plain = Fields {
            damage: 60.0,
            ..Fields::NONE
        };
        let car = props::toughness(
            PropKind::all()
                .into_iter()
                .find(|k| matches!(k, PropKind::Car(..)))
                .unwrap(),
        )
        .unwrap()
        .0;
        let lamp = props::toughness(
            PropKind::all()
                .into_iter()
                .find(|k| matches!(k, PropKind::Lamp(_)))
                .unwrap(),
        )
        .unwrap()
        .0;
        assert!(heft(1, &plain) >= lamp);
        assert!(heft(1, &plain) < car);
        assert!(heft(2, &plain) >= car);
        let slam = Fields {
            damage: 90.0,
            ..plain
        };
        assert!(heft(1, &slam) >= car);
    }

    #[test]
    fn a_car_is_a_long_low_box_and_a_lamp_a_tall_thin_one() {
        let car = PropKind::all()
            .into_iter()
            .find(|k| matches!(k, PropKind::Car(..)))
            .unwrap();
        let w = weight(car, 1.0);
        assert!(
            w.half.z > w.half.x && w.half.x > w.half.y * 0.8,
            "{:?}",
            w.half
        );
        let lamp = PropKind::all()
            .into_iter()
            .find(|k| matches!(k, PropKind::Lamp(_)))
            .unwrap();
        let l = weight(lamp, 1.0);
        assert!(l.half.y > 2.0 && l.half.x < 0.3);
        assert_ne!(held(lamp, &l), hw_net::protocol::NO_ROTATION);
        assert_eq!(held(car, &w), hw_net::protocol::NO_ROTATION);
        assert!(w.smash > l.smash);
    }
}
