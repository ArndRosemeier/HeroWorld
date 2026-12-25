//! Power combos: what one blow sets up, another sets off.
//!
//! Two kinds, both decided here on the server and told to clients as
//! [`FxKind::Combo`] events:
//!
//! - A **reaction** needs two heroes. Every blow leaves the hero's element
//!   clinging to the villain for [`CLING_SECONDS`]; a blow from a hero of
//!   another element sets the pair's reaction off ([`Combo::of`]: fifteen
//!   pairs, fifteen reactions). A hero has one element for good, so this
//!   is what teams (and Herobots) are for.
//! - A **surge** is a hero's own. Landing three different powers with no
//!   more than [`CHAIN_GAP`] seconds between them makes the third carry
//!   the hero's element at full strength ([`Combo::surge`]).
//!
//! A villain cannot be reacted on again for [`REACTION_REST`] seconds, and
//! a hero surges at most every [`SURGE_REST`], so neither replaces the
//! powers: they reward mixing them. Everything is sized by the blow that
//! set it off (see [`base`]), so combos grow with the heroes.

use crate::combat::{
    burn, event, freezable, hinder, hittable, level_scale, sticks, strike, ticks, Actor, Hinder,
};
use crate::powers::Element;
use glam::{DVec2, DVec3};
use hw_core::NetId;
use hw_net::{Fx, FxKind, PowerId};

/// Seconds a hero's element clings to a villain after a blow.
pub const CLING_SECONDS: f64 = 6.0;
/// Seconds after a reaction before the same villain can react again.
pub const REACTION_REST: f64 = 4.0;
/// Different powers in a row for a surge.
pub const CHAIN_POWERS: usize = 3;
/// A chain breaks when no power of the hero lands for this many seconds.
pub const CHAIN_GAP: f64 = 5.0;
/// Seconds between a hero's surges.
pub const SURGE_REST: f64 = 6.0;
/// A combo is sized by the blow that set it off, but by no less than this
/// (times the hero's level scale): a hold that hardly hurts still sets
/// off a real reaction.
pub const LEAST_BLOW: f32 = 15.0;

/// Reach of the reactions that go off round the villain (m).
pub const BURST_REACH: f64 = 5.0;
/// Reach of the reactions that leap or pull (m).
pub const LEAP_REACH: f64 = 8.0;

// The reactions, each as a share of the blow or in seconds (control
// seconds shrink on lieutenants and bosses like every power's).
pub const STEAM_DAMAGE: f32 = 0.6;
pub const STEAM_SLOW: (f32, f64) = (0.3, 4.0);
pub const FIREBALL_DAMAGE: f32 = 0.8;
pub const HELLFIRE_BURN: f32 = 1.5;
pub const PLASMA_DAMAGE: f32 = 1.0;
pub const PANIC_SECONDS: f64 = 4.0;
pub const PANIC_BURN: f32 = 0.3;
pub const FLASH_FREEZE_SECONDS: f64 = 3.0;
/// What a villain too big to freeze gets instead: slowed this much, this
/// long.
pub const TOO_BIG_TO_FREEZE: (f32, f64) = (0.5, 5.0);
pub const FROSTBITE: (f32, f64) = (0.3, 6.0);
pub const SUPERCONDUCT_DAMAGE: f32 = 0.5;
pub const SUPERCONDUCT_LEAPS: usize = 4;
pub const BRAIN_FREEZE_SECONDS: f64 = 4.0;
pub const IMPLOSION_DAMAGE: f32 = 0.4;
pub const OVERLOAD_DAMAGE: f32 = 0.5;
pub const OVERLOAD_SECONDS: f64 = 5.0;
pub const MIND_QUAKE_SECONDS: f64 = 3.0;
pub const SOUL_ARC_HEAL: f32 = 0.6;
pub const DREAD: (f32, f64) = (0.2, 3.0);
pub const BRAINSTORM_ENERGY: f32 = 30.0;

// The surges.
pub const BLAZE_BURN: f32 = 0.8;
pub const DEEP_FREEZE_SECONDS: f64 = 2.0;
pub const SHOCKBURST_DAMAGE: f32 = 0.3;
pub const LEECH_HEAL: f32 = 0.5;
pub const ARC_STORM_DAMAGE: f32 = 0.3;
pub const ARC_STORM_LEAPS: usize = 3;
pub const DAZE_SECONDS: f64 = 3.0;

/// A combo. The number is its code on the wire ([`Fx::element`] of a
/// [`FxKind::Combo`] event).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Combo {
    SteamBurst = 1,
    Fireball = 2,
    Hellfire = 3,
    Plasma = 4,
    Panic = 5,
    FlashFreeze = 6,
    Frostbite = 7,
    Superconduct = 8,
    BrainFreeze = 9,
    Implosion = 10,
    Overload = 11,
    MindQuake = 12,
    SoulArc = 13,
    Dread = 14,
    Brainstorm = 15,
    Blaze = 17,
    DeepFreeze = 18,
    Shockburst = 19,
    Leech = 20,
    ArcStorm = 21,
    Daze = 22,
}

impl Combo {
    /// The reactions, then the surges.
    pub const ALL: [Combo; 21] = [
        Combo::SteamBurst,
        Combo::Fireball,
        Combo::Hellfire,
        Combo::Plasma,
        Combo::Panic,
        Combo::FlashFreeze,
        Combo::Frostbite,
        Combo::Superconduct,
        Combo::BrainFreeze,
        Combo::Implosion,
        Combo::Overload,
        Combo::MindQuake,
        Combo::SoulArc,
        Combo::Dread,
        Combo::Brainstorm,
        Combo::Blaze,
        Combo::DeepFreeze,
        Combo::Shockburst,
        Combo::Leech,
        Combo::ArcStorm,
        Combo::Daze,
    ];

    pub fn code(self) -> u8 {
        self as u8
    }

    pub fn from_code(c: u8) -> Option<Combo> {
        Self::ALL.into_iter().find(|x| x.code() == c)
    }

    /// The two elements that make it (the same one twice for a surge).
    pub fn elements(self) -> (Element, Element) {
        use Element::*;
        match self {
            Combo::SteamBurst => (Fire, Frost),
            Combo::Fireball => (Fire, Energy),
            Combo::Hellfire => (Fire, Necrotic),
            Combo::Plasma => (Fire, Lightning),
            Combo::Panic => (Fire, Psychic),
            Combo::FlashFreeze => (Frost, Energy),
            Combo::Frostbite => (Frost, Necrotic),
            Combo::Superconduct => (Frost, Lightning),
            Combo::BrainFreeze => (Frost, Psychic),
            Combo::Implosion => (Energy, Necrotic),
            Combo::Overload => (Energy, Lightning),
            Combo::MindQuake => (Energy, Psychic),
            Combo::SoulArc => (Necrotic, Lightning),
            Combo::Dread => (Necrotic, Psychic),
            Combo::Brainstorm => (Lightning, Psychic),
            Combo::Blaze => (Fire, Fire),
            Combo::DeepFreeze => (Frost, Frost),
            Combo::Shockburst => (Energy, Energy),
            Combo::Leech => (Necrotic, Necrotic),
            Combo::ArcStorm => (Lightning, Lightning),
            Combo::Daze => (Psychic, Psychic),
        }
    }

    /// A hero's own: three different powers in a row.
    pub fn is_surge(self) -> bool {
        let (a, b) = self.elements();
        a == b
    }

    /// The reaction of two different elements meeting on a villain (in
    /// either order).
    pub fn of(a: Element, b: Element) -> Option<Combo> {
        if a == b {
            return None;
        }
        Self::ALL.into_iter().find(|c| {
            let (x, y) = c.elements();
            (x, y) == (a, b) || (x, y) == (b, a)
        })
    }

    /// The surge of a hero of element `e`.
    pub fn surge(e: Element) -> Option<Combo> {
        Self::ALL
            .into_iter()
            .find(|c| c.is_surge() && c.elements().0 == e)
    }

    pub fn name(self) -> &'static str {
        match self {
            Combo::SteamBurst => "Steam Burst",
            Combo::Fireball => "Fireball",
            Combo::Hellfire => "Hellfire",
            Combo::Plasma => "Plasma",
            Combo::Panic => "Panic",
            Combo::FlashFreeze => "Flash Freeze",
            Combo::Frostbite => "Frostbite",
            Combo::Superconduct => "Superconduct",
            Combo::BrainFreeze => "Brain Freeze",
            Combo::Implosion => "Implosion",
            Combo::Overload => "Overload",
            Combo::MindQuake => "Mind Quake",
            Combo::SoulArc => "Soul Arc",
            Combo::Dread => "Dread",
            Combo::Brainstorm => "Brainstorm",
            Combo::Blaze => "Blaze",
            Combo::DeepFreeze => "Deep Freeze",
            Combo::Shockburst => "Shockburst",
            Combo::Leech => "Leech",
            Combo::ArcStorm => "Arc Storm",
            Combo::Daze => "Daze",
        }
    }

    /// What it does, in a few words (the numbers are the constants above).
    pub fn blurb(self) -> &'static str {
        match self {
            Combo::SteamBurst => "scalds and slows every villain within 5 m",
            Combo::Fireball => "blasts every villain within 5 m off their feet",
            Combo::Hellfire => "the villain burns for one and a half blows more",
            Combo::Plasma => "the blow lands twice",
            Combo::Panic => "villains within 5 m catch fire and run",
            Combo::FlashFreeze => "freezes the villain solid: the next blow shatters it",
            Combo::Frostbite => "the villain takes 30% more from everyone for 6 s",
            Combo::Superconduct => "half the blow leaps to four more villains",
            Combo::BrainFreeze => "the villain stands held for 4 s",
            Combo::Implosion => "drags villains within 8 m into a heap, and hurts them",
            Combo::Overload => "the villain is hurt and cannot attack for 5 s",
            Combo::MindQuake => "villains within 5 m wander confused for 3 s",
            Combo::SoulArc => "heals both heroes",
            Combo::Dread => "villains within 5 m flee, and take 20% more",
            Combo::Brainstorm => "gives both heroes 30 energy back",
            Combo::Blaze => "the villain burns for most of a blow more",
            Combo::DeepFreeze => "freezes the villain solid for 2 s",
            Combo::Shockburst => "floors the villain and throws it back",
            Combo::Leech => "half the blow comes back as health",
            Combo::ArcStorm => "lightning leaps to three more villains",
            Combo::Daze => "the villain wanders confused for 3 s",
        }
    }
}

/// What combos remember on a fighter: on a villain the element clinging
/// to it, on a hero their chain of powers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Primed {
    /// The element that clings (an element code; 0: none), whose blow
    /// left it, and the tick it fades.
    pub element: u8,
    pub by: Option<NetId>,
    pub until: u64,
    /// The next tick a reaction may go off on this villain.
    pub react_ready: u64,
    /// A hero's chain: the different powers landed so far (0: none yet)
    /// and the tick it breaks.
    pub chain: [u8; CHAIN_POWERS - 1],
    pub chain_until: u64,
    /// The next tick this hero may surge.
    pub surge_ready: u64,
}

impl Primed {
    pub const NONE: Primed = Primed {
        element: 0,
        by: None,
        until: 0,
        react_ready: 0,
        chain: [0; CHAIN_POWERS - 1],
        chain_until: 0,
        surge_ready: 0,
    };

    /// The element clinging at `tick`.
    pub fn clings(&self, tick: u64) -> Element {
        if tick < self.until {
            Element::from_code(self.element)
        } else {
            Element::None
        }
    }

    /// How many different powers the chain holds at `tick`.
    pub fn chained(&self, tick: u64) -> u8 {
        if tick < self.chain_until {
            self.chain.iter().filter(|p| **p != 0).count() as u8
        } else {
            0
        }
    }

    /// The three combo bits of this fighter's effects (see
    /// [`hw_net::EFFECT_COMBO_SHIFT`]): a villain's clinging element, a
    /// hero's chain (nothing clings to heroes, and villains chain nothing).
    pub fn bits(&self, tick: u64) -> u32 {
        let v = self.clings(tick).code().max(self.chained(tick));
        (v as u32) << hw_net::EFFECT_COMBO_SHIFT
    }
}

/// What a combo set off by a blow of `dealt` from a hero of `level` is
/// sized by.
pub fn base(dealt: f32, level: u8) -> f32 {
    dealt.max(LEAST_BLOW * level_scale(level))
}

/// Hero `i`'s power `power` has landed on villain `t` for `dealt`: the
/// hero's chain grows (and surges on the third different power), their
/// element clings to the villain, and meeting another hero's element
/// there it reacts.
#[allow(clippy::too_many_arguments)]
pub(crate) fn land(
    actors: &mut [Actor],
    i: usize,
    t: usize,
    dealt: f32,
    power: PowerId,
    defeat: bool,
    tick: u64,
    fx: &mut Vec<Fx>,
) {
    if actors[i].hero.is_none() || actors[t].enemy.is_none() {
        return;
    }
    let el = actors[i].f.kit.element;
    let me = actors[i].id;
    let size = base(dealt, actors[i].f.level);

    // The chain: a power not in it yet joins, or, the chain full, surges.
    let h = &mut actors[i].f.combo;
    if tick >= h.chain_until {
        h.chain = [0; CHAIN_POWERS - 1];
    }
    h.chain_until = tick + ticks(CHAIN_GAP);
    let mut surge = None;
    if !h.chain.contains(&power.0) {
        if let Some(slot) = h.chain.iter_mut().find(|p| **p == 0) {
            *slot = power.0;
        } else if !defeat && tick >= h.surge_ready {
            surge = Combo::surge(el);
            if surge.is_some() {
                h.chain = [0; CHAIN_POWERS - 1];
                h.surge_ready = tick + ticks(SURGE_REST);
            }
        }
    }
    if defeat {
        return;
    }
    if let Some(c) = surge {
        go_off(actors, c, i, None, t, size, tick, fx);
    }
    if el == Element::None || !actors[t].f.fighting() {
        return;
    }
    // The element: it reacts with another's, or clings.
    let v = &mut actors[t].f.combo;
    let there = v.clings(tick);
    let reaction = Combo::of(there, el).filter(|_| there != Element::None && tick >= v.react_ready);
    if let Some(c) = reaction {
        let setter = v.by;
        v.element = 0;
        v.until = 0;
        v.react_ready = tick + ticks(REACTION_REST);
        let setter = setter.and_then(|id| crate::combat::index_of(actors, id));
        go_off(actors, c, i, setter, t, size, tick, fx);
    } else {
        v.element = el.code();
        v.by = Some(me);
        v.until = tick + ticks(CLING_SECONDS);
    }
}

/// The villains a combo round `t` reaches: those within `reach` that can
/// be hit, nearest first, `t` itself not among them.
fn round(actors: &[Actor], t: usize, reach: f64) -> Vec<usize> {
    let from = actors[t].body.pos;
    let mut near: Vec<(usize, f64)> = (0..actors.len())
        .filter(|&k| k != t && hittable(&actors[k]))
        .map(|k| (k, actors[k].body.pos.distance(from)))
        .filter(|&(_, d)| d <= reach)
        .collect();
    near.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
    near.into_iter().map(|(k, _)| k).collect()
}

fn slow(a: &mut Actor, (share, secs): (f32, f64), tick: u64) {
    let secs = secs * sticks(a, Hinder::Slow);
    if secs > 0.0 {
        a.f.slow_for(share, secs, tick);
    }
}

fn weaken(a: &mut Actor, (share, secs): (f32, f64), tick: u64) {
    a.f.weak = if tick < a.f.weak_until {
        a.f.weak.max(share)
    } else {
        share
    };
    a.f.weak_until = a.f.weak_until.max(tick + ticks(secs));
}

/// Confusion, fear or disarming for `secs`, as far as it sticks on `a`.
fn hinder_for(a: &mut Actor, c: Hinder, secs: f64, from: DVec3, tick: u64) {
    let secs = secs * sticks(a, c);
    hinder(a, c, secs, from, tick);
}

/// Freezes a villain solid, or slows one too big to freeze. Returns
/// whether it froze.
fn freeze(a: &mut Actor, secs: f64, tick: u64) -> bool {
    if a.enemy.is_some_and(|e| freezable(e.kind)) {
        a.f.frozen_until = a.f.frozen_until.max(tick + ticks(secs));
        a.f.held_until = 0;
        if let Some(en) = a.enemy.as_mut() {
            en.windup = None;
        }
        true
    } else {
        slow(a, TOO_BIG_TO_FREEZE, tick);
        false
    }
}

fn heal(a: &mut Actor, health: f32) {
    if a.f.standing() {
        a.f.health = (a.f.health + health).min(a.f.max_health);
    }
}

/// Combo `c` goes off on villain `t`, set off by hero `i` (for a reaction
/// `setter` is the hero whose element clung, if still about), sized by
/// `size`.
#[allow(clippy::too_many_arguments)]
fn go_off(
    actors: &mut [Actor],
    c: Combo,
    i: usize,
    setter: Option<usize>,
    t: usize,
    size: f32,
    tick: u64,
    fx: &mut Vec<Fx>,
) {
    let me = actors[i].id;
    let centre = actors[t].body.pos;
    let from = actors[i].body.pos;
    // What it did to the villain itself, for the event.
    let mut amount = 0.0;
    let mut knock = false;
    let mut defeat = false;
    // Villains it splashed on to: (who, damage, floored, beaten).
    let mut splashed: Vec<(usize, f32, bool, bool)> = Vec::new();
    // Damage to `k`, with a knock or without.
    let hurt = |actors: &mut [Actor], k: usize, damage: f32, floor: bool| {
        strike(actors, i, k, damage, floor as u8 as f32, tick, false)
    };
    match c {
        Combo::SteamBurst | Combo::Fireball => {
            let (share, floor) = if c == Combo::Fireball {
                (FIREBALL_DAMAGE, true)
            } else {
                (STEAM_DAMAGE, false)
            };
            let near = round(actors, t, BURST_REACH);
            (knock, defeat, amount) = hurt(actors, t, size * share, floor);
            for k in near {
                let (kn, de, got) = hurt(actors, k, size * share, floor);
                splashed.push((k, got, kn, de));
            }
            if c == Combo::SteamBurst {
                for k in splashed.iter().map(|s| s.0).chain([t]) {
                    slow(&mut actors[k], STEAM_SLOW, tick);
                }
            }
        }
        Combo::Hellfire | Combo::Blaze => {
            let share = if c == Combo::Blaze {
                BLAZE_BURN
            } else {
                HELLFIRE_BURN
            };
            burn(&mut actors[t].f, size * share, me, tick);
            amount = size * share;
        }
        Combo::Plasma => {
            (knock, defeat, amount) = hurt(actors, t, size * PLASMA_DAMAGE, false);
        }
        Combo::Panic => {
            for k in round(actors, t, BURST_REACH).into_iter().chain([t]) {
                burn(&mut actors[k].f, size * PANIC_BURN, me, tick);
                hinder_for(&mut actors[k], Hinder::Fear, PANIC_SECONDS, from, tick);
                if k != t {
                    splashed.push((k, 0.0, false, false));
                }
            }
            amount = size * PANIC_BURN;
        }
        Combo::FlashFreeze => knock = freeze(&mut actors[t], FLASH_FREEZE_SECONDS, tick),
        Combo::DeepFreeze => knock = freeze(&mut actors[t], DEEP_FREEZE_SECONDS, tick),
        Combo::Frostbite => weaken(&mut actors[t], FROSTBITE, tick),
        Combo::Superconduct | Combo::ArcStorm => {
            let (share, most) = if c == Combo::ArcStorm {
                (ARC_STORM_DAMAGE, ARC_STORM_LEAPS)
            } else {
                (SUPERCONDUCT_DAMAGE, SUPERCONDUCT_LEAPS)
            };
            for k in round(actors, t, LEAP_REACH).into_iter().take(most) {
                let (kn, de, got) = hurt(actors, k, size * share, false);
                splashed.push((k, got, kn, de));
            }
        }
        Combo::BrainFreeze => {
            let secs = BRAIN_FREEZE_SECONDS * sticks(&actors[t], Hinder::Hold);
            let a = &mut actors[t];
            a.f.held_until = a.f.held_until.max(tick + ticks(secs));
        }
        Combo::Implosion => {
            for k in round(actors, t, LEAP_REACH) {
                let (kn, de, got) = hurt(actors, k, size * IMPLOSION_DAMAGE, false);
                splashed.push((k, got, kn, de));
                let a = &mut actors[k];
                if de || a.enemy.is_some_and(|e| e.kind.heavy()) {
                    continue;
                }
                // Dragged to the villain in the middle: thrown so as to
                // land about there.
                let way = DVec2::new(centre.x - a.body.pos.x, centre.z - a.body.pos.z);
                let pull = way.normalize_or_zero() * (way.length() * 2.2).min(14.0);
                a.body.vel.x += pull.x;
                a.body.vel.z += pull.y;
                a.body.vel.y = a.body.vel.y.max(2.0);
                a.body.grounded = false;
            }
            (knock, defeat, amount) = hurt(actors, t, size * IMPLOSION_DAMAGE, false);
        }
        Combo::Overload => {
            (knock, defeat, amount) = hurt(actors, t, size * OVERLOAD_DAMAGE, false);
            if !defeat {
                hinder_for(&mut actors[t], Hinder::Disarm, OVERLOAD_SECONDS, from, tick);
            }
        }
        Combo::MindQuake => {
            for k in round(actors, t, BURST_REACH).into_iter().chain([t]) {
                hinder_for(
                    &mut actors[k],
                    Hinder::Confuse,
                    MIND_QUAKE_SECONDS,
                    from,
                    tick,
                );
                if k != t {
                    splashed.push((k, 0.0, false, false));
                }
            }
        }
        Combo::SoulArc => {
            amount = size * SOUL_ARC_HEAL;
            for k in [Some(i), setter.filter(|s| *s != i)].into_iter().flatten() {
                heal(&mut actors[k], amount);
            }
        }
        Combo::Dread => {
            for k in round(actors, t, BURST_REACH).into_iter().chain([t]) {
                weaken(&mut actors[k], DREAD, tick);
                hinder_for(&mut actors[k], Hinder::Fear, DREAD.1, from, tick);
                if k != t {
                    splashed.push((k, 0.0, false, false));
                }
            }
        }
        Combo::Brainstorm => {
            for k in [Some(i), setter.filter(|s| *s != i)].into_iter().flatten() {
                let f = &mut actors[k].f;
                if f.standing() {
                    f.energy = (f.energy + BRAINSTORM_ENERGY).min(f.max_energy);
                }
            }
            amount = BRAINSTORM_ENERGY;
        }
        Combo::Shockburst => {
            (knock, defeat, amount) = hurt(actors, t, size * SHOCKBURST_DAMAGE, true);
        }
        Combo::Leech => {
            amount = size * LEECH_HEAL;
            heal(&mut actors[i], amount);
        }
        Combo::Daze => hinder_for(&mut actors[t], Hinder::Confuse, DAZE_SECONDS, from, tick),
    }
    let mut e = event(tick, FxKind::Combo, me, actors[t].id, actors[t].chest());
    e.element = c.code();
    e.amount = amount.round() as u16;
    e.knock = knock;
    e.defeat = defeat;
    fx.push(e);
    for (k, got, kn, de) in splashed {
        let mut e = event(tick, FxKind::Combo, me, actors[k].id, actors[k].chest());
        e.element = c.code();
        e.theme = SPLASH;
        e.amount = got.round() as u16;
        e.knock = kn;
        e.defeat = de;
        fx.push(e);
    }
}

/// [`Fx::theme`] of a combo event on a villain the combo only splashed on
/// to.
pub const SPLASH: u8 = 1;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_pair_of_elements_reacts_in_its_own_way_and_every_element_surges() {
        let mut seen = std::collections::BTreeSet::new();
        for a in Element::ALL {
            for b in Element::ALL {
                match Combo::of(a, b) {
                    Some(c) => {
                        assert_ne!(a, b);
                        assert!(!c.is_surge());
                        assert_eq!(Combo::of(b, a), Some(c), "either order");
                        seen.insert(c);
                    }
                    None => assert_eq!(a, b),
                }
            }
            let s = Combo::surge(a).expect("every element surges");
            assert!(s.is_surge());
            seen.insert(s);
        }
        assert_eq!(seen.len(), Combo::ALL.len());
        assert_eq!(Combo::of(Element::None, Element::Fire), None);
        assert_eq!(Combo::surge(Element::None), None);
        for c in Combo::ALL {
            assert_eq!(Combo::from_code(c.code()), Some(c));
            assert!(c.code() < 32 && !c.name().is_empty() && !c.blurb().is_empty());
        }
    }
}
