//! The fight as the player sees and plays it: Tab targeting nearest the
//! crosshair, the power keys, the target frame with its con colour, health
//! and energy bars, floating numbers, and the feel of every blow (sparks,
//! beams, scorch marks, sounds, camera shake, hit-stop). Knockback and
//! defeat turn characters into Engine ragdolls; defeated villains lie in
//! glowing energy cuffs until the police drone takes them away.
//!
//! The server decides everything; this only shows the entity states and
//! fight events it sends, and turns keys into input.

use crate::chat::{self, Said, Voice};
use crate::googie;
use crate::speech::{Speech, SpeechBubbles};
use crate::tray::{self, Tray};
use crate::uikit;
use engine::prelude::*;
use engine::ui::egui;
use glam::{Mat4, Vec3};
use hw_core::NetId;
use hw_net::{
    fizzle, EntityKind, EntityState, Fx, FxKind, Power, PowerId, Sheet, Status, EFFECT_CHARMED,
    EFFECT_CHILLED, EFFECT_FROZEN, EFFECT_HELD, EFFECT_RALLIED, EFFECT_SHIELD, EFFECT_SUPER_SPEED,
};
use hw_sim::combat::{EnemyKind, Kit};
use hw_sim::powers::{self, def_of, Element, PowerDef};
use std::collections::BTreeMap;

/// Why `power` did not fire, in a few words for the middle of the screen
/// (`why`: a [`fizzle`] reason).
pub fn fizzle_text(power: PowerId, why: u16) -> String {
    let d = def_of(power);
    let name = d.name;
    match why {
        fizzle::OUT_OF_RANGE if power == PowerId::STRIKE => "Too far to punch".into(),
        fizzle::OUT_OF_RANGE => format!("{name}: out of range"),
        fizzle::NOT_SEEN => format!("{name}: can't see them from here"),
        fizzle::NO_TARGET if power == PowerId::STRIKE => "Nobody close enough to punch".into(),
        fizzle::NO_TARGET => format!("{name}: no target (Tab picks one)"),
        fizzle::RECHARGING => format!("{name} is still recharging"),
        fizzle::ENERGY => format!("Not enough energy for {name}"),
        fizzle::NO_SPOT if d.delivery() == powers::Delivery::Blink => {
            "Nowhere to land there".into()
        }
        fizzle::NO_SPOT => "Nobody to rescue nearby".into(),
        fizzle::BUSY => format!("{name}: too soon after the last power"),
        fizzle::NO_ROOM => "No room for a portal there".into(),
        fizzle::NO_HOME => "Mark your portal's home first (Portal Home)".into(),
        _ => format!("{name} did not fire"),
    }
}

/// Villains further than this cannot be picked with Tab.
pub const TARGET_RANGE: f32 = 60.0;
/// Clicking a villain picks it out to this far (m): further than Tab, for
/// one you can see down the street.
pub const CLICK_RANGE: f32 = 150.0;
/// Villains within this angle of the crosshair count as in view (degrees):
/// Tab goes through them first, and aimed powers with no target pick only
/// from them.
pub const TARGET_CONE: f32 = 55.0;
/// After this many seconds without Tab, the next Tab starts the cycle again
/// from the nearest villain.
const CYCLE_RESET: f32 = 4.0;
/// Fight events older than this (seconds) are not shown any more.
const LATE: f64 = 0.6;
/// A struck fighter rocks back this far (m) and leans this much (degrees)
/// from a heavy blow (lighter ones less), over this many seconds.
const RECOIL_DISTANCE: f32 = 0.32;
const RECOIL_LEAN: f32 = 7.0;
const RECOIL_SECONDS: f32 = 0.32;
/// The force field's size round a shielded person (m; a little taller).
const SHIELD_RADIUS: f32 = 1.05;
/// A blow doing this much damage or more counts as heavy.
const HEAVY_BLOW: u16 = 25;

/// A grenadier's bomb in the air, as drawn.
struct Lobbed {
    ent: EntityId,
    from: Vec3,
    to: Vec3,
    /// Seconds since thrown, and in the air.
    age: f32,
    flight: f32,
}

impl Lobbed {
    /// Where it is `t` seconds after the throw: a high arc.
    fn at(&self, t: f32) -> Vec3 {
        let u = (t / self.flight).clamp(0.0, 1.0);
        let rise = 2.5 + self.from.distance(self.to) * 0.25;
        self.from.lerp(self.to, u) + Vec3::Y * (4.0 * rise * u * (1.0 - u))
    }
}

/// The recoil's shape over time, 0 to 1: a snap back, then easing home.
fn recoil_shape(t: f32) -> f32 {
    const SNAP: f32 = 0.05;
    if t < SNAP {
        t / SNAP
    } else {
        (1.0 - (t - SNAP) / (RECOIL_SECONDS - SNAP))
            .max(0.0)
            .powi(2)
    }
}

/// The name and rank shown in the target frame.
pub fn enemy_name(kind: EntityKind) -> (&'static str, &'static str) {
    match EnemyKind::from_entity(kind) {
        Some(k) => {
            let s = hw_sim::combat::enemy_spec(k);
            (s.name, s.rank)
        }
        None => ("", ""),
    }
}

/// The name of this very enemy: a hero's nemesis by their own name (it
/// rides in their looks, see `hw_sim::nemesis::of_look`), the rest by
/// their kind.
pub fn name_of(e: &EntityState) -> &'static str {
    match (e.kind, e.mount) {
        (EntityKind::Nemesis, Some((_, look))) => hw_sim::nemesis::of_look(look).1,
        _ => enemy_name(e.kind).0,
    }
}

/// The power tray's width at the bottom of a screen `screen_w` points
/// wide, and one slot's width.
fn tray_width(screen_w: f32) -> (f32, f32) {
    let room = (screen_w - 40.0 - 18.0) / 10.0 - 6.0;
    let slot_w = room.clamp(64.0, 104.0);
    (12.0 + 10.0 * (slot_w + 6.0) + 6.0, slot_w)
}

/// Room for a window bottom left beside the power tray (points across),
/// and how far up from the bottom the tray and its key hints reach, for a
/// window that has to sit above it instead. `two_rows`: the Alt row shows.
pub fn beside_tray(screen_w: f32, two_rows: bool) -> (f32, f32) {
    let (w, _) = tray_width(screen_w);
    let rows = if two_rows { 2.0 } else { 1.0 };
    (
        (screen_w - w) * 0.5 - 20.0,
        112.0 + (rows - 1.0) * ROW_STEP + 56.0,
    )
}

/// A speaker's name for the chat log: their kind ("Mutant Brute"), or
/// `otherwise` when not known.
fn speaker_name(speaker: Option<&EntityState>, otherwise: &str) -> String {
    let name = speaker.map_or("", name_of);
    if name.is_empty() {
        otherwise.to_string()
    } else {
        name.to_string()
    }
}

/// City of Heroes' con colours: an enemy's level against yours.
pub fn con_colour(theirs: u8, mine: u8) -> egui::Color32 {
    let d = theirs as i32 - mine as i32;
    match d {
        i32::MIN..=-4 => egui::Color32::from_rgb(150, 150, 150), // grey
        -3 | -2 => egui::Color32::from_rgb(90, 200, 90),         // green
        -1 => egui::Color32::from_rgb(90, 150, 255),             // blue
        0 => egui::Color32::from_rgb(240, 240, 240),             // white
        1 => egui::Color32::from_rgb(250, 220, 60),              // yellow
        2 => egui::Color32::from_rgb(250, 150, 40),              // orange
        3 => egui::Color32::from_rgb(235, 60, 50),               // red
        _ => egui::Color32::from_rgb(180, 80, 230),              // purple
    }
}

fn engine_colour(c: egui::Color32) -> Color {
    rgb(c.r(), c.g(), c.b())
}

/// A number rising from a blow.
struct Floater {
    at: Vec3,
    text: String,
    colour: egui::Color32,
    age: f32,
    big: bool,
    /// Seconds it shows (words said stay longer than numbers).
    life: f32,
    /// Metres a second it rises.
    rise: f32,
}

/// An augment our hero just got: it flies from where the villain fell to
/// the hero, then shows as a card for a few seconds.
struct Pickup {
    from: Vec3,
    augment: hw_net::Augment,
    age: f32,
    /// The bag was full: it went for karma at once.
    traded: bool,
}

/// Seconds a pickup flies to the hero, and how long it shows in all.
const PICKUP_FLIGHT: f32 = 0.9;
const PICKUP_LIFE: f32 = 5.5;

/// The fight's sounds (clips in `assets/sound`, see its README).
struct Sounds {
    punch: Sound,
    bolt: Sound,
    ray: Sound,
    charge: Sound,
    whoosh: Sound,
    chime: Sound,
    hum: Sound,
    boom: Sound,
    bind: Sound,
    shield: Sound,
    fanfare: Sound,
    freeze: Sound,
    shatter: Sound,
    teleport: Sound,
    bubble: Sound,
    hypno: Sound,
    robot: Sound,
}

/// How far the tray's second row sits above the first (px).
const ROW_STEP: f32 = 46.0;

/// Powers aimed at the target (the others work round the hero).
pub fn aimed(p: PowerId) -> bool {
    powers::get(p).is_some_and(|d| d.aimed())
}

/// The name a hero sees for a power.
pub fn power_name(p: PowerId) -> &'static str {
    powers::get(p).map_or("?", |d| d.name)
}

/// What a power is made of, as sRGB colours: (core, edge).
fn noun_bytes(noun: &str) -> ([u8; 3], [u8; 3]) {
    match noun {
        "atomic" => ([150, 255, 140], [40, 200, 80]),
        "gravity" | "void" => ([200, 150, 255], [100, 40, 220]),
        "force" | "shield" => ([130, 230, 255], [40, 160, 220]),
        "frost" => ([210, 245, 255], [90, 180, 255]),
        "sound" | "wind" => ([230, 245, 255], [150, 200, 240]),
        "gadget" | "robot" | "steel" => ([200, 230, 255], [230, 60, 50]),
        "aether" | "arcane" | "stars" => ([235, 190, 255], [150, 70, 240]),
        "spirit" => ([180, 255, 230], [40, 210, 190]),
        "curse" | "mind" => ([255, 120, 220], [170, 110, 255]),
        "roots" => ([170, 230, 120], [90, 150, 50]),
        "fist" | "rage" | "skin" => ([255, 240, 200], [255, 170, 60]),
        "stone" => ([230, 200, 150], [170, 110, 60]),
        "light" => ([255, 245, 190], [255, 200, 80]),
        "smoke" | "wits" => ([220, 220, 230], [120, 125, 150]),
        "legs" => ([255, 240, 120], [255, 200, 40]),
        _ => ([255, 236, 170], [255, 200, 120]),
    }
}

/// An element's colours as sRGB: (core, edge).
pub fn element_bytes(e: Element) -> ([u8; 3], [u8; 3]) {
    match e {
        Element::Fire => ([255, 200, 90], [255, 80, 30]),
        Element::Frost => ([210, 245, 255], [90, 180, 255]),
        Element::Energy => ([120, 220, 255], [40, 120, 255]),
        Element::Necrotic => ([170, 255, 170], [60, 120, 70]),
        Element::Lightning => ([250, 250, 255], [150, 170, 255]),
        Element::Psychic => ([255, 140, 230], [170, 90, 255]),
        Element::None => ([255, 236, 170], [255, 200, 120]),
    }
}

/// A power's colours for a hero of `element`: Strike, shields, heals and
/// rescues take the element's colour, the rest what the power is made of.
fn power_bytes(p: PowerId, element: u8) -> ([u8; 3], [u8; 3]) {
    let e = Element::from_code(element);
    let Some(d) = powers::get(p) else {
        return element_bytes(e);
    };
    let helps = matches!(
        d.delivery(),
        powers::Delivery::Allies | powers::Delivery::Rescue
    );
    if (helps || p == PowerId::STRIKE) && e != Element::None {
        element_bytes(e)
    } else {
        noun_bytes(d.noun)
    }
}

fn colour(a: [u8; 3]) -> Color {
    rgb(a[0], a[1], a[2])
}

fn ui_colour(a: [u8; 3]) -> egui::Color32 {
    egui::Color32::from_rgb(a[0], a[1], a[2])
}

/// A power's colours for a hero of `element`: (core, edge).
pub fn power_colours(p: PowerId, element: u8) -> (Color, Color) {
    let (a, b) = power_bytes(p, element);
    (colour(a), colour(b))
}

/// A power's main colour for the screen.
pub fn power_ui_colour(p: PowerId, element: u8) -> egui::Color32 {
    ui_colour(power_bytes(p, element).0)
}

/// An element's colours: (core, edge).
pub fn element_colours(e: Element) -> (Color, Color) {
    let (a, b) = element_bytes(e);
    (colour(a), colour(b))
}

/// An element's main colour for the screen.
pub fn element_ui_colour(e: Element) -> egui::Color32 {
    ui_colour(element_bytes(e).0)
}

/// The colours of a fight event (its power and the hero's element).
fn fx_colours(e: &Fx) -> (Color, Color) {
    power_colours(PowerId(e.theme), e.element)
}

fn fx_ui_colour(e: &Fx) -> egui::Color32 {
    power_ui_colour(PowerId(e.theme), e.element)
}

/// The power behind a fight event.
fn fx_def(e: &Fx) -> &'static PowerDef {
    powers::get(PowerId(e.theme)).unwrap_or(def_of(PowerId::STRIKE))
}

/// Half the powers sound and look a little different (pitch, size), so
/// powers on one mechanic do not all feel the same.
fn alt_look(e: &Fx) -> bool {
    e.theme % 2 == 1
}

/// What the player pressed this tick, for the server.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FightInput {
    pub power: u8,
    /// A click picked a villain out of punching reach: the held left
    /// button must not also punch.
    pub picked: bool,
    pub target: Option<NetId>,
    pub revive: bool,
    pub hospital: bool,
}

pub struct FightView {
    /// The villain picked with Tab.
    pub target: Option<NetId>,
    /// Villains carrying something off, and what ([`hw_net::protocol::loot`]):
    /// drawn in their hand by `crimeview`; dropped when they go down.
    pub loot: BTreeMap<NetId, u16>,
    /// Villains Tab has already gone through in this cycle, and the clock
    /// time of the last Tab.
    cycled: Vec<NetId>,
    last_tab: f32,
    sounds: Option<Sounds>,
    floaters: Vec<Floater>,
    /// Combos that just went off: where, which, and how long ago.
    combo_calls: Vec<(Vec3, hw_sim::combos::Combo, f32)>,
    /// Comic speech bubbles over people talking (see `crate::speech`).
    pub speech: SpeechBubbles,
    /// Words said out loud since the game last took them, for the chat
    /// window's Local channel (see `chat.rs`).
    pub said: Vec<crate::chat::Said>,
    /// Camera shake strength (decays).
    shake: f32,
    /// A red edge when our hero is hit.
    hurt: f32,
    /// Characters frozen for a moment by a heavy blow.
    hitstop: BTreeMap<NetId, f32>,
    /// A clip shown instead of walking for a while: (clip, seconds left, seq).
    actions: BTreeMap<NetId, (&'static str, f32, u64)>,
    /// Monotonic counter for action triggers so repeated casts fire upper layers once each.
    action_seq: u64,
    /// Status last seen per fighter.
    statuses: BTreeMap<NetId, Status>,
    /// Energy-cuff rings on the ground under defeated villains.
    cuffs: BTreeMap<NetId, DecalId>,
    /// The ring under the target: decal and where it is.
    marker: Option<(DecalId, Vec3, NetId)>,
    /// Seconds until each power is ready (our estimate; the server decides),
    /// by power number.
    cooldown: [f32; hw_net::POWER_IDS],
    /// Glowing rings under held villains.
    holds: BTreeMap<NetId, DecalId>,
    /// Our hero stands in a Rally aura (powers recharge sooner).
    rallied: bool,
    /// Seconds to the next sparkle of each shield.
    sparkle: f32,
    /// A short line in the middle of the screen ("Out of range").
    note: Option<(String, f32)>,
    /// Augments just picked up, on their way to the hero or shown.
    pickups: Vec<Pickup>,
    /// Our hero's powers as they are with their augments (what a power
    /// costs and how long it recharges follow them).
    kit: Kit,
    /// Drone hums, following each drone.
    hums: BTreeMap<NetId, SoundId>,
    /// Ray guns in technicians' hands: character entity -> gun.
    guns: std::collections::HashMap<EntityId, EntityId>,
    /// What a character wears on its head (an invader's fishbowl helmet),
    /// hung on its head bone.
    hats: std::collections::HashMap<EntityId, Vec<EntityId>>,
    /// Next punch from our hero is a cross (alternating with the jab).
    cross: bool,
    clock: f32,
    /// Where robots' guns are this frame (rays start there).
    pub muzzles: BTreeMap<NetId, Vec3>,
    /// A tray slot clicked with the mouse: fired like its key.
    clicked: Option<PowerId>,
    /// The ice round each frozen villain.
    ices: BTreeMap<NetId, EntityId>,
    /// The force field round each shielded character.
    shields: BTreeMap<NetId, EntityId>,
    /// Rescue bubbles in the air.
    pub bubbles: crate::powerfx::Bubbles,
    /// Rescue bubbles started this frame: their number, where, and whether
    /// for the hurt one (the radio puts the person in, see
    /// `Radio::into_bubble`).
    pub bubbled: Vec<(u32, Vec3, bool)>,
    /// Grenadiers' bombs in the air.
    lobs: Vec<Lobbed>,
    /// The hint about shields was shown.
    told_shield: bool,
    /// The solid town: Tab and aimed powers pick only villains in sight.
    pub solids: Option<std::sync::Arc<hw_sim::collision::Obstacles>>,
    /// A short recoil per struck villain: (direction, seconds since).
    recoils: BTreeMap<NetId, (Vec3, f32)>,
    /// Open portals and their light (see `crate::gateview`).
    pub gates: crate::gateview::Gates,
    /// Our hero stepped through a portal: how far to turn the camera
    /// (degrees), taken by the camera.
    pub gate_turn: Option<f32>,
    /// Engine FxLine, FxVolume and BodyFx power effects.
    vfx: crate::powerfx::PowerVfx,
    /// Shockwave, nova, meteor, bomb and landing impulses that startle ambient wildlife.
    pub startles: Vec<(Vec3, f32)>,
}

impl Default for FightView {
    fn default() -> Self {
        Self::new()
    }
}

/// The hero's powers as the tray shows them: what they own, where each sits,
/// and whether Alt (the second row) is held.
#[derive(Clone, Copy)]
pub struct Bar<'a> {
    pub sheet: Option<&'a Sheet>,
    pub tray: &'a Tray,
    pub alt: bool,
    /// The ray under the mouse (from the eye), when a click could pick a
    /// villain (not over a window).
    pub click_ray: Option<(Vec3, Vec3)>,
}

impl FightView {
    pub fn new() -> Self {
        Self {
            target: None,
            loot: BTreeMap::new(),
            cycled: Vec::new(),
            last_tab: f32::NEG_INFINITY,
            sounds: None,
            said: Vec::new(),
            floaters: Vec::new(),
            combo_calls: Vec::new(),
            pickups: Vec::new(),
            kit: Kit::of(&hw_sim::progress::starter()),
            speech: SpeechBubbles::default(),
            shake: 0.0,
            hurt: 0.0,
            hitstop: BTreeMap::new(),
            actions: BTreeMap::new(),
            action_seq: 0,
            statuses: BTreeMap::new(),
            cuffs: BTreeMap::new(),
            marker: None,
            cooldown: [0.0; hw_net::POWER_IDS],
            holds: BTreeMap::new(),
            rallied: false,
            sparkle: 0.0,
            note: None,
            hums: BTreeMap::new(),
            guns: std::collections::HashMap::new(),
            hats: std::collections::HashMap::new(),
            cross: false,
            clock: 0.0,
            muzzles: BTreeMap::new(),
            clicked: None,
            ices: BTreeMap::new(),
            shields: BTreeMap::new(),
            bubbles: Default::default(),
            bubbled: Vec::new(),
            lobs: Vec::new(),
            told_shield: false,
            solids: None,
            recoils: BTreeMap::new(),
            gates: crate::gateview::Gates::new(),
            gate_turn: None,
            vfx: crate::powerfx::PowerVfx::default(),
            startles: Vec::new(),
        }
    }

    /// Can our hero (or, with none, the camera at `eye`) see `e`, with no
    /// wall between chest and chest? The server checks the same line.
    pub fn sees(&self, me: Option<&EntityState>, eye: Vec3, e: &EntityState) -> bool {
        let Some(solids) = &self.solids else {
            return true;
        };
        let chest = |p: Vec3| p + Vec3::Y * (hw_sim::collision::BODY_HEIGHT as f32 * 0.6);
        let from = me.map_or(eye, |m| chest(pos(m)));
        hw_sim::combat::in_sight(solids, from.as_dvec3(), chest(pos(e)).as_dvec3())
    }

    /// Keys: Tab picks the nearest villain in view, and each further Tab the
    /// next nearest one not picked yet in this cycle, 1 or left mouse strikes, 2 or Q fires an energy bolt, 3 to 6
    /// the other powers, E held revives a downed teammate, H calls the
    /// medical drone when you are down.
    pub fn input(
        &mut self,
        input: &engine::input::Input,
        me: Option<&EntityState>,
        all: &[EntityState],
        eye: Vec3,
        look: Vec3,
        powers: Bar,
    ) -> FightInput {
        let Bar {
            sheet,
            tray,
            alt,
            click_ray,
        } = powers;
        let kit = sheet.map_or_else(|| Kit::of(&hw_sim::progress::starter()), Kit::of);
        self.kit = kit;
        let mut out = FightInput::default();
        // A target that fell or left is dropped.
        if let Some(t) = self.target {
            let ok = all.iter().any(|e| e.id == t && targetable(e));
            if !ok {
                self.target = None;
            }
        }
        if input.pressed(Key::Tab) {
            if self.clock - self.last_tab > CYCLE_RESET {
                self.cycled.clear();
            }
            self.last_tab = self.clock;
            let from = me.map_or(eye, pos);
            let mut cycled = std::mem::take(&mut self.cycled);
            let seen = |e: &EntityState| self.sees(me, eye, e);
            let next = cycle_target(all, from, eye, look, self.target, &mut cycled, seen);
            self.cycled = cycled;
            self.target = next;
            if self.target.is_none() {
                self.say("No villain in sight");
            }
        }
        let down = me
            .and_then(|m| m.combat)
            .is_some_and(|c| matches!(c.status, Status::Down | Status::Carried));
        self.rallied = me
            .and_then(|m| m.combat)
            .is_some_and(|c| c.effects & EFFECT_RALLIED != 0);
        // A tray slot's key (Alt for the second row), and Strike and Energy
        // Bolt on the left mouse button and Q wherever they sit.
        let mut fired: Vec<(PowerId, bool)> = tray
            .filled()
            .filter(|&(n, _)| tray::alt(n) == alt && input.pressed(tray::key(n)))
            .map(|(_, p)| (p, true))
            .chain(self.clicked.take().map(|p| (p, true)))
            .collect();
        // A click on a villain picks it (up close it also punches it); a
        // click anywhere else punches as before.
        let mut picked = false;
        if input.mouse_clicked(MouseButton::Left) {
            let under = click_ray
                .and_then(|(from, dir)| villain_under(all, from, dir, |e| self.sees(me, eye, e)));
            match under {
                Some(id) => {
                    if self.target != Some(id) {
                        crate::devlog::add(format!("client: clicked villain {id:?}: target"));
                    }
                    self.target = Some(id);
                    let near = me
                        .zip(all.iter().find(|e| e.id == id))
                        .is_some_and(|(m, t)| {
                            pos(m).distance(pos(t)) <= def_of(PowerId::STRIKE).fields.range as f32
                        });
                    if near {
                        fired.push((PowerId::STRIKE, false));
                    } else {
                        picked = true;
                    }
                }
                None => fired.push((PowerId::STRIKE, false)),
            }
        }
        out.picked = picked;
        if input.pressed(Key::Q) {
            if let Some(b) = kit.blast {
                fired.push((b, false));
            }
        }
        for (power, keyed) in fired {
            if down {
                crate::devlog::add(format!(
                    "client: {power:?} pressed, not sent: our hero is down"
                ));
                continue;
            }
            if !kit.has(power) {
                crate::devlog::add(format!(
                    "client: {power:?} pressed, not sent: not in the kit"
                ));
                if keyed {
                    self.say(&format!(
                        "You don't have {} yet (B: powers)",
                        power_name(power)
                    ));
                }
                continue;
            }
            let spec = def_of(power);
            let cost = kit.energy(power);
            let carrying = me
                .and_then(|m| m.combat)
                .is_some_and(|c| c.effects & hw_net::EFFECT_CARRYING != 0);
            let aimed = aimed(power) || (spec.base == Power::Lift && carrying);
            // No target yet: take the one nearest the crosshair.
            if aimed && self.target.is_none() {
                self.target = pick_target(all, eye, look, |e| self.sees(me, eye, e));
            }
            if spec.fields.charm > 0.0 {
                let immune = self
                    .target
                    .and_then(|t| all.iter().find(|e| e.id == t))
                    .and_then(|t| hw_sim::combat::EnemyKind::from_entity(t.kind))
                    .is_some_and(|k| !hw_sim::combat::charmable(k));
                if immune {
                    self.say("Too strong-willed to hypnotise");
                }
            }
            if let Some(m) = me {
                if let Some(t) = self
                    .target
                    .filter(|_| aimed)
                    .and_then(|t| all.iter().find(|e| e.id == t))
                {
                    let d = pos(m).distance(pos(t));
                    if d > spec.fields.range as f32 {
                        self.say(&fizzle_text(power, fizzle::OUT_OF_RANGE));
                    } else if !self.sees(me, eye, t) {
                        self.say(&fizzle_text(power, fizzle::NOT_SEEN));
                    }
                }
                let energy = m.combat.map_or(0.0, |c| c.energy as f32 / 255.0 * 100.0);
                // Longer than the server waits for it: it will not fire.
                let left = self.cooldown[power.0 as usize];
                if !carrying && left as f64 > hw_sim::combat::RECHARGE_WAIT {
                    self.say(&format!("{} recharges in {:.0} s", spec.name, left.ceil()));
                } else if !carrying && energy + 0.5 < cost {
                    self.say(&fizzle_text(power, fizzle::ENERGY));
                }
            }
            let about = match self.target.and_then(|t| all.iter().find(|e| e.id == t)) {
                Some(t) => format!(
                    "target {:?} {:?} {:.1} m away, {:?}, in sight here {}",
                    t.id,
                    t.kind,
                    me.map_or(f32::NAN, |m| pos(m).distance(pos(t))),
                    t.combat.map(|c| c.status),
                    self.sees(me, eye, t)
                ),
                None => "no target".into(),
            };
            crate::devlog::add(format!(
                "client: {power:?} pressed ({}), sent as power {} ({about})",
                if keyed { "key" } else { "button or Q" },
                power.0
            ));
            out.power = power.0;
        }
        out.target = self.target;
        out.revive = input.down(Key::E) && !down;
        out.hospital = input.pressed(Key::H) && down;
        out
    }

    /// Notes a power that did not fire in the debug log with where everyone
    /// stood (server and screen), so a report can be traced.
    fn log_fizzle(&self, text: &str, e: &Fx, me: Option<NetId>, all: &[EntityState]) {
        use std::fmt::Write as _;
        let mine = me.and_then(|m| all.iter().find(|x| x.id == m));
        let mut line = format!("hero at server {:.1?}", e.at);
        if let Some(m) = mine {
            let _ = write!(line, ", on screen {:.1?}", m.pos);
        }
        match self.target.and_then(|t| all.iter().find(|x| x.id == t)) {
            Some(t) => {
                let d = mine.map_or(f32::NAN, |m| pos(m).distance(pos(t)));
                let seen = self.sees(mine, pos(t), t);
                let _ = write!(
                    line,
                    "; target {:?} {:?} at {:.1?}, {d:.1} m, clear line on screen {seen}",
                    t.id, t.kind, t.pos
                );
            }
            None => line.push_str("; no target"),
        }
        crate::devlog::add(format!("client: told \"{text}\": {line}"));
    }

    /// A short line in the middle of the screen.
    pub fn say(&mut self, text: &str) {
        self.note = Some((text.to_string(), 1.4));
    }

    /// The clip to show for `id` instead of its walk, if any.
    /// How far a struck fighter is pushed back from its place now, and
    /// how far it leans back (degrees, as a negative pitch).
    pub fn recoil(&self, id: NetId) -> Option<(Vec3, f32)> {
        let &(push, t) = self.recoils.get(&id)?;
        let k = recoil_shape(t);
        Some((push * RECOIL_DISTANCE * k, -RECOIL_LEAN * push.length() * k))
    }

    pub fn action(&self, id: NetId) -> Option<&'static str> {
        self.actions.get(&id).map(|a| a.0)
    }

    /// The active combat/cast clip and its monotonic trigger sequence.
    pub fn action_seq(&self, id: NetId) -> Option<(&'static str, u64)> {
        self.actions.get(&id).map(|a| (a.0, a.2))
    }

    /// Removes every active power line, volume and body overlay (on city swap).
    pub fn clear_vfx(&mut self, world: &mut World) {
        self.vfx.clear(world);
        self.startles.clear();
    }

    /// Is `id` frozen by a heavy blow right now?
    pub fn frozen(&self, id: NetId) -> bool {
        self.hitstop.contains_key(&id)
    }

    /// Shakes the camera (a stomp, a shell landing near).
    pub fn add_shake(&mut self, strength: f32) {
        self.shake = self.shake.max(strength);
    }

    /// Camera shake to add to the eye this frame.
    pub fn shake(&self) -> Vec3 {
        if self.shake <= 0.001 {
            return Vec3::ZERO;
        }
        let t = self.clock * 60.0;
        Vec3::new(t.sin() * 0.9, (t * 1.37).cos(), (t * 0.71).sin() * 0.6) * self.shake * 0.12
    }

    /// Shows what happened in fights since the last frame. `ents` finds the
    /// drawn entity of a fighter.
    pub fn on_fx(
        &mut self,
        world: &mut World,
        events: &[Fx],
        now_tick: f64,
        me: Option<NetId>,
        ents: &BTreeMap<NetId, (EntityId, bool)>,
        all: &[EntityState],
    ) {
        if self.sounds.is_none() {
            self.sounds = Some(make_sounds());
        }
        for e in events {
            let late = (now_tick - e.tick as f64) * hw_sim::DT > LATE;
            if me == Some(e.from) && me != Some(e.to) {
                crate::devlog::add(format!(
                    "client: server says {:?} from us at {:?} (tick {}, {} dmg){}",
                    e.kind,
                    e.to,
                    e.tick,
                    e.amount,
                    if late { ", too late to show" } else { "" }
                ));
            }
            if late {
                continue;
            }
            // Attacked with nothing targeted: the attacker becomes the target.
            if self.target.is_none() {
                self.target = attacker(e, me, all);
            }
            let at = Vec3::from(e.at);
            let mine = me == Some(e.from);
            let on_me = me == Some(e.to);
            let from_ent = ents.get(&e.from).map(|x| x.0);
            let to_anim = ents.get(&e.to).and_then(|&(ent, anim)| anim.then_some(ent));
            let origin = self
                .muzzles
                .get(&e.from)
                .copied()
                .or_else(|| hand(world, from_ent))
                .unwrap_or_else(|| {
                    all.iter()
                        .find(|s| s.id == e.from)
                        .map_or(at, |s| pos(s) + Vec3::Y * 1.3)
                });
            // Whoever takes a blow and stays up rocks back from it, and
            // animated characters layer an additive hit flinch on top of
            // whatever stance or walk they are in.
            let struck = matches!(
                e.kind,
                FxKind::Strike
                    | FxKind::Bolt
                    | FxKind::Punch
                    | FxKind::Ray
                    | FxKind::ThrowHit
                    | FxKind::Shell
                    | FxKind::Stomp
                    | FxKind::Pulse
                    | FxKind::Leap
                    | FxKind::Beam
                    | FxKind::Meteor
                    | FxKind::Nova
                    | FxKind::Shockwave
                    | FxKind::Shatter
                    | FxKind::Bomb
                    | FxKind::Landing
            );
            if struck && e.amount > 0 && e.from != e.to {
                if let Some(ent) = to_anim {
                    let _ = world.blink(ent);
                }
            }
            let flinched = if struck && e.amount > 0 && e.from != e.to && !e.knock && !e.defeat {
                let d = at - origin;
                let away = Vec3::new(d.x, 0.0, d.z).normalize_or_zero();
                let heavy = e.amount >= HEAVY_BLOW;
                self.recoils
                    .insert(e.to, (away * if heavy { 1.0 } else { 0.6 }, 0.0));
                if let Some(ent) = to_anim {
                    let _ = world.play_layer(
                        ent,
                        "hit",
                        "hit to chest",
                        LayerPlay::once()
                            .additive()
                            .weight(0.65)
                            .fade_in(0.05)
                            .fade_out(0.18),
                    );
                    true
                } else {
                    false
                }
            } else {
                false
            };
            match e.kind {
                FxKind::Strike => {
                    let clip = if self.cross {
                        "punch cross"
                    } else {
                        "punch jab"
                    };
                    self.cross = !self.cross;
                    self.act(e.from, clip, 0.75);
                    sparks(
                        world,
                        at,
                        (at - origin).normalize_or_zero(),
                        26,
                        fx_colours(e).0,
                    );
                    self.play(world, |s| &s.punch, at, 1.0, 1.0);
                    self.blow(
                        e,
                        at,
                        mine,
                        on_me,
                        egui::Color32::from_rgb(255, 240, 140),
                        flinched,
                    );
                    if mine {
                        self.recharging(PowerId(e.theme));
                    }
                }
                FxKind::Element => {
                    // The hero's element riding on a blow: small, but seen
                    // on every hit.
                    let el = Element::from_code(e.element);
                    let (core, edge) = element_colours(el);
                    let ui = element_ui_colour(el);
                    let n = (6 + e.amount as u32).min(30);
                    match el {
                        Element::Fire => {
                            sparks(world, at, Vec3::Y, n, core);
                            glow_at(world, at, edge, 0.8);
                            self.vfx.fire_burst(world, at, 0.5, 0.55);
                            if let Some(ent) = to_anim {
                                self.vfx
                                    .pulse_body(world, BodyFx::char(ent).amount(0.75), 1.4);
                            }
                        }
                        Element::Frost => {
                            sparks(world, at, Vec3::Y, 10, core);
                            rings(world, at, core, 0.5);
                            self.vfx.frost_burst(world, at, 0.55, 0.65);
                        }
                        Element::Energy => {
                            impact(world, at, core, 0.7);
                            self.vfx.glow_flash(world, at, 0.45, core, 0.3);
                        }
                        Element::Necrotic => {
                            let back = (origin - at).normalize_or_zero();
                            sparks(world, at, back, n, core);
                            self.vfx.necrotic_mist(world, at, 0.65, core, 0.7);
                            if let Some(ent) = to_anim {
                                self.vfx.pulse_body(
                                    world,
                                    BodyFx::veins(ent, core).amount(0.8),
                                    1.6,
                                );
                            }
                            if mine && e.amount > 0 {
                                self.float(
                                    origin + Vec3::Y * 0.6,
                                    format!("+{}", e.amount),
                                    ui,
                                    false,
                                );
                            }
                        }
                        Element::Lightning => {
                            self.vfx.lightning_beam(
                                world,
                                origin,
                                at,
                                core,
                                edge,
                                (e.tick as u32) ^ e.to.0,
                            );
                            impact(world, at, core, 0.6);
                            if e.amount > 0 {
                                self.float(
                                    at + Vec3::Y * 0.4,
                                    format!("{}", e.amount),
                                    ui,
                                    e.defeat,
                                );
                            }
                        }
                        Element::Psychic => {
                            rings(world, at + Vec3::Y * 1.0, core, 0.6);
                            self.float(at + Vec3::Y * 1.1, "Confused!".into(), ui, false);
                        }
                        Element::None => {}
                    }
                }
                FxKind::Burn => {
                    let el = Element::from_code(e.element);
                    let el = if el == Element::None {
                        Element::Fire
                    } else {
                        el
                    };
                    let (core, _) = element_colours(el);
                    sparks(world, at, Vec3::Y, 6, core);
                    self.vfx.fire_burst(world, at, 0.42, 0.45);
                    if let Some(ent) = to_anim {
                        self.vfx
                            .pulse_body(world, BodyFx::char(ent).amount(0.85), 1.5);
                    }
                    if e.amount > 0 && (mine || on_me) {
                        self.float(
                            at + Vec3::Y * 0.3,
                            format!("{}", e.amount),
                            egui::Color32::from_rgb(255, 150, 60),
                            e.defeat,
                        );
                    }
                }
                FxKind::Buff => {
                    let (core, _) = fx_colours(e);
                    // A toggle switched off shows nothing but the words.
                    let toggle = fx_def(e).toggle;
                    let on = !toggle || e.knock;
                    if on {
                        shell(world, at, core, 40);
                        if let Some(ent) = to_anim {
                            self.vfx.pulse_body(
                                world,
                                BodyFx::glow(ent, core).amount(0.65).with_glow(1.8),
                                1.2,
                            );
                        }
                    }
                    if e.from == e.to && on {
                        self.act(e.from, "spell cast", 0.55);
                        self.play(world, |s| &s.shield, at, 0.9, 1.2);
                    }
                    if mine && e.from == e.to {
                        self.recharging(PowerId(e.theme));
                    }
                    if on_me {
                        let state = if on { "on" } else { "off" };
                        self.say(&format!("{}: {state}", fx_def(e).name));
                    }
                }
                FxKind::Bolt => {
                    let (core, edge) = fx_colours(e);
                    self.act(e.from, "spell cast", 0.55);
                    if Element::from_code(e.element) == Element::Lightning {
                        self.vfx.lightning_beam(
                            world,
                            origin,
                            at,
                            core,
                            edge,
                            (e.tick as u32) ^ e.to.0,
                        );
                    } else {
                        self.vfx
                            .energy_beam(world, origin, at, (core, edge), 0.09, 0.28);
                    }
                    impact(world, at, core, 1.2);
                    scorch(world, at, all, e.to);
                    let pitch = if alt_look(e) { 0.8 } else { 1.0 };
                    self.play(world, |s| &s.bolt, origin, 1.0, pitch);
                    self.blow(e, at, mine, on_me, fx_ui_colour(e), flinched);
                    if mine {
                        self.recharging(PowerId(e.theme));
                    }
                }
                FxKind::Hold => {
                    let (core, edge) = fx_colours(e);
                    self.act(e.from, "spell cast", 0.55);
                    self.vfx
                        .energy_beam(world, origin, at, (core, edge), 0.08, 0.3);
                    self.vfx.sigil_ring(world, at, 0.95, core, 0.04, 0.7);
                    let feet = all.iter().find(|x| x.id == e.to).map_or(at, pos);
                    self.vfx
                        .seal(world, SealArt::Ward, feet + Vec3::Y * 0.1, 1.5, core, 0.9);
                    rings(world, at, core, 1.0);
                    self.play(world, |s| &s.bind, at, 0.9, 1.0);
                    let ui = fx_ui_colour(e);
                    self.blow(e, at, mine, on_me, ui, flinched);
                    self.float(at + Vec3::Y * 0.9, "Held!".into(), ui, false);
                    if mine {
                        self.recharging(PowerId(e.theme));
                    }
                }
                FxKind::Shield => {
                    let (core, _) = fx_colours(e);
                    shell(world, at, core, 60);
                    if e.from == e.to {
                        self.act(e.from, "spell cast", 0.55);
                        self.play(world, |s| &s.shield, at, 0.9, 1.0);
                    }
                    if mine && e.from == e.to {
                        self.recharging(PowerId(e.theme));
                    }
                    if on_me {
                        self.say("Shielded: blows do half damage");
                    }
                }
                FxKind::Shockwave => {
                    let (core, edge) = fx_colours(e);
                    if e.from == e.to {
                        // The ring itself.
                        let feet = all.iter().find(|x| x.id == e.from).map_or(at, pos);
                        let rad = fx_def(e).fields.radius as f32;
                        shockwave(world, feet, core, edge, rad);
                        self.vfx.sigil_ring(
                            world,
                            feet + Vec3::Y * 0.2,
                            rad * 0.75,
                            core,
                            0.08,
                            0.45,
                        );
                        self.startles.push((feet, (rad * 2.5).max(18.0)));
                        self.act(e.from, "spell cast", 0.6);
                        self.play(
                            world,
                            |s| &s.boom,
                            feet,
                            1.0,
                            if alt_look(e) { 1.3 } else { 1.0 },
                        );
                        if mine {
                            self.shake = self.shake.max(0.8);
                            self.recharging(PowerId(e.theme));
                        }
                    } else {
                        impact(world, at, core, 0.8);
                        self.blow(e, at, mine, on_me, fx_ui_colour(e), flinched);
                    }
                }
                FxKind::Launch => {
                    // A super jump takes off: dust kicked out, a whoosh.
                    let feet = all.iter().find(|x| x.id == e.from).map_or(at, pos);
                    launch_dust(world, feet);
                    self.play(world, |s| &s.whoosh, feet, 0.9, 0.7);
                    if mine {
                        self.shake = self.shake.max(0.25);
                    }
                }
                FxKind::Landing if e.from == e.to => {
                    // A hard super-jump landing: the harder, the bigger the
                    // dust ring, the crack and the thump.
                    let fall = e.amount as f32 / 10.0;
                    let force = hw_sim::combat::landing_force(fall);
                    landing_crater(world, at, force);
                    self.vfx.smoke_plume(
                        world,
                        at + Vec3::Y * 0.35,
                        0.8 + 0.9 * force,
                        rgb(165, 155, 140),
                        0.9,
                    );
                    self.startles.push((at, 14.0 + 18.0 * force));
                    self.act(e.from, "jump land", 1.0);
                    self.play(world, |s| &s.boom, at, 0.5 + 0.5 * force, 1.4 - 0.4 * force);
                    if mine {
                        self.shake = self.shake.max(0.5 + 0.9 * force);
                    }
                }
                FxKind::Landing => {
                    // A villain caught in the stomp.
                    impact(world, at, rgb(210, 190, 150), 0.7);
                    self.blow(
                        e,
                        at,
                        mine,
                        on_me,
                        egui::Color32::from_rgb(255, 220, 140),
                        flinched,
                    );
                }
                FxKind::Lift => {
                    let (core, _) = fx_colours(e);
                    self.act(e.from, "spell cast", 0.6);
                    rise(world, at - Vec3::Y * 1.5, core);
                    self.play(world, |s| &s.whoosh, at, 0.7, 0.8);
                    if mine {
                        self.say("Press 5 again to throw it where you aim");
                    }
                }
                FxKind::Throw => {
                    self.act(e.from, "punch cross", 0.6);
                    self.play(world, |s| &s.whoosh, at, 1.0, 1.2);
                    if mine {
                        self.recharging(PowerId(e.theme));
                    }
                }
                FxKind::ThrowHit => {
                    let (core, _) = fx_colours(e);
                    impact(world, at, core, 1.4);
                    sparks(world, at, Vec3::Y, 30, rgb(255, 220, 160));
                    self.play(world, |s| &s.punch, at, 1.0, 0.7);
                    self.blow(e, at, mine, on_me, fx_ui_colour(e), flinched);
                }
                FxKind::Mend => {
                    let (core, edge) = fx_colours(e);
                    let feet = all.iter().find(|x| x.id == e.to).map_or(at, pos);
                    rise(world, feet + Vec3::Y * 0.9, core);
                    glow_at(world, at, edge, 0.6);
                    if let Some(ent) = to_anim {
                        self.vfx
                            .pulse_body(world, BodyFx::holy(ent).color(core).amount(0.85), 1.2);
                    }
                    if e.from == e.to {
                        self.act(e.from, "spell cast", 0.6);
                        self.play(world, |s| &s.chime, at, 1.0, 0.85);
                        if mine {
                            self.recharging(PowerId(e.theme));
                        }
                    } else {
                        self.vfx
                            .energy_beam(world, origin, at, (core, edge), 0.07, 0.35);
                    }
                    if (on_me || mine) && e.amount > 0 {
                        self.float(
                            at + Vec3::Y * 0.7,
                            format!("+{}", e.amount),
                            fx_ui_colour(e),
                            false,
                        );
                    }
                }
                FxKind::Beam => {
                    let (core, edge) = fx_colours(e);
                    if e.from == e.to {
                        // The beam itself, out to where it stopped: a thick
                        // core inside a wider sheath, and a volumetric flash at the end.
                        self.act(e.from, "spell cast", 0.7);
                        self.vfx
                            .energy_beam(world, origin, at, (core, edge), 0.22, 0.4);
                        self.vfx.glow_flash(world, at, 0.75, core, 0.35);
                        impact(world, at, core, 1.0);
                        let pitch = if alt_look(e) { 0.6 } else { 0.75 };
                        self.play(world, |s| &s.bolt, origin, 1.0, pitch);
                        if mine {
                            self.shake = self.shake.max(0.3);
                            self.recharging(PowerId(e.theme));
                        }
                    } else {
                        impact(world, at, core, 1.1);
                        scorch(world, at, all, e.to);
                        self.blow(e, at, mine, on_me, fx_ui_colour(e), flinched);
                    }
                }
                FxKind::MeteorCall => {
                    // A target ring on the ground and a glint high above.
                    let (core, edge) = fx_colours(e);
                    self.act(e.from, "spell cast", 0.6);
                    let r = fx_def(e).fields.radius as f32;
                    let delay = fx_def(e).fields.delay as f32;
                    let ring = Decal::new(DecalKind::Power, at + Vec3::Y * 0.2, Vec3::Y, r * 2.0)
                        .tint(edge)
                        .emission(3.0)
                        .depth(1.5)
                        .lifetime(delay + 0.2)
                        .fade(0.1, 0.2);
                    let _ = world.spawn_decal(ring);
                    self.vfx
                        .sigil_ring(world, at + Vec3::Y * 0.15, r, edge, 0.09, delay + 0.15);
                    // A target sight painted on the street.
                    self.vfx.seal(
                        world,
                        SealArt::Mark,
                        at + Vec3::Y * 0.2,
                        r * 0.94,
                        core,
                        delay + 0.15,
                    );
                    rings(world, at + Vec3::Y * 0.4, core, r / 2.0);
                    glow_at(world, at + Vec3::Y * 40.0, core, 1.5);
                    self.play(world, |s| &s.charge, at, 1.0, 0.6);
                    if mine {
                        self.recharging(PowerId(e.theme));
                    }
                }
                FxKind::Meteor => {
                    let (core, edge) = fx_colours(e);
                    if e.from == e.to {
                        // The strike: a column from the sky, a ring over the
                        // ground, rolling fire and a smoke plume.
                        let top = at + Vec3::Y * 45.0;
                        self.vfx
                            .energy_beam(world, top, at, (core, edge), 0.55, 0.5);
                        self.vfx.fire_burst(world, at + Vec3::Y * 0.8, 2.2, 1.1);
                        self.vfx
                            .smoke_plume(world, at + Vec3::Y * 1.4, 2.6, rgb(55, 50, 48), 1.8);
                        self.startles.push((at, 36.0));
                        shockwave(world, at, core, edge, fx_def(e).fields.radius as f32);
                        impact(world, at + Vec3::Y * 0.5, core, 2.4);
                        self.play(world, |s| &s.boom, at, 1.0, 0.7);
                        self.shake = self.shake.max(if mine { 1.0 } else { 0.5 });
                    } else {
                        impact(world, at, core, 0.9);
                        self.blow(e, at, mine, on_me, fx_ui_colour(e), flinched);
                    }
                }
                FxKind::Nova => {
                    let (core, edge) = fx_colours(e);
                    if e.from == e.to {
                        let feet = all.iter().find(|x| x.id == e.from).map_or(at, pos);
                        let r = fx_def(e).fields.radius as f32;
                        // A small sun, rolling fire and shimmer, then two rings racing out.
                        impact(world, feet + Vec3::Y * 1.2, core, 4.0);
                        self.vfx.fire_burst(world, feet + Vec3::Y * 1.1, 2.0, 0.9);
                        self.startles.push((feet, (r * 2.8).max(28.0)));
                        level_burst(world, feet);
                        shockwave(world, feet, core, edge, r);
                        shockwave(world, feet, edge, core, r * 0.6);
                        self.act(e.from, "spell cast", 0.9);
                        self.play(world, |s| &s.boom, feet, 1.0, 0.55);
                        self.play(world, |s| &s.boom, feet, 0.7, 0.8);
                        if mine {
                            self.shake = self.shake.max(1.2);
                            self.recharging(PowerId(e.theme));
                        } else {
                            self.shake = self.shake.max(0.5);
                        }
                    } else {
                        impact(world, at, core, 1.0);
                        self.blow(e, at, mine, on_me, fx_ui_colour(e), flinched);
                    }
                }
                FxKind::Freeze => {
                    let (core, edge) = fx_colours(e);
                    if e.from == e.to {
                        // The cone, out to where it stopped.
                        self.act(e.from, "spell cast", 0.6);
                        // Each cone is drawn as what it is made of: rays,
                        // frost, or the dark of a siphon.
                        let widen = fx_def(e).fields.radius as f32;
                        let pitch = if alt_look(e) { 0.85 } else { 1.0 };
                        match fx_def(e).noun {
                            "frost" => {
                                crate::powerfx::frost_cone(world, origin, at, core, edge, widen);
                                self.vfx.frost_burst(
                                    world,
                                    origin.lerp(at, 0.55),
                                    (origin.distance(at) * 0.22).clamp(0.7, 2.0),
                                    0.9,
                                );
                                self.play(world, |s| &s.freeze, origin, 1.0, pitch);
                            }
                            "void" | "gravity" | "curse" | "spirit" => {
                                crate::powerfx::siphon_cone(world, origin, at, core, edge, widen);
                                self.play(world, |s| &s.whoosh, origin, 0.9, 0.55 * pitch);
                                self.play(world, |s| &s.hum, origin, 0.7, 0.7);
                            }
                            _ => {
                                crate::powerfx::ray_cone(world, origin, at, core, edge, widen);
                                self.play(world, |s| &s.ray, origin, 1.0, 1.25 * pitch);
                            }
                        }
                        if mine {
                            self.recharging(PowerId(e.theme));
                        }
                    } else {
                        let frost = fx_def(e).noun == "frost";
                        if frost {
                            crate::powerfx::chill(world, at);
                        } else {
                            impact(world, at, core, 0.7);
                        }
                        let ui = fx_ui_colour(e);
                        self.blow(e, at, mine, on_me, ui, flinched);
                        if e.knock && frost {
                            self.float(at + Vec3::Y * 0.9, "Frozen!".into(), ui, false);
                        }
                    }
                }
                FxKind::Combo => self.combo(world, e, at, origin, mine, to_anim),
                FxKind::Shatter => {
                    crate::powerfx::shatter(world, at);
                    self.play(world, |s| &s.shatter, at, 1.0, 1.0);
                    self.float(
                        at + Vec3::Y * 1.1,
                        "Shattered!".into(),
                        egui::Color32::from_rgb(200, 240, 255),
                        false,
                    );
                }
                FxKind::TeleportOut | FxKind::TeleportIn => {
                    let (core, edge) = fx_colours(e);
                    let arriving = e.kind == FxKind::TeleportIn;
                    crate::powerfx::teleport(world, at, core, edge, arriving);
                    if arriving {
                        self.play(
                            world,
                            |s| &s.teleport,
                            at,
                            1.0,
                            if alt_look(e) { 0.8 } else { 1.0 },
                        );
                        if mine {
                            self.recharging(PowerId(e.theme));
                        }
                    }
                }
                FxKind::Bubble => {
                    let gold = alt_look(e);
                    let (core, edge) = fx_colours(e);
                    self.act(e.from, "spell cast", 0.6);
                    self.vfx.energy_beam(
                        world,
                        origin,
                        at + Vec3::Y * 1.0,
                        (core, edge),
                        0.08,
                        0.32,
                    );
                    // Who goes in is the rescue's (see `Radio::into_bubble`).
                    if let Some(key) = self.bubbles.start(world, at, gold, e.from.0) {
                        self.bubbled.push((key, at, e.defeat));
                    }
                    self.play(world, |s| &s.bubble, at, 1.0, if gold { 0.85 } else { 1.0 });
                    if mine {
                        self.recharging(PowerId(e.theme));
                        self.say(if e.defeat {
                            "Off to the ambulance!"
                        } else {
                            "Floated to safety!"
                        });
                    }
                }
                FxKind::BubbleLand => {
                    self.bubbles.land(e.from.0, at);
                }
                FxKind::SidekickCall => {
                    let (core, edge) = fx_colours(e);
                    if e.from == e.to {
                        // Called: it beams in at the hero's side.
                        self.act(e.from, "spell cast", 0.5);
                        crate::powerfx::teleport(world, at, core, edge, true);
                        self.play(world, |s| &s.robot, at, 1.0, 1.0);
                        if mine {
                            self.recharging(PowerId(e.theme));
                        }
                    } else if all
                        .iter()
                        .any(|x| x.id == e.to && x.kind == EntityKind::Sidekick)
                        && at.distance(all.iter().find(|x| x.id == e.to).map_or(at, pos)) > 3.0
                    {
                        // Sent at a villain: a cheerful beep from the hero.
                        self.play(world, |s| &s.robot, at, 0.6, 1.25);
                    } else {
                        // Beamed back to its hero's side.
                        crate::powerfx::teleport(world, at, core, edge, true);
                        self.play(world, |s| &s.teleport, at, 0.6, 1.3);
                    }
                }
                FxKind::Hypno => {
                    let (core, edge) = fx_colours(e);
                    self.act(e.from, "spell cast", 0.6);
                    self.vfx.hypno_beam(world, origin, at, core, edge);
                    crate::powerfx::spiral(world, at + Vec3::Y * 0.9, core, edge, 1.0);
                    self.play(
                        world,
                        |s| &s.hypno,
                        at,
                        1.0,
                        if alt_look(e) { 1.2 } else { 1.0 },
                    );
                    let ui = fx_ui_colour(e);
                    self.float(at + Vec3::Y * 1.0, "Hypnotised!".into(), ui, false);
                    if mine {
                        self.recharging(PowerId(e.theme));
                        if self.target == Some(e.to) {
                            self.target = None;
                        }
                    }
                }
                FxKind::Block => {
                    // Clang: the blow glances off the shield.
                    sparks(
                        world,
                        at,
                        (origin - at).normalize_or_zero(),
                        30,
                        rgb(220, 235, 255),
                    );
                    self.play(world, |s| &s.punch, at, 1.0, 1.7);
                    self.play(world, |s| &s.shield, at, 0.6, 1.4);
                    self.float(
                        at + Vec3::Y * 0.5,
                        "Blocked!".into(),
                        egui::Color32::from_rgb(200, 215, 235),
                        mine,
                    );
                    if mine && !self.told_shield {
                        self.told_shield = true;
                        self.note = Some((
                            "The shield stops blows from afar: get in close, or go round it".into(),
                            5.0,
                        ));
                    }
                }
                FxKind::Lob => {
                    // A bomb lobbed high, and a red ring where it will burst.
                    self.act(e.from, "hook", 0.8);
                    let flight = e.amount as f32 / 1000.0;
                    let ring = Decal::new(
                        DecalKind::Power,
                        at + Vec3::Y * 0.2,
                        Vec3::Y,
                        hw_sim::combat::BOMB_AREA as f32 * 2.0,
                    )
                    .tint(rgb(255, 70, 40))
                    .emission(4.0)
                    .depth(1.5)
                    .lifetime(flight + 0.1)
                    .fade(0.15, 0.1);
                    let _ = world.spawn_decal(ring);
                    rings(world, at + Vec3::Y * 0.3, rgb(255, 90, 50), 0.8);
                    self.play(world, |s| &s.whoosh, origin, 0.8, 0.8);
                    if let Ok(ent) = world.place(
                        crate::factionview::bomb_mesh(),
                        Place::new(origin.x, origin.y, origin.z),
                    ) {
                        self.lobs.push(Lobbed {
                            ent,
                            from: origin,
                            to: at + Vec3::Y * 0.15,
                            age: 0.0,
                            flight,
                        });
                    }
                    if on_me {
                        self.say("Bomb! Step out of the red ring");
                    }
                }
                FxKind::Bomb => {
                    let fire = rgb(255, 140, 50);
                    if e.from == e.to {
                        impact(world, at + Vec3::Y * 0.5, fire, 2.0);
                        self.vfx.fire_burst(world, at + Vec3::Y * 0.6, 1.4, 0.7);
                        self.vfx
                            .smoke_plume(world, at + Vec3::Y * 1.0, 1.8, rgb(50, 46, 44), 1.5);
                        self.startles.push((at, 24.0));
                        shockwave(
                            world,
                            at,
                            fire,
                            rgb(255, 220, 120),
                            hw_sim::combat::BOMB_AREA as f32,
                        );
                        let d = Decal::new(DecalKind::Scorch, at + Vec3::Y * 0.2, Vec3::Y, 2.4)
                            .angle((at.x * 5.0 + at.z * 3.0).sin() * 3.0)
                            .depth(1.0)
                            .opacity(0.85)
                            .lifetime(25.0)
                            .fade(0.0, 4.0);
                        let _ = world.spawn_decal(d);
                        self.play(world, |s| &s.boom, at, 1.0, 1.25);
                        let near = me
                            .and_then(|m| all.iter().find(|x| x.id == m))
                            .is_some_and(|m| pos(m).distance(at) < 12.0);
                        if near {
                            self.shake = self.shake.max(0.6);
                        }
                    } else {
                        self.blow(
                            e,
                            at,
                            mine,
                            on_me,
                            egui::Color32::from_rgb(255, 150, 60),
                            flinched,
                        );
                    }
                }
                FxKind::Patch => {
                    // The orderly's mending ray: green, and health back.
                    let green = rgb(120, 255, 160);
                    self.act(e.from, "pistol shoot", 0.5);
                    self.vfx
                        .energy_beam(world, origin, at, (green, rgb(220, 255, 230)), 0.06, 0.3);
                    if let Some(ent) = to_anim {
                        self.vfx.pulse_body(
                            world,
                            BodyFx::holy(ent).color(green).amount(0.75),
                            1.1,
                        );
                    }
                    rings(world, at, green, 0.7);
                    self.play(world, |s| &s.chime, at, 0.7, 1.5);
                    if e.amount > 0 {
                        self.float(
                            at + Vec3::Y * 0.4,
                            format!("+{}", e.amount),
                            egui::Color32::from_rgb(120, 240, 150),
                            false,
                        );
                    }
                }
                FxKind::GateMark => {
                    self.act(e.from, "spell cast", 0.8);
                    self.gates.mark(world, at);
                    self.vfx.energy_beam(
                        world,
                        origin,
                        at + Vec3::Y * 0.2,
                        (crate::gateview::teal(), crate::gateview::violet()),
                        0.08,
                        0.4,
                    );
                    self.play(world, |s| &s.chime, at, 1.0, 0.7);
                    self.play(world, |s| &s.teleport, at, 0.6, 0.6);
                    if mine {
                        self.recharging(PowerId(e.theme));
                        self.say("Portal home marked");
                    }
                }
                FxKind::GateOpen => {
                    self.act(e.from, "spell cast", 0.8);
                    let yaw = hw_sim::gates::turns_yaw(e.amount) as f32;
                    self.gates.tear_open(world, at, yaw, 1.0);
                    self.play(world, |s| &s.hum, at, 1.0, 0.55);
                    self.play(world, |s| &s.teleport, at, 1.0, 0.7);
                    if mine {
                        self.recharging(PowerId(e.theme));
                    }
                }
                FxKind::GateShut => {
                    let yaw = hw_sim::gates::turns_yaw(e.amount) as f32;
                    self.gates.shut(world, at, yaw);
                    self.play(world, |s| &s.whoosh, at, 0.8, 0.6);
                }
                FxKind::GateCross => {
                    self.gates.cross(world, at);
                    self.play(world, |s| &s.teleport, at, 0.8, 1.25);
                    self.play(world, |s| &s.whoosh, at, 0.6, 1.4);
                    if on_me {
                        let turn = hw_sim::gates::turns_yaw(e.amount).to_degrees() as f32;
                        self.gate_turn = Some(self.gate_turn.unwrap_or(0.0) + turn);
                    }
                }
                FxKind::Fizzle => {
                    if PowerId(e.theme) == PowerId::GATE_OPEN
                        && matches!(e.amount & 0xff, fizzle::NO_ROOM | fizzle::NO_HOME)
                    {
                        self.gates.fizzle(world, at);
                        self.play(world, |s| &s.hum, at, 0.7, 0.4);
                    }
                    // A power we asked for did not fire: say why.
                    // A punch at nobody is silent.
                    let silent =
                        PowerId(e.theme) == PowerId::STRIKE && e.amount & 0xff == fizzle::NO_TARGET;
                    if on_me && !silent && powers::get(PowerId(e.theme)).is_some() {
                        let text = fizzle_text(PowerId(e.theme), e.amount & 0xff);
                        self.log_fizzle(&text, e, me, all);
                        self.say(&text);
                    }
                }
                // Finds and runs: `exploreview` shows them.
                FxKind::Sight | FxKind::Course => {}
                FxKind::Drop => {
                    // An augment for our hero: it flies over, with a
                    // chime that is deeper and fuller the better it is.
                    if on_me {
                        let augment = hw_net::Augment {
                            effect: e.theme,
                            percent: (e.amount & 0xff) as u8,
                            grade: (e.amount >> 8) as u8,
                        };
                        self.pickups.push(Pickup {
                            from: at,
                            augment,
                            age: 0.0,
                            traded: e.defeat,
                        });
                        let (volume, pitch) = match augment.grade {
                            0 => (0.7, 1.45),
                            1 => (0.9, 1.15),
                            _ => (1.0, 0.8),
                        };
                        self.play(world, |s| &s.chime, at, volume, pitch);
                        if augment.grade >= 2 {
                            self.play(world, |s| &s.chime, at, 0.8, 1.2);
                        }
                    }
                }
                FxKind::Loot => {
                    if e.amount == 0 {
                        self.loot.remove(&e.from);
                    } else {
                        self.loot.insert(e.from, e.amount);
                    }
                }
                FxKind::CitySaved => {
                    // A city event is won: everyone who fought is thanked.
                    if on_me {
                        self.float(
                            at + Vec3::Y * 1.3,
                            "The city is saved!".into(),
                            egui::Color32::from_rgb(255, 220, 110),
                            true,
                        );
                        self.note =
                            Some((format!("The city thanks you. +{} karma", e.amount), 6.0));
                        self.play(world, |s| &s.chime, at, 0.9, 0.9);
                    }
                }
                FxKind::Bill => {
                    // The town sends the bill for what the hero broke.
                    if on_me {
                        let (float, note) = bill_words(e.amount, e.theme, e.knock);
                        self.float(
                            at + Vec3::Y * 1.3,
                            float,
                            egui::Color32::from_rgb(255, 120, 90),
                            true,
                        );
                        self.note = Some((note, 6.0));
                        self.play(world, |s| &s.chime, at, 0.8, 0.5);
                    }
                }
                FxKind::Careful => {
                    // The fight is won and the street still stands.
                    if on_me {
                        self.float(
                            at + Vec3::Y * 1.3,
                            "Careful work!".into(),
                            egui::Color32::from_rgb(140, 230, 170),
                            true,
                        );
                        self.note = Some((
                            format!("Careful work: the street is spared. +{} karma", e.amount),
                            4.0,
                        ));
                        self.play(world, |s| &s.chime, at, 0.7, 1.1);
                    }
                }
                FxKind::HypnoEnd => {
                    self.float(
                        at + Vec3::Y * 1.0,
                        "Snaps out of it!".into(),
                        egui::Color32::from_rgb(255, 170, 120),
                        false,
                    );
                }
                FxKind::Warn => {
                    // A gang warns a hero off its turf: everyone near hears it.
                    let lines = hw_sim::combat::EnemyKind::from_entity(
                        all.iter()
                            .find(|x| x.id == e.from)
                            .map_or(EntityKind::Hero, |x| x.kind),
                    )
                    .map_or(&["Go away!"][..], |k| {
                        hw_sim::factions::warnings(hw_sim::factions::of_enemy(k))
                    });
                    let line = lines[(e.from.0 as usize + e.tick as usize / 7) % lines.len()];
                    let speaker = all.iter().find(|x| x.id == e.from);
                    let head = speaker.map_or(at, pos);
                    self.speech
                        .add(Speech::shout(head, line, Voice::Villain).from(e.from));
                    self.said.push(Said {
                        at: head,
                        range: chat::SHOUT_RANGE,
                        who: speaker_name(speaker, "A gang member"),
                        text: line.to_string(),
                        voice: Voice::Villain,
                    });
                    if on_me {
                        self.note = Some(("You're on their turf: back off, or fight.".into(), 3.0));
                    }
                }
                FxKind::Calmed => {
                    // Mole folk a hero talked down thank them and go home.
                    const THANKS: [&str; 3] = [
                        "You are kind, surface friend. We go home now.",
                        "The drills frightened us... thank you.",
                        "Molehaven will hear of you, friend.",
                    ];
                    let line = THANKS[(e.from.0 as usize + e.tick as usize / 7) % THANKS.len()];
                    let speaker = all.iter().find(|x| x.id == e.from);
                    let head = speaker.map_or(at, pos);
                    self.speech
                        .add(Speech::say(head, line, Voice::Folk).from(e.from));
                    self.said.push(Said {
                        at: head,
                        range: chat::SAY_RANGE,
                        who: speaker_name(speaker, "A mole person"),
                        text: line.to_string(),
                        voice: Voice::Folk,
                    });
                    if on_me {
                        self.note = Some(("Molehaven likes you better now.".into(), 4.0));
                    }
                }
                FxKind::Thanked => {
                    // Someone saved (a mugging's victim, captives) thanks
                    // their hero, a hand on the heart, before going.
                    const THANKS: [&str; 6] = [
                        "Thank you, hero! I was so scared!",
                        "You showed those hoods! Thank you!",
                        "Gee whiz, thanks! I'll tell everyone about you!",
                        "My hero! Thank you so much!",
                        "They took nothing, thanks to you. Bless you!",
                        "Swell work! This town's lucky to have you.",
                    ];
                    let line = THANKS[e.amount as usize % THANKS.len()];
                    let speaker = all.iter().find(|x| x.id == e.from);
                    let head = speaker.map_or(at, pos);
                    self.act(e.from, "thanks", hw_sim::incidents::THANK_SECONDS as f32);
                    self.speech
                        .add(Speech::say(head, line, Voice::Folk).from(e.from));
                    self.said.push(Said {
                        at: head,
                        range: chat::SAY_RANGE,
                        who: speaker_name(speaker, "A townsperson"),
                        text: line.to_string(),
                        voice: Voice::Folk,
                    });
                    if on_me {
                        self.note = Some(("They're grateful.".into(), 3.0));
                    }
                }
                FxKind::Tip => {
                    // One of Hero Hall's heroes gives a newcomer a tip.
                    let who = all
                        .iter()
                        .find(|x| x.id == e.from)
                        .and_then(|x| x.mount)
                        .map_or(0, |m| m.1 as usize);
                    let name = hw_sim::npcheroes::NAMES[who % hw_sim::npcheroes::NAMES.len()];
                    let tip =
                        hw_sim::npcheroes::TIPS[e.amount as usize % hw_sim::npcheroes::TIPS.len()];
                    let head = all.iter().find(|x| x.id == e.from).map_or(at, pos);
                    self.speech
                        .add(Speech::say(head, format!("{name}: {tip}"), Voice::Ally).from(e.from));
                    self.said.push(Said {
                        at: head,
                        range: chat::SAY_RANGE,
                        who: name.to_string(),
                        text: tip.to_string(),
                        voice: Voice::Ally,
                    });
                    if on_me {
                        self.note = Some((format!("{name}: {tip}"), 7.0));
                    }
                }
                FxKind::Karma => {
                    if on_me {
                        self.float(
                            at + Vec3::Y * 0.6,
                            format!("+{} karma", e.amount),
                            egui::Color32::from_rgb(200, 160, 255),
                            false,
                        );
                    }
                }
                FxKind::LevelUp => {
                    // The level-up moment: a golden column and a fanfare.
                    let feet = all.iter().find(|x| x.id == e.to).map_or(at, pos);
                    level_burst(world, feet);
                    if on_me {
                        self.play(world, |s| &s.fanfare, feet, 1.0, 1.0);
                        self.shake = self.shake.max(0.4);
                    } else {
                        self.play(world, |s| &s.chime, feet, 0.8, 1.2);
                        self.float(
                            feet + Vec3::Y * 2.4,
                            format!("Level {}!", e.amount),
                            egui::Color32::from_rgb(255, 210, 80),
                            true,
                        );
                    }
                }
                FxKind::PunchWindup => {
                    // The telegraph: a wide hook you can see coming.
                    self.act(e.from, "hook", 0.95);
                }
                FxKind::Punch => {
                    if e.amount > 0 {
                        sparks(
                            world,
                            at,
                            (at - origin).normalize_or_zero(),
                            14,
                            rgb(255, 200, 150),
                        );
                        self.play(world, |s| &s.punch, at, 0.9, 0.8);
                        self.blow(
                            e,
                            at,
                            false,
                            on_me,
                            egui::Color32::from_rgb(255, 90, 70),
                            flinched,
                        );
                    } else {
                        self.play(world, |s| &s.whoosh, at, 0.4, 1.6);
                    }
                }
                FxKind::RayWindup => {
                    self.act(e.from, "pistol aim", 0.75);
                    glow_at(world, origin, rgb(150, 255, 120), 0.25);
                    self.play(world, |s| &s.charge, origin, 0.6, 1.0);
                }
                FxKind::Ray => {
                    self.act(e.from, "pistol shoot", 0.65);
                    let to = if e.amount > 0 {
                        at
                    } else {
                        // A miss sails past.
                        at + (at - origin).normalize_or_zero() * 6.0 + Vec3::Y * 0.6
                    };
                    self.vfx.energy_beam(
                        world,
                        origin,
                        to,
                        (rgb(170, 255, 110), rgb(60, 200, 40)),
                        0.065,
                        0.25,
                    );
                    if e.amount > 0 {
                        impact(world, at, rgb(170, 255, 120), 0.7);
                        self.blow(
                            e,
                            at,
                            false,
                            on_me,
                            egui::Color32::from_rgb(255, 90, 70),
                            flinched,
                        );
                    }
                    self.play(world, |s| &s.ray, origin, 0.8, 1.0);
                }
                FxKind::Revived => {
                    rise(world, at, rgb(255, 220, 120));
                    self.play(world, |s| &s.chime, at, 1.0, 1.0);
                    self.float(
                        at + Vec3::Y,
                        "Revived!".into(),
                        egui::Color32::from_rgb(255, 220, 120),
                        true,
                    );
                }
                FxKind::Lifted => {
                    self.play(world, |s| &s.whoosh, at, 0.8, 1.0);
                }
                FxKind::Admitted => {
                    // Set down at the hospital: into a recovery pod.
                    rise(world, at, rgb(120, 255, 200));
                    self.play(world, |s| &s.chime, at, 0.7, 0.8);
                    if on_me || mine {
                        self.say("Into a recovery pod at Aether Mercy");
                    }
                }
                FxKind::Healed => {
                    rise(world, at, rgb(140, 255, 170));
                    self.play(world, |s| &s.chime, at, 1.0, 1.25);
                    if on_me || mine {
                        self.say("Patched up at the hospital");
                    }
                }
                // The machines' and bosses' blows on heroes: numbers and a
                // shake here, the big effects in `robotview`.
                FxKind::Shell
                | FxKind::Stomp
                | FxKind::Pulse
                | FxKind::Leap
                | FxKind::Charge
                | FxKind::Lance
                | FxKind::Smash
                    if e.from != e.to && e.amount > 0 =>
                {
                    self.blow(
                        e,
                        at,
                        false,
                        on_me,
                        egui::Color32::from_rgb(255, 90, 70),
                        flinched,
                    );
                }
                FxKind::LeapWindup => self.act(e.from, "jump start", 0.9),
                FxKind::ShellWindup
                | FxKind::Shell
                | FxKind::StompWindup
                | FxKind::Stomp
                | FxKind::PulseWindup
                | FxKind::Pulse
                | FxKind::Leap
                | FxKind::PartBroken
                | FxKind::Rise
                | FxKind::Kneel
                | FxKind::ChargeWindup
                | FxKind::Charge
                | FxKind::LanceWindup
                | FxKind::Lance
                | FxKind::SmashWindup
                | FxKind::Smash
                | FxKind::Overload => {}
            }
        }
    }

    /// A blow landed: numbers, shake, hit-stop, the hit reaction.
    fn blow(
        &mut self,
        e: &Fx,
        at: Vec3,
        mine: bool,
        on_me: bool,
        colour: egui::Color32,
        flinched: bool,
    ) {
        if e.amount > 0 {
            self.float(
                at + Vec3::Y * 0.4,
                format!("{}", e.amount),
                colour,
                e.defeat,
            );
        }
        if e.defeat && mine {
            self.float(
                at + Vec3::Y * 1.0,
                "Defeated!".into(),
                egui::Color32::from_rgb(255, 210, 80),
                true,
            );
        }
        if mine {
            self.shake = self.shake.max(if e.knock { 0.55 } else { 0.3 });
        }
        if on_me {
            self.shake = self.shake.max(0.5);
            self.hurt = 1.0;
        }
        // Hit-stop: the struck and the striker freeze for a heartbeat.
        let stop = if e.knock || e.defeat { 0.09 } else { 0.06 };
        self.hitstop.insert(e.to, stop);
        self.hitstop.insert(e.from, stop);
        if !flinched && !e.knock && !e.defeat && !self.actions.contains_key(&e.to) {
            self.act(e.to, "hit to chest", 0.4);
        }
    }

    /// `HW_COMBO_SHOW=<combo code>` (screenshots): the combo goes off, on
    /// the screen only, at the nearest villain to `eye` in `all`.
    pub fn show_combo(&mut self, world: &mut World, code: u8, eye: Vec3, all: &[EntityState]) {
        let near = all
            .iter()
            .filter(|e| e.kind.is_enemy())
            .min_by(|a, b| pos(a).distance(eye).total_cmp(&pos(b).distance(eye)));
        let Some(v) = near else { return };
        let at = pos(v) + Vec3::Y * 1.1;
        let e = Fx {
            tick: 0,
            kind: FxKind::Combo,
            from: v.id,
            to: v.id,
            at: at.to_array(),
            amount: 64,
            knock: false,
            defeat: false,
            theme: 0,
            element: code,
        };
        self.combo(world, &e, at, eye, true, None);
        // Its name stays up (a screenshot's frames can be seconds apart).
        self.combo_calls.retain(|c| c.2.is_finite());
        if let Some(c) = self.combo_calls.last_mut() {
            c.2 = f32::NEG_INFINITY;
        }
    }

    /// A power combo went off (see `hw_sim::combos`): both its elements
    /// burst at the villain, its name pops up as a comic burst, and the
    /// hero who set it off reads what it did.
    fn combo(
        &mut self,
        world: &mut World,
        e: &Fx,
        at: Vec3,
        origin: Vec3,
        mine: bool,
        to_anim: Option<EntityId>,
    ) {
        use hw_sim::combos::{Combo, SPLASH};
        let Some(combo) = Combo::from_code(e.element) else {
            return;
        };
        let (a, b) = combo.elements();
        let ui = uikit::mix(element_ui_colour(a), element_ui_colour(b), 0.5);
        // Health or energy back is the heroes', not a wound.
        let gives = matches!(combo, Combo::SoulArc | Combo::Leech | Combo::Brainstorm);
        if e.theme == SPLASH {
            // A villain it reached besides: a small burst and the number.
            impact(world, at, element_colours(b).0, 0.8);
            if e.amount > 0 {
                self.float(at + Vec3::Y * 0.4, format!("{}", e.amount), ui, e.defeat);
            }
            return;
        }
        self.element_burst(world, a, at, origin, to_anim, e.tick as u32 ^ e.to.0);
        if b != a {
            self.element_burst(world, b, at, origin, to_anim, e.tick as u32 ^ e.to.0 ^ 77);
        }
        rings(world, at, element_colours(a).0, 1.6);
        match combo {
            Combo::FlashFreeze | Combo::DeepFreeze | Combo::BrainFreeze | Combo::Frostbite => {
                self.play(world, |s| &s.freeze, at, 1.0, 0.9)
            }
            Combo::Overload | Combo::Superconduct | Combo::ArcStorm => {
                self.play(world, |s| &s.bolt, at, 1.0, 0.7)
            }
            Combo::SoulArc | Combo::Leech | Combo::Brainstorm => {
                self.play(world, |s| &s.chime, at, 0.9, 1.25)
            }
            Combo::Panic | Combo::Dread | Combo::MindQuake | Combo::Daze => {
                self.play(world, |s| &s.whoosh, at, 1.0, 0.7)
            }
            _ => self.play(world, |s| &s.boom, at, 0.8, 1.35),
        }
        self.combo_calls.push((at + Vec3::Y * 1.5, combo, 0.0));
        if e.amount > 0 {
            if gives {
                if mine {
                    self.float(origin + Vec3::Y * 0.6, format!("+{}", e.amount), ui, false);
                }
            } else {
                self.float(at + Vec3::Y * 0.4, format!("{}", e.amount), ui, e.defeat);
            }
        }
        if mine {
            self.shake = self.shake.max(0.6);
            self.note = Some((format!("{}: {}.", combo.name(), combo.blurb()), 4.0));
        }
    }

    /// An element going off at `at` in a combo: its own burst, much
    /// bigger than the touch it leaves on every blow.
    fn element_burst(
        &mut self,
        world: &mut World,
        el: Element,
        at: Vec3,
        origin: Vec3,
        body: Option<EntityId>,
        seed: u32,
    ) {
        let (core, edge) = element_colours(el);
        match el {
            Element::None => {}
            Element::Fire => {
                sparks(world, at, Vec3::Y, 40, core);
                self.vfx.fire_burst(world, at, 1.5, 0.9);
                if let Some(ent) = body {
                    self.vfx
                        .pulse_body(world, BodyFx::char(ent).amount(0.9), 2.0);
                }
            }
            Element::Frost => {
                sparks(world, at, Vec3::Y, 24, core);
                self.vfx.frost_burst(world, at, 1.5, 1.0);
            }
            Element::Energy => {
                impact(world, at, core, 1.8);
                self.vfx.glow_flash(world, at, 1.4, core, 0.45);
            }
            Element::Necrotic => {
                sparks(world, at, (origin - at).normalize_or_zero(), 30, core);
                self.vfx.necrotic_mist(world, at, 1.6, core, 1.1);
                if let Some(ent) = body {
                    self.vfx
                        .pulse_body(world, BodyFx::veins(ent, core).amount(0.9), 2.0);
                }
            }
            Element::Lightning => {
                // Arcs out of the villain to every side.
                for k in 0..5u32 {
                    let a = k as f32 * std::f32::consts::TAU / 5.0 + (seed % 7) as f32;
                    let to =
                        at + Vec3::new(a.cos() * 2.4, 0.9 - 0.5 * (k % 3) as f32, a.sin() * 2.4);
                    self.vfx
                        .lightning_beam(world, at, to, core, edge, seed.wrapping_add(k));
                }
                impact(world, at, core, 1.2);
            }
            Element::Psychic => {
                crate::powerfx::spiral(world, at + Vec3::Y * 0.5, core, edge, 1.6);
                glow_at(world, at, edge, 0.9);
            }
        }
    }

    fn recharging(&mut self, p: PowerId) {
        let haste = if self.rallied {
            hw_sim::combat::RALLY_HASTE
        } else {
            1.0
        };
        if powers::get(p).is_some() {
            self.cooldown[p.0 as usize] = (self.kit.recharge(p) / haste) as f32;
        }
    }

    fn act(&mut self, id: NetId, clip: &'static str, seconds: f32) {
        self.action_seq = self.action_seq.wrapping_add(1).max(1);
        self.actions.insert(id, (clip, seconds, self.action_seq));
    }

    fn float(&mut self, at: Vec3, text: String, colour: egui::Color32, big: bool) {
        self.floaters.push(Floater {
            at,
            text,
            colour,
            age: 0.0,
            big,
            life: 1.3,
            rise: 0.9,
        });
    }

    /// Words our hero says (`head`: where they stand), in a bubble over
    /// their head.
    pub fn speech(&mut self, head: Vec3, text: &str) {
        self.speech.add(Speech::say(head, text, Voice::Me));
    }

    /// Words someone says (`head`: where they stand), in a bubble over
    /// their head.
    pub fn say_at(&mut self, head: Vec3, text: &str, voice: Voice) {
        self.speech.add(Speech::say(head, text, voice));
    }

    /// Words someone shouts ("Stop, thief!"): a spiky burst over their head.
    pub fn shout_at(&mut self, head: Vec3, text: &str, voice: Voice) {
        self.speech.add(Speech::shout(head, text, voice));
    }

    /// A line for the chat, as a bubble over the speaker (a shout when it
    /// carries as far as one).
    pub fn bubble(&mut self, said: &Said) {
        self.speech.add(Speech::of(said));
    }

    fn play(
        &mut self,
        world: &mut World,
        which: impl Fn(&Sounds) -> &Sound,
        at: Vec3,
        volume: f32,
        pitch: f32,
    ) {
        if let Some(s) = &self.sounds {
            world.play_sound(
                which(s),
                PlaySound::at(at)
                    .volume(volume)
                    .pitch(pitch)
                    .range(4.0, 90.0),
            );
        }
    }

    /// Knocks, defeats, revivals and lifts: ragdolls and cuffs follow the
    /// fighters' status. Call after the characters are drawn.
    pub fn statuses(
        &mut self,
        world: &mut World,
        all: &[EntityState],
        ents: &mut BTreeMap<NetId, (EntityId, bool)>,
    ) {
        let mut seen = Vec::new();
        for s in all {
            let Some(c) = s.combat else { continue };
            seen.push(s.id);
            let was = self
                .statuses
                .insert(s.id, c.status)
                .unwrap_or(Status::Standing);
            // Set down by the drone (in hospital, or revived): the hanging
            // pose ends. Before the body check, since the body carried off
            // was despawned and a fresh one may not be drawn yet; a pose left
            // behind would hold every later clip off for good.
            if was == Status::Carried && c.status != Status::Carried {
                self.actions.remove(&s.id);
            }
            let Some(&(e, animated)) = ents.get(&s.id) else {
                continue;
            };
            if was == c.status {
                continue;
            }
            let vel = Vec3::from(s.vel);
            let villain = s.kind.is_enemy();
            match (was, c.status) {
                (_, Status::Knocked) if animated => {
                    let knock = engine::ragdoll::Knock::new(Vec3::ZERO)
                        .velocity(vel)
                        .stay_down(true);
                    let _ = world.knock_down(e, knock);
                    self.actions.remove(&s.id);
                }
                (Status::Knocked, Status::Standing) if animated => {
                    let _ = world.set_stay_down(e, false);
                    let _ = world.get_up(e);
                }
                (Status::Down | Status::Knocked, Status::Standing) if animated => {
                    // Revived (or back from hospital): up again.
                    let _ = world.set_stay_down(e, false);
                    let _ = world.get_up(e);
                }
                (_, Status::Down) => {
                    if animated {
                        if world.ragdoll_state(e).is_some() {
                            let _ = world.set_stay_down(e, true);
                        } else {
                            let v = if vel.length() > 0.5 {
                                vel
                            } else {
                                Vec3::Y * 0.5
                            };
                            let knock = engine::ragdoll::Knock::new(Vec3::ZERO)
                                .velocity(v)
                                .stay_down(true);
                            let _ = world.knock_down(e, knock);
                        }
                    }
                    self.actions.remove(&s.id);
                    if villain {
                        // Energy cuffs: a glowing ring where they lie.
                        let p = pos(s) + Vec3::Y * 0.3;
                        let ring = Decal::new(DecalKind::Power, p, Vec3::Y, 2.2)
                            .tint(rgb(90, 220, 255))
                            .emission(3.0)
                            .depth(1.5)
                            .fade(0.3, 0.3);
                        if let Ok(id) = world.spawn_decal(ring) {
                            self.cuffs.insert(s.id, id);
                        }
                        self.float(
                            p + Vec3::Y * 1.2,
                            "Cuffed".into(),
                            egui::Color32::from_rgb(120, 220, 255),
                            false,
                        );
                    }
                }
                (_, Status::Carried) => {
                    // Off the ground: a fresh character hangs from the drone.
                    if let Some(d) = self.cuffs.remove(&s.id) {
                        world.remove_decal(d);
                    }
                    if let Some((e, _)) = ents.remove(&s.id) {
                        self.drop_gun(world, e);
                        world.despawn(e);
                    }
                    self.act(s.id, if villain { "cuffed" } else { "hover" }, 1.0e6);
                }
                _ => {}
            }
        }
        // Forget the gone.
        let gone: Vec<NetId> = self
            .statuses
            .keys()
            .filter(|id| !seen.contains(id))
            .copied()
            .collect();
        for id in gone {
            self.statuses.remove(&id);
            self.actions.remove(&id);
            if let Some(d) = self.cuffs.remove(&id) {
                world.remove_decal(d);
            }
        }
        // Drone hums follow the drones.
        let drones: Vec<&EntityState> =
            all.iter().filter(|e| e.kind == EntityKind::Drone).collect();
        for d in &drones {
            if !self.hums.contains_key(&d.id) {
                if self.sounds.is_none() {
                    self.sounds = Some(make_sounds());
                }
                if let (Some(s), Some(&(e, _))) = (&self.sounds, ents.get(&d.id)) {
                    let id = world.play_sound(
                        &s.hum,
                        PlaySound::following(e)
                            .looped()
                            .volume(0.5)
                            .range(3.0, 70.0)
                            .fade_in(0.5),
                    );
                    self.hums.insert(d.id, id);
                }
            }
        }
        let quiet: Vec<NetId> = self
            .hums
            .keys()
            .filter(|id| !drones.iter().any(|d| d.id == **id))
            .copied()
            .collect();
        for id in quiet {
            if let Some(s) = self.hums.remove(&id) {
                world.stop_sound(s, 0.4);
            }
        }
        self.vfx.sync_statuses(world, all, ents);
    }

    /// Puts a ray gun in a technician's right hand (once per character).
    pub fn arm(&mut self, world: &mut World, e: EntityId) {
        if self.guns.contains_key(&e) {
            return;
        }
        if let Ok(gun) = world.place(ray_gun(), Place::new(0.0, 0.0, 0.0)) {
            // The grip in the palm, the barrel along the fingers.
            let local = Place::new(0.0, 0.08, 0.03).with_pitch_deg(-90.0);
            let local = world.get::<crate::poses::RigModel>(e).map_or(local, |r| {
                crate::poses::hand_place_in_bone(&r.0, "hand_r", local)
            });
            if world.attach_to_bone(gun, e, "hand_r", local).is_ok() {
                self.guns.insert(e, gun);
            } else {
                world.despawn(gun);
            }
        }
    }

    /// Puts a fighter's own weapon in its right hand: a delver's pick, a
    /// pirate's cutlass, a praetorian's lance (once per character).
    pub fn wield(&mut self, world: &mut World, e: EntityId, kind: EntityKind) {
        if self.guns.contains_key(&e) {
            return;
        }
        let Some(mesh) = crate::factionview::weapon(kind) else {
            return;
        };
        if let Ok(w) = world.place(mesh, Place::new(0.0, 0.0, 0.0)) {
            let bone = crate::factionview::weapon_bone(kind);
            let local = crate::factionview::weapon_grip();
            let local = world.get::<crate::poses::RigModel>(e).map_or(local, |r| {
                crate::poses::hand_place_in_bone(&r.0, bone, local)
            });
            if world.attach_to_bone(w, e, bone, local).is_ok() {
                self.guns.insert(e, w);
            } else {
                world.despawn(w);
            }
        }
    }

    /// Puts a fighter's helmet on its head: an invader's fishbowl (once
    /// per character; nothing for everyone else).
    pub fn crown(&mut self, world: &mut World, e: EntityId, kind: EntityKind) {
        if self.hats.contains_key(&e) {
            return;
        }
        // An officer's cap, or an invader's helmet (frame and bowl).
        let (meshes, at) = if kind == EntityKind::Officer {
            let (x, y, z) = crate::policeview::CAP_AT;
            (
                vec![crate::policeview::cap()],
                Place::new(x, y, z)
                    .with_pitch_deg(crate::policeview::CAP_TIP)
                    .with_scale(crate::policeview::CAP_SIZE),
            )
        } else {
            let Some((frame, bowl)) = crate::factionview::headgear(kind) else {
                return;
            };
            (vec![frame, bowl], Place::new(0.0, 0.0, 0.0))
        };
        let at = world
            .get::<crate::poses::RigModel>(e)
            .map_or(at, |r| crate::poses::head_place_in_bone(&r.0, "head", at));
        let mut worn = Vec::new();
        for mesh in meshes {
            if let Ok(h) = world.place(mesh, Place::new(0.0, 0.0, 0.0)) {
                if world.attach_to_bone(h, e, "head", at).is_ok() {
                    worn.push(h);
                } else {
                    world.despawn(h);
                }
            }
        }
        self.hats.insert(e, worn);
    }

    /// Takes a ray gun (and a helmet) away with its technician.
    pub fn drop_gun(&mut self, world: &mut World, e: EntityId) {
        if let Some(g) = self.guns.remove(&e) {
            world.despawn(g);
        }
        for h in self.hats.remove(&e).unwrap_or_default() {
            world.despawn(h);
        }
    }

    /// Time passes: numbers rise, shakes and freezes fade, the ring under
    /// the target follows it.
    pub fn update(
        &mut self,
        world: &mut World,
        dt: f32,
        all: &[EntityState],
        me: Option<&EntityState>,
    ) {
        self.clock += dt;
        self.vfx.update(world, dt);
        // Portals: their materials made early (no hitch at the first one).
        if let Err(e) = self.gates.install(world) {
            crate::devlog::add(format!("client: portal materials: {e}"));
        }
        let eye = world.camera().eye();
        if let Err(e) = self.gates.update(world, dt, eye) {
            crate::devlog::add(format!("client: portals: {e}"));
        }
        self.shake = (self.shake - dt * 2.2).max(0.0);
        self.hurt = (self.hurt - dt * 2.0).max(0.0);
        for c in &mut self.cooldown {
            *c = (*c - dt).max(0.0);
        }
        self.recoils.retain(|_, r| {
            r.1 += dt;
            r.1 < RECOIL_SECONDS
        });
        self.hitstop.retain(|_, t| {
            *t -= dt;
            *t > 0.0
        });
        self.actions.retain(|_, a| {
            a.1 -= dt;
            a.1 > 0.0
        });
        for f in &mut self.floaters {
            f.age += dt;
            f.at.y += dt * f.rise;
        }
        self.floaters.retain(|f| f.age < f.life);
        for c in &mut self.combo_calls {
            c.2 += dt;
        }
        self.combo_calls
            .retain(|c| c.2 < crate::comboview::CALL_SECONDS);
        for p in &mut self.pickups {
            p.age += dt;
        }
        self.pickups.retain(|p| p.age < PICKUP_LIFE);
        self.speech.update(dt);
        if let Some(n) = &mut self.note {
            n.1 -= dt;
            if n.1 <= 0.0 {
                self.note = None;
            }
        }
        // Held villains stand in glowing rings; shields sparkle.
        let mut held = Vec::new();
        let mut frozen = Vec::new();
        let mut shielded = Vec::new();
        self.bubbles.update(world, dt);
        // Bombs fly their arcs and are gone when they burst (the burst is
        // the server's Bomb event).
        self.lobs.retain_mut(|l| {
            l.age += dt;
            if l.age >= l.flight {
                world.despawn(l.ent);
                return false;
            }
            let p = l.at(l.age);
            let spin = l.age * 540.0;
            let _ = world.set_place(
                l.ent,
                Place::new(p.x, p.y, p.z)
                    .with_yaw_deg(spin * 0.5)
                    .with_pitch_deg(spin),
            );
            true
        });
        self.sparkle -= dt;
        let sparkle = self.sparkle <= 0.0;
        if sparkle {
            self.sparkle = 0.25;
        }
        for e in all {
            let Some(c) = e.combat else { continue };
            if c.effects & EFFECT_HELD != 0 {
                held.push(e.id);
                if let std::collections::btree_map::Entry::Vacant(slot) = self.holds.entry(e.id) {
                    let ring = Decal::new(DecalKind::Power, pos(e) + Vec3::Y * 0.2, Vec3::Y, 1.9)
                        .tint(rgb(150, 200, 255))
                        .emission(3.5)
                        .depth(1.4)
                        .fade(0.2, 0.3);
                    if let Ok(d) = world.spawn_decal(ring) {
                        slot.insert(d);
                    }
                }
                if sparkle {
                    rings(world, pos(e) + Vec3::Y * 1.1, rgb(160, 210, 255), 0.5);
                }
            }
            // Shielded: a force field round them, and sparks off it now and then.
            if c.effects & EFFECT_SHIELD != 0 {
                shielded.push(e.id);
                let p = pos(e) + Vec3::Y * 1.0;
                let place = Place::new(p.x, p.y, p.z).with_stretch(Vec3::new(
                    SHIELD_RADIUS,
                    SHIELD_RADIUS * 1.15,
                    SHIELD_RADIUS,
                ));
                match self.shields.get(&e.id) {
                    Some(&field) => {
                        let _ = world.set_place(field, place);
                    }
                    None => {
                        if let Ok(field) = world.place(crate::powerfx::shield_sphere(), place) {
                            let _ = world.set_casts_shadow(field, false);
                            crate::powerfx::dress_field(world, field);
                            self.shields.insert(e.id, field);
                        }
                    }
                }
                if sparkle {
                    shell(world, p, rgb(140, 220, 255), 6);
                }
            }
            // Frozen solid: a block of ice round them.
            if c.effects & EFFECT_FROZEN != 0 {
                frozen.push(e.id);
                let p = pos(e);
                let yaw = (e.id.0 % 360) as f32;
                let place = Place::new(p.x, p.y, p.z).with_yaw_deg(yaw);
                match self.ices.get(&e.id) {
                    Some(&ice) => {
                        let _ = world.set_place(ice, place);
                    }
                    None => {
                        if let Ok(ice) = world.place(crate::powerfx::ice_block(), place) {
                            crate::powerfx::dress_ice(world, ice);
                            self.ices.insert(e.id, ice);
                        }
                    }
                }
            }
            if c.effects & EFFECT_CHILLED != 0 && sparkle {
                crate::powerfx::chill(world, pos(e) + Vec3::Y * 1.0);
            }
            // Hypnotised: spirals turning over the head.
            if c.effects & EFFECT_CHARMED != 0 && sparkle {
                crate::powerfx::spiral(
                    world,
                    pos(e) + Vec3::Y * 2.15,
                    rgb(255, 120, 220),
                    rgb(170, 110, 255),
                    0.55,
                );
            }
            // A Rally aura: warm motes circling the feet of everyone in it.
            if c.effects & EFFECT_RALLIED != 0 && sparkle {
                rings(world, pos(e) + Vec3::Y * 0.15, rgb(255, 190, 110), 0.45);
            }
            // A speedster at full tilt leaves a crackling trail.
            if c.effects & EFFECT_SUPER_SPEED != 0 {
                let v = Vec3::new(e.vel[0], 0.0, e.vel[2]);
                if v.length() > hw_sim::RUN_SPEED as f32 * 1.6 {
                    sparks(
                        world,
                        pos(e) + Vec3::Y * 0.9,
                        -v.normalize(),
                        4,
                        rgb(255, 230, 120),
                    );
                }
            }
        }
        let freed: Vec<NetId> = self
            .holds
            .keys()
            .filter(|id| !held.contains(id))
            .copied()
            .collect();
        for id in freed {
            if let Some(d) = self.holds.remove(&id) {
                world.remove_decal(d);
            }
        }
        // Thawed (or shattered, or gone): the ice goes.
        let thawed: Vec<NetId> = self
            .ices
            .keys()
            .filter(|id| !frozen.contains(id))
            .copied()
            .collect();
        for id in thawed {
            if let Some(ice) = self.ices.remove(&id) {
                world.despawn(ice);
            }
        }
        // Shields down (or gone): the force field goes.
        let dropped: Vec<NetId> = self
            .shields
            .keys()
            .filter(|id| !shielded.contains(id))
            .copied()
            .collect();
        for id in dropped {
            if let Some(field) = self.shields.remove(&id) {
                world.despawn(field);
            }
        }
        // The target ring, in the target's con colour.
        let want = self.target.and_then(|t| all.iter().find(|e| e.id == t));
        let mine = me.and_then(|m| m.combat).map_or(1, |c| c.level);
        match want {
            Some(t) => {
                let p = pos(t) + Vec3::Y * 0.2;
                let moved = self
                    .marker
                    .is_none_or(|(_, at, id)| id != t.id || at.distance(p) > 0.08);
                if moved {
                    if let Some((d, _, _)) = self.marker.take() {
                        world.remove_decal(d);
                    }
                    let colour = engine_colour(con_colour(t.combat.map_or(1, |c| c.level), mine));
                    let ring = Decal::new(DecalKind::Power, p, Vec3::Y, 1.6)
                        .tint(colour)
                        .emission(2.0)
                        .depth(1.2);
                    if let Ok(d) = world.spawn_decal(ring) {
                        self.marker = Some((d, p, t.id));
                    }
                }
            }
            None => {
                if let Some((d, _, _)) = self.marker.take() {
                    world.remove_decal(d);
                }
            }
        }
    }

    /// The fight's screen: bars and power tray, the target frame, floating
    /// numbers and names over villains, and what to do when someone is down.
    pub fn hud(
        &mut self,
        ctx: &egui::Context,
        view_proj: Mat4,
        me: Option<&EntityState>,
        all: &[EntityState],
        names: &dyn Fn(&EntityState) -> String,
        powers: Bar,
    ) -> Option<tray::Change> {
        let Bar { sheet, tray, .. } = powers;
        let mut changed = None;
        let screen = ctx.screen_rect();
        let starter = hw_sim::progress::starter();
        let sheet = sheet.unwrap_or(&starter);
        let kit = Kit::of(sheet);
        // The toggles the server says are on.
        let toggles = me.and_then(|m| m.combat).map_or(0, |c| c.toggles);
        let painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Background,
            egui::Id::new("fight hud"),
        ));
        let project = |p: Vec3| -> Option<egui::Pos2> {
            let c = view_proj * p.extend(1.0);
            if c.w <= 0.05 {
                return None;
            }
            let n = c.truncate() / c.w;
            if n.x.abs() > 1.2 || n.y.abs() > 1.2 {
                return None;
            }
            Some(egui::pos2(
                screen.left() + (n.x * 0.5 + 0.5) * screen.width(),
                screen.top() + (0.5 - n.y * 0.5) * screen.height(),
            ))
        };
        let mine = me.and_then(|m| m.combat).map_or(1, |c| c.level);
        let font = |s: f32| egui::FontId::proportional(s);
        let dark = egui::Color32::from_black_alpha(170);
        let now = uikit::now(ctx);

        // Over villains: a slim health bar once hurt, the name when targeted.
        for e in all.iter().filter(|e| e.kind.is_enemy()) {
            let Some(c) = e.combat else { continue };
            if !matches!(c.status, Status::Standing | Status::Knocked) {
                continue;
            }
            let targeted = self.target == Some(e.id);
            let Some(p) = project(pos(e) + Vec3::Y * crate::robotview::bar_height(e.kind)) else {
                continue;
            };
            // One that carries an augment glints in its grade's colour,
            // hurt or not: beat it and it drops.
            if let Some((_, grade)) = c.carried() {
                let near = me.is_some_and(|m| pos(m).distance(pos(e)) < 60.0);
                if near {
                    crate::augmentview::gem(
                        &painter,
                        p - egui::vec2(0.0, if targeted { 30.0 } else { 14.0 }),
                        7.0,
                        hw_sim::augments::Grade::from_code(grade),
                        now + e.id.0 as f32 * 0.7,
                    );
                }
            }
            // The element that clings to it, waiting for another's blow.
            crate::comboview::mark(
                &painter,
                p - egui::vec2(0.0, if targeted { 20.0 } else { 3.0 }),
                Element::from_code(hw_net::combo_bits(c.effects)),
                kit.element,
                now,
            );
            if c.health == 255 && !targeted {
                continue;
            }
            let w = 46.0;
            let r = egui::Rect::from_min_size(p - egui::vec2(w * 0.5, 0.0), egui::vec2(w, 5.0));
            painter.rect_filled(r.expand(1.0), 1.0, dark);
            let f = c.health as f32 / 255.0;
            painter.rect_filled(
                egui::Rect::from_min_size(r.min, egui::vec2(w * f, 5.0)),
                1.0,
                egui::Color32::from_rgb(220, 60, 50),
            );
            if targeted {
                let col = con_colour(c.level, mine);
                // A con-coloured arrow over the target's head.
                let tip = p - egui::vec2(0.0, 5.0);
                painter.add(egui::Shape::convex_polygon(
                    vec![
                        tip,
                        tip + egui::vec2(8.0, -12.0),
                        tip + egui::vec2(-8.0, -12.0),
                    ],
                    col,
                    egui::Stroke::new(1.0_f32, egui::Color32::BLACK),
                ));
            }
        }

        // Floating numbers.
        for f in &self.floaters {
            let Some(p) = project(f.at) else { continue };
            let a = (1.0 - (f.age / f.life).powi(2)).clamp(0.0, 1.0);
            let size =
                if f.big { 26.0 } else { 20.0 } * (1.0 + 0.4 * (1.0 - (f.age * 6.0).min(1.0)));
            let col = f.colour.gamma_multiply(a);
            painter.text(
                p + egui::vec2(2.0, 2.0),
                egui::Align2::CENTER_CENTER,
                &f.text,
                font(size),
                egui::Color32::from_black_alpha((a * 200.0) as u8),
            );
            painter.text(p, egui::Align2::CENTER_CENTER, &f.text, font(size), col);
        }

        // Combos that just went off, by name.
        for (at, combo, age) in &self.combo_calls {
            if let Some(p) = project(*at) {
                // (A name held up for a screenshot shows as half a second old.)
                let age = if age.is_finite() { *age } else { 0.5 };
                crate::comboview::call(&painter, ctx, p, *combo, age);
            }
        }

        // Speech bubbles over whoever is talking.
        let where_is = |id: NetId| all.iter().find(|e| e.id == id).map(pos);
        self.speech.draw(&painter, view_proj, &where_is);

        // A red edge when hurt.
        if self.hurt > 0.0 {
            let a = (self.hurt * 90.0) as u8;
            let red = egui::Color32::from_rgba_unmultiplied(200, 20, 20, a);
            let t = 26.0;
            for r in [
                egui::Rect::from_min_max(screen.min, egui::pos2(screen.max.x, screen.min.y + t)),
                egui::Rect::from_min_max(egui::pos2(screen.min.x, screen.max.y - t), screen.max),
                egui::Rect::from_min_max(screen.min, egui::pos2(screen.min.x + t, screen.max.y)),
                egui::Rect::from_min_max(egui::pos2(screen.max.x - t, screen.min.y), screen.max),
            ] {
                painter.rect_filled(r, 0.0, red);
            }
        }

        // The target frame, top centre.
        if let Some(t) = self.target.and_then(|t| all.iter().find(|e| e.id == t)) {
            if let Some(c) = t.combat {
                let (_, rank) = enemy_name(t.kind);
                let mut name = name_of(t);
                // A part of a machine (a villain's own looks ride on
                // itself: that is no part).
                if let Some((on, _)) = t.mount.filter(|m| m.0 != t.id) {
                    name = crate::robotview::part_name(all, on, t.id);
                }
                let col = con_colour(c.level, mine);
                let w = 320.0;
                let r = egui::Rect::from_min_size(
                    egui::pos2(screen.center().x - w * 0.5, screen.top() + 22.0),
                    egui::vec2(w, 62.0),
                );
                googie::panel(&painter, r, 16.0, 1.0, 77);
                // The villain's name on a sign plate in its con colour,
                // breaking the panel's top edge; rank and level beside it.
                googie::sign(
                    &painter,
                    r.left_top() + egui::vec2(-14.0, -12.0),
                    name,
                    uikit::ui_font(ctx, 16.0),
                    uikit::mix(col, egui::Color32::BLACK, 0.3),
                    0.0,
                    now,
                );
                painter.text(
                    egui::pos2(r.max.x - 16.0, r.min.y + 12.0),
                    egui::Align2::RIGHT_TOP,
                    format!("{rank} · level {}", c.level),
                    font(13.0),
                    uikit::DIM,
                );
                uikit::gauge(
                    &painter,
                    egui::Rect::from_min_size(
                        r.min + egui::vec2(14.0, 36.0),
                        egui::vec2(w - 28.0, 14.0),
                    ),
                    c.health as f32 / 255.0,
                    egui::Color32::from_rgb(214, 58, 48),
                    now,
                    0.0,
                );
                if t.kind.is_enemy() {
                    crate::comboview::target_line(
                        &painter,
                        ctx,
                        r,
                        Element::from_code(hw_net::combo_bits(c.effects)),
                        kit.element,
                    );
                }
            }
        }

        // Our hero: health, energy and the power tray, bottom centre. The
        // tray is ten slots (1 to 0), and a second row (Alt) above it once
        // that holds anything or a power is being dragged.
        if let Some(c) = me.and_then(|m| m.combat) {
            let dragging = egui::DragAndDrop::has_payload_of_type::<tray::Drag>(ctx);
            let rows = if tray.second_row() || dragging { 2 } else { 1 };
            let (w, slot_w) = tray_width(screen.width());
            let extra = (rows - 1) as f32 * ROW_STEP;
            let base = egui::pos2(screen.center().x - w * 0.5, screen.bottom() - 112.0 - extra);
            let panel = egui::Rect::from_min_size(base, egui::vec2(w, 98.0 + extra));
            // The tray (gauges, slots, key hints) is one piece the player
            // may move and resize (see `layout.rs`): scaled about the middle
            // of its bottom edge, which does not move when a row is added.
            let tray_anchor = egui::pos2(screen.center().x, screen.bottom() - 14.0);
            let mut tray_layers = vec![egui::LayerId::new(
                egui::Order::Background,
                egui::Id::new("tray hud"),
            )];
            tray_layers.extend(
                (0..tray::SLOTS).map(|k| {
                    egui::LayerId::new(egui::Order::Middle, egui::Id::new(("tray slot", k)))
                }),
            );
            let tray_tf = crate::layout::apply(ctx, "tray", tray_anchor, &tray_layers);
            let tray_painter = ctx.layer_painter(tray_layers[0]);
            // A Googie dashboard: a fin with a spinning atom on top, a heart
            // and a bolt for the two gauges.
            googie::dashboard(&tray_painter, panel, now, uikit::reduced_motion(ctx));
            googie::heart_icon(&tray_painter, base + egui::vec2(26.0, 16.5), 8.5);
            googie::bolt_icon(&tray_painter, base + egui::vec2(26.0, 34.5), 8.5);
            uikit::gauge(
                &tray_painter,
                egui::Rect::from_min_size(
                    base + egui::vec2(42.0, 10.0),
                    egui::vec2(w - 58.0, 13.0),
                ),
                c.health as f32 / 255.0,
                egui::Color32::from_rgb(70, 200, 90),
                now,
                0.3,
            );
            uikit::gauge(
                &tray_painter,
                egui::Rect::from_min_size(
                    base + egui::vec2(42.0, 28.0),
                    egui::vec2(w - 58.0, 13.0),
                ),
                c.energy as f32 / 255.0,
                egui::Color32::from_rgb(70, 150, 255),
                now,
                0.0,
            );
            // The chain of different powers, over the tray's left end.
            crate::comboview::chain(
                &tray_painter,
                base + egui::vec2(90.0, -12.0),
                hw_net::combo_bits(c.effects),
                kit.element,
                now,
            );
            let energy = c.energy as f32 / 255.0 * 100.0;
            let carrying = c.effects & hw_net::EFFECT_CARRYING != 0;
            let shown = if rows == 2 { tray::SLOTS } else { 10 };
            for k in 0..shown {
                // The Alt row sits above the number row.
                let row = if tray::alt(k) { 0.0 } else { (rows - 1) as f32 };
                let slot = egui::Rect::from_min_size(
                    base + egui::vec2(
                        12.0 + (k % 10) as f32 * (slot_w + 6.0),
                        48.0 + row * ROW_STEP,
                    ),
                    egui::vec2(slot_w, 40.0),
                );
                let power = tray.slots[k].filter(|p| kit.has(*p));
                // Drag and drop, and a click fires it.
                let resp = egui::Area::new(egui::Id::new(("tray slot", k)))
                    .fixed_pos(slot.min)
                    .order(egui::Order::Middle)
                    .show(ctx, |ui| {
                        ui.allocate_exact_size(slot.size(), egui::Sense::click_and_drag())
                            .1
                    })
                    .inner;
                if let Some(p) = power {
                    resp.dnd_set_drag_payload(tray::Drag::Slot(k));
                    if resp.clicked() {
                        self.clicked = Some(p);
                    }
                    if resp.dragged() {
                        if let Some(at) = ctx.pointer_interact_pos() {
                            let fg = ctx.layer_painter(egui::LayerId::new(
                                egui::Order::Tooltip,
                                egui::Id::new("tray drag"),
                            ));
                            let r = egui::Rect::from_center_size(at, egui::vec2(slot_w, 26.0));
                            fg.rect_filled(r.translate(egui::vec2(3.0, 4.0)), 7.0, dark);
                            fg.rect_filled(r, 7.0, uikit::NAVY);
                            fg.rect_stroke(
                                r,
                                7.0,
                                egui::Stroke::new(2.0_f32, uikit::GOLD),
                                egui::StrokeKind::Inside,
                            );
                            fg.text(
                                r.center(),
                                egui::Align2::CENTER_CENTER,
                                power_name(p),
                                uikit::ui_font(ctx, 13.0),
                                uikit::CREAM,
                            );
                        }
                    }
                }
                if let Some(d) = resp.dnd_release_payload::<tray::Drag>() {
                    if *d != tray::Drag::Slot(k) {
                        changed = Some(tray::Change::Drop(*d, k));
                    }
                }
                let hovered = resp.dnd_hover_payload::<tray::Drag>().is_some();
                let Some(power) = power else {
                    // An empty slot: a dim well and its key.
                    uikit::slot(
                        &tray_painter,
                        slot,
                        &tray::label(k),
                        uikit::SlotLook::Empty,
                        hovered,
                        0.0,
                        now + k as f32 * 0.37,
                    );
                    continue;
                };
                let spec = def_of(power);
                let cost = kit.energy(power);
                let lift = spec.base == Power::Lift;
                let cd = self.cooldown[power.0 as usize];
                let ready = cd <= 0.0 && (energy + 0.5 >= cost || carrying && lift);
                let on = spec.toggle && toggles & (1 << power.0) != 0;
                let look = if on {
                    uikit::SlotLook::On
                } else if ready {
                    uikit::SlotLook::Ready
                } else {
                    uikit::SlotLook::Waiting
                };
                let recharge = if cd > 0.0 {
                    cd / kit.recharge(power).max(0.1) as f32
                } else {
                    0.0
                };
                let key = tray::label(k);
                let raised = hovered || resp.hovered();
                let (at, name_x) = uikit::slot(
                    &tray_painter,
                    slot,
                    &key,
                    look,
                    raised,
                    recharge,
                    now + k as f32 * 0.37,
                );
                let slot = egui::Rect::from_min_size(at, slot.size());
                let name = if lift && carrying {
                    "Throw!"
                } else {
                    power_name(power)
                };
                uikit::fit_text(
                    &tray_painter,
                    slot.min + egui::vec2(name_x, 5.0),
                    name,
                    uikit::ui_font(ctx, 12.5),
                    if look == uikit::SlotLook::Waiting {
                        uikit::DIM
                    } else {
                        uikit::CREAM
                    },
                    slot.width() - name_x - 5.0,
                );
                // Its sockets: a dot for each, lit where an augment is set.
                crate::augmentview::socket_dots(
                    &tray_painter,
                    slot.right_bottom() - egui::vec2(7.0, 6.0),
                    sheet,
                    spec,
                    2.2,
                );
                let cost = if spec.toggle && on {
                    format!("on, -{:.0}% energy", kit.fields(power).upkeep * 100.0)
                } else if spec.toggle {
                    "off".into()
                } else if cost > 0.0 {
                    format!("{cost:.0} energy")
                } else {
                    "free".into()
                };
                tray_painter.text(
                    slot.min + egui::vec2(6.0, 24.0),
                    egui::Align2::LEFT_TOP,
                    cost,
                    font(11.0),
                    if look == uikit::SlotLook::On {
                        egui::Color32::from_rgb(170, 255, 200)
                    } else {
                        uikit::DIM
                    },
                );
            }
            // A slot dragged off the tray and let go: it leaves the tray.
            if changed.is_none() && ctx.input(|i| i.pointer.any_released()) {
                if let Some(d) = egui::DragAndDrop::payload::<tray::Drag>(ctx) {
                    let over = ctx
                        .pointer_interact_pos()
                        .is_some_and(|p| panel.contains(tray_tf.inverse().mul_pos(p)));
                    if let (tray::Drag::Slot(k), false) = (*d, over) {
                        changed = Some(tray::Change::Clear(k));
                    }
                }
            }
            uikit::shadow_text(
                &tray_painter,
                egui::pos2(screen.center().x, base.y - 38.0),
                egui::Align2::CENTER_BOTTOM,
                &{
                    let mut hint = String::from("Tab: target   Left mouse / 1   Q / 2   B: powers");
                    use hw_sim::powers::travel;
                    let moves: Vec<&str> = [
                        (travel::JUMP, "Space: super jump (hold for height)"),
                        (travel::FLY, "V: fly"),
                        (travel::SPEED, "Shift: super speed"),
                        (travel::SPRINT, "Shift: sprint"),
                    ]
                    .into_iter()
                    .filter(|(bit, _)| kit.travels(*bit))
                    .map(|(_, m)| m)
                    .collect();
                    for m in moves {
                        hint += "   ";
                        hint += m;
                    }
                    hint
                },
                font(12.5),
                egui::Color32::from_white_alpha(200),
            );
            crate::layout::overlay(ctx, "tray", "Power tray", tray_anchor, panel);

            // Down: what now.
            if c.status == Status::Down {
                let p = screen.center() - egui::vec2(0.0, 60.0);
                uikit::shout(
                    &painter,
                    ctx,
                    p,
                    "You are down!",
                    44.0,
                    egui::Color32::from_rgb(255, 90, 70),
                );
                painter.text(
                    p + egui::vec2(0.0, 34.0),
                    egui::Align2::CENTER_CENTER,
                    "A teammate can revive you (hold E next to you)",
                    font(16.0),
                    egui::Color32::WHITE,
                );
                painter.text(
                    p + egui::vec2(0.0, 56.0),
                    egui::Align2::CENTER_CENTER,
                    "H: call the medical drone to fly you to hospital",
                    font(16.0),
                    egui::Color32::from_gray(220),
                );
            }
        }

        // A teammate down nearby.
        if let Some(m) = me.filter(|m| m.combat.is_some_and(|c| c.status == Status::Standing)) {
            for e in all {
                let down = e.kind == EntityKind::Hero
                    && e.id != m.id
                    && e.combat.is_some_and(|c| c.status == Status::Down);
                if !down {
                    continue;
                }
                let d = pos(e).distance(pos(m));
                if let Some(p) = project(pos(e) + Vec3::Y * 0.9) {
                    let text = if d <= hw_sim::combat::REVIVE_REACH as f32 {
                        format!("Hold E to revive {}", names(e))
                    } else {
                        format!("{} is down", names(e))
                    };
                    painter.text(
                        p,
                        egui::Align2::CENTER_BOTTOM,
                        text,
                        font(16.0),
                        egui::Color32::from_rgb(255, 220, 120),
                    );
                }
            }
        }

        // Augments just picked up: each flies from where the villain fell
        // to our hero, then shows as a card above the tray.
        let chest = me.map(|m| pos(m) + Vec3::Y * 1.2);
        let mut shown = 0;
        for p in &self.pickups {
            use crate::augmentview as av;
            let grade = hw_sim::augments::Grade::of(p.augment);
            let colour = av::grade_colour(grade);
            if p.age < PICKUP_FLIGHT {
                let t = p.age / PICKUP_FLIGHT;
                // Up out of the villain, then into the hero.
                let ease = t * t * (3.0 - 2.0 * t);
                let Some(to) = chest else { continue };
                let at = p.from.lerp(to, ease) + Vec3::Y * (1.4 * (t * std::f32::consts::PI).sin());
                let Some(c) = project(at) else { continue };
                let size = av::CHIP * (1.15 - 0.55 * ease);
                for k in 0..3 {
                    painter.circle_filled(
                        c,
                        size * (0.75 + k as f32 * 0.22),
                        colour.gamma_multiply(0.16 - k as f32 * 0.04),
                    );
                }
                uikit::star(
                    &painter,
                    c,
                    size * 0.95,
                    now * 2.0,
                    colour.gamma_multiply(0.5),
                );
                av::chip(
                    &painter,
                    egui::Rect::from_center_size(c, egui::vec2(size, size)),
                    p.augment,
                    now,
                    0.0,
                );
                continue;
            }
            let age = p.age - PICKUP_FLIGHT;
            let a = (age * 4.0).min(1.0) * ((PICKUP_LIFE - p.age) * 2.0).clamp(0.0, 1.0);
            let w = 250.0;
            let r = egui::Rect::from_min_size(
                egui::pos2(
                    screen.center().x - w * 0.5,
                    screen.bottom() - 250.0 - shown as f32 * 54.0 - (1.0 - a) * 10.0,
                ),
                egui::vec2(w, 48.0),
            );
            shown += 1;
            painter.rect_filled(r, 10.0, uikit::with_alpha(uikit::DEEP, 0.88 * a));
            painter.rect_stroke(
                r,
                10.0,
                egui::Stroke::new(2.0_f32, colour.gamma_multiply(a)),
                egui::StrokeKind::Inside,
            );
            if a > 0.5 {
                av::chip(
                    &painter,
                    egui::Rect::from_min_size(r.min + egui::vec2(5.0, 4.0), egui::vec2(40.0, 40.0)),
                    p.augment,
                    now,
                    0.0,
                );
            }
            painter.text(
                r.min + egui::vec2(54.0, 6.0),
                egui::Align2::LEFT_TOP,
                format!("{} {}", grade.name(), av::title(p.augment)),
                uikit::ui_font(ctx, 15.0),
                colour.gamma_multiply(a),
            );
            painter.text(
                r.min + egui::vec2(54.0, 27.0),
                egui::Align2::LEFT_TOP,
                if p.traded {
                    "Bag full: traded in for karma"
                } else {
                    "B: set it into a power"
                },
                font(12.0),
                uikit::DIM.gamma_multiply(a),
            );
        }
        if let Some((text, left)) = &self.note {
            let a = left.min(1.0);
            uikit::shadow_text(
                &painter,
                screen.center() + egui::vec2(0.0, 80.0),
                egui::Align2::CENTER_CENTER,
                text,
                uikit::ui_font(ctx, 20.0),
                uikit::GOLD_LIGHT.gamma_multiply(a),
            );
        }
        changed
    }
}

fn pos(e: &EntityState) -> Vec3 {
    Vec3::new(e.pos[0] as f32, e.pos[1] as f32, e.pos[2] as f32)
}

/// Can this entity be picked with Tab?
/// The villain under a click: the nearest one whose body the ray from
/// `from` along `dir` passes through, within [`CLICK_RANGE`], that `seen`
/// allows (none behind a wall). Bodies are upright cylinders a little
/// wider than the drawn figure, so a click need not be pixel-exact; the
/// big robots' are bigger.
pub fn villain_under(
    all: &[EntityState],
    from: Vec3,
    dir: Vec3,
    seen: impl Fn(&EntityState) -> bool,
) -> Option<NetId> {
    let dir = dir.normalize_or_zero();
    all.iter()
        .filter(|e| targetable(e))
        .filter_map(|e| {
            let (radius, height, base) = match e.kind {
                EntityKind::Colossus => (4.0, 14.0, 0.0),
                EntityKind::WeakPoint => (1.4, 2.8, -1.4),
                EntityKind::Sentry => (1.1, 3.2, 0.0),
                // Its body is at its door: the door and the box behind it.
                EntityKind::Safe => (0.75, 1.5, 0.0),
                // The hull, hanging over the street.
                EntityKind::Getaway => (1.7, 1.5, 0.4),
                _ => (0.6, 2.1, 0.0),
            };
            let p = pos(e);
            let t = ray_cylinder(from, dir, p + Vec3::Y * base, radius, height)?;
            (t <= CLICK_RANGE).then_some((t, e))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        // The first one under the mouse, and only if the hero sees it: a
        // click never reaches past a villain to the one behind.
        .filter(|(_, e)| seen(e))
        .map(|(_, e)| e.id)
}

/// Where a ray first meets an upright cylinder standing on `foot`: the
/// distance along the (unit) ray, if it does.
fn ray_cylinder(from: Vec3, dir: Vec3, foot: Vec3, radius: f32, height: f32) -> Option<f32> {
    let o = glam::Vec2::new(from.x - foot.x, from.z - foot.z);
    let d = glam::Vec2::new(dir.x, dir.z);
    let a = d.length_squared();
    // Where the ray is within the circle, seen from above.
    let (t0, t1) = if a < 1e-9 {
        if o.length() > radius {
            return None;
        }
        (0.0, f32::MAX)
    } else {
        let b = o.dot(d);
        let c = o.length_squared() - radius * radius;
        let disc = b * b - a * c;
        if disc < 0.0 {
            return None;
        }
        let r = disc.sqrt();
        ((-b - r) / a, (-b + r) / a)
    };
    // And where it is between the feet and the top.
    let (y0, y1) = (foot.y - from.y, foot.y + height - from.y);
    let (h0, h1) = if dir.y.abs() < 1e-9 {
        if (y0..=y1).contains(&0.0) {
            (f32::MIN, f32::MAX)
        } else {
            return None;
        }
    } else {
        let (u, v) = (y0 / dir.y, y1 / dir.y);
        (u.min(v), u.max(v))
    };
    let enter = t0.max(h0).max(0.0);
    let leave = t1.min(h1);
    (enter <= leave).then_some(enter)
}

pub fn targetable(e: &EntityState) -> bool {
    e.kind.is_enemy()
        && e.combat
            .is_some_and(|c| matches!(c.status, Status::Standing | Status::Knocked))
}

/// The villain who attacked `me` in this event, if it can be targeted: a
/// blow aimed at our hero (hit or miss) by someone else.
pub fn attacker(e: &Fx, me: Option<NetId>, all: &[EntityState]) -> Option<NetId> {
    let attack = matches!(
        e.kind,
        FxKind::Punch
            | FxKind::Ray
            | FxKind::ThrowHit
            | FxKind::Shell
            | FxKind::Stomp
            | FxKind::Pulse
            | FxKind::Leap
    );
    if !attack || me != Some(e.to) || e.from == e.to {
        return None;
    }
    all.iter()
        .find(|x| x.id == e.from && targetable(x))
        .map(|x| x.id)
}

/// The villain nearest the crosshair (the line from `eye` along `look`),
/// within range and in view (and in sight: `seen`): what an aimed power
/// hits when nothing is targeted.
pub fn pick_target(
    all: &[EntityState],
    eye: Vec3,
    look: Vec3,
    seen: impl Fn(&EntityState) -> bool,
) -> Option<NetId> {
    let look = look.normalize_or_zero();
    all.iter()
        .filter(|e| targetable(e) && seen(e))
        .filter_map(|e| {
            let to = pos(e) + Vec3::Y * 1.1 - eye;
            let d = to.length();
            if !(1e-3..=TARGET_RANGE).contains(&d) {
                return None;
            }
            let angle = look.dot(to / d).clamp(-1.0, 1.0).acos().to_degrees();
            // Near ones count as nearer the crosshair: a brute in your face
            // comes before one far off in the middle of the screen.
            (angle <= TARGET_CONE).then_some((angle + d * 0.15, e.id))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))
        .map(|x| x.1)
}

/// Tab, City of Heroes style: the villains within range of `from` (our
/// hero), those in view of the camera (`eye` looking along `look`) first,
/// each group nearest first. Each call picks the first one not yet in
/// `cycled` (and not `current`) and adds it there; once all have had their
/// turn the cycle starts over, wrapping round to the nearest again.
pub fn cycle_target(
    all: &[EntityState],
    from: Vec3,
    eye: Vec3,
    look: Vec3,
    current: Option<NetId>,
    cycled: &mut Vec<NetId>,
    seen: impl Fn(&EntityState) -> bool,
) -> Option<NetId> {
    let look = look.normalize_or_zero();
    let mut list: Vec<(bool, f32, NetId)> = all
        .iter()
        // Never one behind a wall: nothing could reach it.
        .filter(|e| targetable(e) && seen(e))
        .filter_map(|e| {
            let d = pos(e).distance(from);
            if d > TARGET_RANGE {
                return None;
            }
            let to = pos(e) + Vec3::Y * 1.1 - eye;
            let seen = to.length() < 1e-3
                || look
                    .dot(to.normalize())
                    .clamp(-1.0, 1.0)
                    .acos()
                    .to_degrees()
                    <= TARGET_CONE;
            Some((!seen, d, e.id))
        })
        .collect();
    list.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)).then(a.2.cmp(&b.2)));
    // Forget the ones that fell or left; the current target counts as had.
    cycled.retain(|id| list.iter().any(|x| x.2 == *id));
    if let Some(c) = current.filter(|c| !cycled.contains(c)) {
        cycled.push(c);
    }
    let fresh = |cycled: &[NetId]| {
        list.iter()
            .map(|x| x.2)
            .find(|id| !cycled.contains(id) && Some(*id) != current)
    };
    let next = fresh(cycled).or_else(|| {
        // Everyone had a turn: start over with the nearest (not the one we
        // are on, unless it is the only one).
        cycled.clear();
        fresh(cycled).or_else(|| list.first().map(|x| x.2))
    })?;
    cycled.push(next);
    Some(next)
}

/// Where a character's right hand is now, if drawn as one.
fn hand(world: &World, e: Option<EntityId>) -> Option<Vec3> {
    let m = world.bone_transform(e?, "hand_r").ok()?;
    Some(m.w_axis.truncate())
}

pub fn sparks(world: &mut World, at: Vec3, dir: Vec3, count: u32, colour: Color) {
    let p = world.particles_mut();
    let _ = p.burst(
        ParticleEmitter::sparks(at, dir.normalize_or(Vec3::Y), count)
            .with_color(colour)
            .with_emissive_intensity(4.0),
    );
    let _ = p.burst(
        ParticleEmitter::new(at)
            .with_mode(ParticleMode::Burst)
            .with_burst_count(1)
            .with_size(0.55)
            .with_lifetime(0.12)
            .with_spread(Vec3::ZERO)
            .with_color(colour)
            .with_size_over_life(SizeOverLife::Shrink)
            .with_emissive_intensity(6.0),
    );
}

fn impact(world: &mut World, at: Vec3, colour: Color, size: f32) {
    let p = world.particles_mut();
    let _ = p.burst(
        ParticleEmitter::new(at)
            .with_mode(ParticleMode::Burst)
            .with_shape(ParticleShape::Sphere)
            .with_burst_count(40)
            .with_size(0.12 * size)
            .with_lifetime(0.45)
            .with_spread(Vec3::splat(0.15))
            .with_velocity_jitter(Vec3::splat(4.5 * size))
            .with_drag(3.0)
            .with_color(colour)
            .with_secondary_color(rgb(255, 255, 255))
            .with_silhouette(ParticleSilhouette::SparkStreak)
            .with_velocity_stretch(0.06)
            .with_emissive_intensity(6.0),
    );
    let _ = p.burst(
        ParticleEmitter::new(at)
            .with_mode(ParticleMode::Burst)
            .with_burst_count(1)
            .with_size(1.1 * size)
            .with_lifetime(0.2)
            .with_spread(Vec3::ZERO)
            .with_color(colour)
            .with_size_over_life(SizeOverLife::GrowThenFade)
            .with_emissive_intensity(5.0),
    );
}

/// A beam of light from `a` to `b`: a line of glowing motes that flare and
/// fade within a fifth of a second.
pub fn beam(world: &mut World, a: Vec3, b: Vec3, core: Color, edge: Color) {
    let len = a.distance(b);
    if !len.is_finite() || len < 0.05 {
        return;
    }
    let n = ((len / 0.22) as usize).clamp(2, 260);
    let p = world.particles_mut();
    for i in 0..=n {
        let at = a.lerp(b, i as f32 / n as f32);
        let _ = p.burst(
            ParticleEmitter::new(at)
                .with_mode(ParticleMode::Burst)
                .with_burst_count(2)
                .with_size(0.16)
                .with_size_variation(0.4)
                .with_lifetime(0.22)
                .with_spread(Vec3::splat(0.03))
                .with_velocity_jitter(Vec3::splat(0.25))
                .with_color(core)
                .with_secondary_color(edge)
                .with_size_over_life(SizeOverLife::Shrink)
                .with_seed(i as u32)
                .with_emissive_intensity(7.0),
        );
    }
}

pub fn glow_at(world: &mut World, at: Vec3, colour: Color, size: f32) {
    let _ = world.particles_mut().burst(
        ParticleEmitter::new(at)
            .with_mode(ParticleMode::Burst)
            .with_burst_count(12)
            .with_shape(ParticleShape::Sphere)
            .with_size(0.1 * size / 0.25)
            .with_lifetime(0.6)
            .with_spread(Vec3::splat(size))
            .with_force(ParticleForce::Radial {
                center: at,
                strength: -4.0,
            })
            .with_color(colour)
            .with_emissive_intensity(5.0),
    );
}

/// Rings of light closing round a held villain.
fn rings(world: &mut World, at: Vec3, colour: Color, size: f32) {
    let _ = world.particles_mut().burst(
        ParticleEmitter::new(at)
            .with_mode(ParticleMode::Burst)
            .with_shape(ParticleShape::Ring)
            .with_burst_count((40.0 * size) as u32 + 8)
            .with_size(0.08)
            .with_lifetime(0.7)
            .with_spread(Vec3::new(0.9 * size, 0.05, 0.9 * size))
            .with_force(ParticleForce::Radial {
                center: at,
                strength: -3.0,
            })
            .with_color(colour)
            .with_silhouette(ParticleSilhouette::RuneMote)
            .with_emissive_intensity(5.0),
    );
}

/// A sparkling shell round someone shielded.
fn shell(world: &mut World, at: Vec3, colour: Color, count: u32) {
    let _ = world.particles_mut().burst(
        ParticleEmitter::new(at)
            .with_mode(ParticleMode::Burst)
            .with_shape(ParticleShape::Sphere)
            .with_burst_count(count)
            .with_size(0.07)
            .with_lifetime(0.5)
            .with_spread(Vec3::splat(1.1))
            .with_velocity_jitter(Vec3::splat(0.2))
            .with_color(colour)
            .with_secondary_color(rgb(255, 255, 255))
            .with_size_over_life(SizeOverLife::Shrink)
            .with_emissive_intensity(4.0),
    );
}

/// A shockwave: a ring of light racing out over the ground, dust, a scorch.
pub fn shockwave(world: &mut World, feet: Vec3, core: Color, edge: Color, radius: f32) {
    let p = world.particles_mut();
    let _ = p.burst(
        ParticleEmitter::new(feet + Vec3::Y * 0.3)
            .with_mode(ParticleMode::Burst)
            .with_shape(ParticleShape::Ring)
            .with_burst_count(220)
            .with_size(0.22)
            .with_lifetime(0.45)
            .with_spread(Vec3::new(0.6, 0.05, 0.6))
            .with_force(ParticleForce::Radial {
                center: feet,
                strength: radius * 9.0,
            })
            .with_color(core)
            .with_secondary_color(edge)
            .with_size_over_life(SizeOverLife::GrowThenFade)
            .with_emissive_intensity(6.0),
    );
    let _ = p.burst(
        ParticleEmitter::new(feet + Vec3::Y * 0.2)
            .with_mode(ParticleMode::Burst)
            .with_shape(ParticleShape::Ring)
            .with_burst_count(80)
            .with_size(0.6)
            .with_lifetime(1.2)
            .with_spread(Vec3::new(radius * 0.4, 0.1, radius * 0.4))
            .with_velocity(Vec3::Y * 0.8)
            .with_velocity_jitter(Vec3::splat(1.2))
            .with_drag(1.5)
            .with_color(rgb(190, 180, 160))
            .with_size_over_life(SizeOverLife::GrowThenFade),
    );
    let d = Decal::new(
        DecalKind::Scorch,
        feet + Vec3::Y * 0.2,
        Vec3::Y,
        radius * 0.9,
    )
    .depth(1.0)
    .opacity(0.5)
    .lifetime(20.0)
    .fade(0.0, 4.0);
    let _ = world.spawn_decal(d);
}

/// A super jump's take-off: a puff of dust round the feet and a few
/// streaks shooting down and out.
fn launch_dust(world: &mut World, feet: Vec3) {
    let p = world.particles_mut();
    let _ = p.burst(
        ParticleEmitter::new(feet + Vec3::Y * 0.15)
            .with_mode(ParticleMode::Burst)
            .with_shape(ParticleShape::Ring)
            .with_burst_count(60)
            .with_size(0.45)
            .with_lifetime(0.9)
            .with_spread(Vec3::new(0.5, 0.05, 0.5))
            .with_force(ParticleForce::Radial {
                center: feet,
                strength: 14.0,
            })
            .with_velocity(Vec3::Y * 0.6)
            .with_drag(2.5)
            .with_color(rgb(196, 186, 166))
            .with_size_over_life(SizeOverLife::GrowThenFade),
    );
    let _ = p.burst(
        ParticleEmitter::new(feet + Vec3::Y * 0.4)
            .with_mode(ParticleMode::Burst)
            .with_burst_count(24)
            .with_size(0.06)
            .with_lifetime(0.35)
            .with_spread(Vec3::new(0.3, 0.1, 0.3))
            .with_velocity(Vec3::Y * -2.0)
            .with_velocity_jitter(Vec3::new(5.0, 1.0, 5.0))
            .with_color(rgb(255, 240, 210))
            .with_silhouette(ParticleSilhouette::SparkStreak)
            .with_velocity_stretch(0.05)
            .with_emissive_intensity(1.5),
    );
}

/// A hard super-jump landing (`force` 0..1, how hard): a ring of dust
/// racing out, grit thrown up and a crack pressed into the ground.
fn landing_crater(world: &mut World, feet: Vec3, force: f32) {
    let reach = (hw_sim::combat::STOMP_REACH as f32) * (1.0 + force);
    let p = world.particles_mut();
    let _ = p.burst(
        ParticleEmitter::new(feet + Vec3::Y * 0.2)
            .with_mode(ParticleMode::Burst)
            .with_shape(ParticleShape::Ring)
            .with_burst_count(90 + (150.0 * force) as u32)
            .with_size(0.5 + 0.4 * force)
            .with_lifetime(1.1 + 0.6 * force)
            .with_spread(Vec3::new(0.6, 0.05, 0.6))
            .with_force(ParticleForce::Radial {
                center: feet,
                strength: reach * 8.0,
            })
            .with_velocity(Vec3::Y * 0.9)
            .with_velocity_jitter(Vec3::splat(0.8))
            .with_drag(2.0)
            .with_color(rgb(190, 180, 160))
            .with_size_over_life(SizeOverLife::GrowThenFade),
    );
    let _ = p.burst(
        ParticleEmitter::new(feet + Vec3::Y * 0.2)
            .with_mode(ParticleMode::Burst)
            .with_shape(ParticleShape::Sphere)
            .with_burst_count(20 + (40.0 * force) as u32)
            .with_size(0.08)
            .with_lifetime(0.9)
            .with_spread(Vec3::splat(0.4))
            .with_velocity(Vec3::Y * (4.0 + 5.0 * force))
            .with_velocity_jitter(Vec3::new(3.5, 2.0, 3.5))
            .with_acceleration(Vec3::Y * -14.0)
            .with_color(rgb(120, 110, 96)),
    );
    let d = Decal::new(
        DecalKind::Crack,
        feet + Vec3::Y * 0.2,
        Vec3::Y,
        1.2 + 1.8 * force,
    )
    .depth(1.0)
    .opacity(0.55 + 0.3 * force)
    .lifetime(15.0)
    .fade(0.0, 4.0);
    let _ = world.spawn_decal(d);
}

/// The level-up moment: a column of golden light round the hero.
fn level_burst(world: &mut World, feet: Vec3) {
    let p = world.particles_mut();
    let _ = p.burst(
        ParticleEmitter::new(feet)
            .with_mode(ParticleMode::Burst)
            .with_shape(ParticleShape::Ring)
            .with_burst_count(160)
            .with_size(0.12)
            .with_lifetime(2.0)
            .with_spread(Vec3::new(0.9, 0.1, 0.9))
            .with_velocity(Vec3::Y * 3.2)
            .with_velocity_jitter(Vec3::new(0.3, 1.2, 0.3))
            .with_color(rgb(255, 214, 90))
            .with_secondary_color(rgb(255, 255, 220))
            .with_silhouette(ParticleSilhouette::RuneMote)
            .with_emissive_intensity(6.0),
    );
    let _ = p.burst(
        ParticleEmitter::new(feet + Vec3::Y * 1.0)
            .with_mode(ParticleMode::Burst)
            .with_burst_count(1)
            .with_size(3.5)
            .with_lifetime(0.5)
            .with_spread(Vec3::ZERO)
            .with_color(rgb(255, 230, 140))
            .with_size_over_life(SizeOverLife::GrowThenFade)
            .with_emissive_intensity(5.0),
    );
}

/// Golden motes rising round someone getting up.
fn rise(world: &mut World, at: Vec3, colour: Color) {
    let _ = world.particles_mut().burst(
        ParticleEmitter::new(at - Vec3::Y * 0.8)
            .with_mode(ParticleMode::Burst)
            .with_shape(ParticleShape::Ring)
            .with_burst_count(60)
            .with_size(0.09)
            .with_lifetime(1.4)
            .with_spread(Vec3::new(0.7, 0.1, 0.7))
            .with_velocity(Vec3::Y * 1.8)
            .with_velocity_jitter(Vec3::new(0.2, 0.6, 0.2))
            .with_color(colour)
            .with_silhouette(ParticleSilhouette::RuneMote)
            .with_emissive_intensity(4.0),
    );
}

/// How far (m, level) a ragdoll may lie from where the server has its mob
/// once that mob can act again: about a blow's reach.
pub const RAGDOLL_STRAY: f32 = 2.5;

/// Has a knocked-down mob's drawn ragdoll strayed from the mob? The client
/// throws ragdolls with its own physics, which knows no walls or props, so
/// one can end up on the far side of a building while the server's mob, back
/// on its feet (`up`), is attacking from where it stands: an invisible
/// attacker. Then the body must be replaced by one at the server's place.
pub fn ragdoll_strayed(up: bool, drawn: Vec3, server: Vec3) -> bool {
    let off = Vec3::new(drawn.x - server.x, 0.0, drawn.z - server.z);
    up && off.length() > RAGDOLL_STRAY
}

/// A scorch mark on the ground where a bolt knocked someone down.
fn scorch(world: &mut World, at: Vec3, all: &[EntityState], to: NetId) {
    let feet = all
        .iter()
        .find(|e| e.id == to)
        .map_or(at - Vec3::Y * 1.1, pos);
    let d = Decal::new(DecalKind::Scorch, feet + Vec3::Y * 0.2, Vec3::Y, 1.3)
        .angle((at.x * 7.0 + at.z * 3.0).sin() * 3.0)
        .depth(1.0)
        .opacity(0.8)
        .lifetime(25.0)
        .fade(0.0, 4.0);
    let _ = world.spawn_decal(d);
}

/// A golden-age ray gun: a chrome bulb, fins and a glowing green tip, the
/// grip along -Y and the barrel along +Z.
fn ray_gun() -> Mesh {
    use crate::citymesh::{MeshBuilder, Surf};
    use glam::DVec3;
    let mut b = MeshBuilder::new();
    let red = rgb(190, 40, 36);
    b.surf = Surf::Metal;
    b.oriented_box(
        DVec3::new(0.0, 0.0, 0.06),
        DVec3::X,
        DVec3::new(0.025, 0.03, 0.09),
        rgb(200, 204, 214),
    );
    b.oriented_box(
        DVec3::new(0.0, 0.0, 0.0),
        DVec3::X,
        DVec3::new(0.04, 0.04, 0.045),
        rgb(200, 204, 214),
    );
    b.surf = Surf::Plain;
    b.oriented_box(
        DVec3::new(0.0, -0.07, -0.01),
        DVec3::X,
        DVec3::new(0.018, 0.05, 0.022),
        red,
    );
    for k in [-1.0, 1.0] {
        b.oriented_box(
            DVec3::new(0.04 * k, 0.0, 0.07),
            DVec3::X,
            DVec3::new(0.006, 0.035, 0.03),
            red,
        );
    }
    b.surf = Surf::Glow;
    b.oriented_box(
        DVec3::new(0.0, 0.0, 0.16),
        DVec3::X,
        DVec3::new(0.018, 0.018, 0.018),
        rgb(150, 255, 110),
    );
    b.surf = Surf::Plain;
    b.finish()
}

/// A police drone: a navy saucer with a red-and-blue light bar, four
/// rotor rings and a claw underneath (the medical one is white with a red
/// cross).
pub fn drone_mesh(medical: bool) -> Mesh {
    use crate::citymesh::{MeshBuilder, Surf};
    use glam::DVec3;
    let mut b = MeshBuilder::new();
    let (body, trim) = if medical {
        (rgb(236, 236, 228), rgb(200, 40, 40))
    } else {
        (rgb(30, 44, 92), rgb(220, 196, 90))
    };
    b.cylinder(
        DVec3::new(0.0, -0.12, 0.0),
        (0.55, 0.75),
        0.18,
        20,
        true,
        body,
    );
    b.cylinder(
        DVec3::new(0.0, 0.06, 0.0),
        (0.75, 0.4),
        0.16,
        20,
        true,
        body,
    );
    b.dome(DVec3::new(0.0, 0.22, 0.0), 0.32, 14, 5, trim);
    b.surf = Surf::Metal;
    for k in 0..4 {
        let a = std::f64::consts::TAU * (k as f64 / 4.0 + 0.125);
        let u = DVec3::new(a.cos(), 0.0, a.sin());
        b.oriented_box(
            u * 0.85,
            u,
            DVec3::new(0.22, 0.03, 0.05),
            rgb(150, 154, 166),
        );
        b.cylinder(
            u * 1.12 + DVec3::Y * 0.02,
            (0.26, 0.26),
            0.05,
            14,
            false,
            rgb(150, 154, 166),
        );
    }
    // The claw that holds the cuffs.
    b.cylinder(
        DVec3::new(0.0, -0.45, 0.0),
        (0.05, 0.05),
        0.35,
        8,
        true,
        rgb(120, 124, 134),
    );
    b.surf = Surf::Glow;
    if medical {
        b.oriented_box(
            DVec3::new(0.0, 0.22, 0.33),
            DVec3::X,
            DVec3::new(0.14, 0.04, 0.012),
            trim,
        );
        b.oriented_box(
            DVec3::new(0.0, 0.22, 0.33),
            DVec3::X,
            DVec3::new(0.04, 0.14, 0.012),
            trim,
        );
    } else {
        b.oriented_box(
            DVec3::new(-0.16, 0.5, 0.0),
            DVec3::X,
            DVec3::new(0.14, 0.05, 0.08),
            rgb(255, 40, 40),
        );
        b.oriented_box(
            DVec3::new(0.16, 0.5, 0.0),
            DVec3::X,
            DVec3::new(0.14, 0.05, 0.08),
            rgb(60, 110, 255),
        );
    }
    b.cylinder(
        DVec3::new(0.0, -0.2, 0.0),
        (0.6, 0.6),
        0.04,
        20,
        false,
        rgb(120, 220, 255),
    );
    b.surf = Surf::Plain;
    b.finish()
}

/// A stand-in for a villain until its character is built.
pub fn villain_placeholder(kind: EntityKind) -> Mesh {
    let (body, head) = match kind {
        EntityKind::Brute => (rgb(90, 80, 60), rgb(110, 160, 80)),
        EntityKind::Greaser => (rgb(28, 28, 32), rgb(224, 186, 150)),
        EntityKind::Gunsel => (rgb(60, 32, 58), rgb(224, 186, 150)),
        EntityKind::Delver => (rgb(90, 63, 40), rgb(230, 201, 195)),
        EntityKind::Buccaneer | EntityKind::Gunner => (rgb(91, 36, 32), rgb(224, 186, 150)),
        EntityKind::Captain => (rgb(28, 40, 72), rgb(224, 186, 150)),
        EntityKind::Legionary | EntityKind::Praetorian => (rgb(37, 38, 43), rgb(108, 111, 118)),
        EntityKind::Bulwark => (rgb(70, 60, 52), rgb(110, 160, 80)),
        EntityKind::Grenadier => (rgb(84, 92, 58), rgb(224, 186, 150)),
        EntityKind::Orderly => (rgb(170, 220, 200), rgb(224, 186, 150)),
        EntityKind::Zapper | EntityKind::Grabber => (rgb(185, 190, 200), rgb(159, 216, 200)),
        EntityKind::Overlord => (rgb(74, 28, 106), rgb(180, 168, 224)),
        _ => (rgb(236, 234, 226), rgb(224, 186, 150)),
    };
    let mut m = Mesh::new();
    let _ = m.add_box((0.0, 0.45, 0.0), (0.36, 0.9, 0.3), rgb(50, 50, 56));
    let _ = m.add_box((0.0, 1.2, 0.0), (0.6, 0.62, 0.34), body);
    let _ = m.add_box((0.0, 1.66, 0.0), (0.26, 0.28, 0.26), head);
    m
}

fn make_sounds() -> Sounds {
    let clip = |name: &str| -> Sound {
        let (_, bytes) = crate::soundscape::FIGHT_CLIPS
            .iter()
            .find(|(n, _)| *n == name)
            .expect("a fight clip");
        Sound::from_bytes(bytes.to_vec()).unwrap_or_else(|e| {
            eprintln!("fight sound {name}: {e}");
            Sound::tone(440.0, 0.05)
        })
    };
    Sounds {
        boom: clip("boom"),
        bind: clip("bind"),
        shield: clip("shield"),
        fanfare: clip("fanfare"),
        punch: clip("punch"),
        bolt: clip("bolt"),
        ray: clip("ray"),
        charge: clip("charge"),
        whoosh: clip("whoosh"),
        chime: clip("chime"),
        hum: clip("power_hum"),
        freeze: clip("freeze"),
        shatter: clip("shatter"),
        teleport: clip("teleport"),
        bubble: clip("bubble"),
        hypno: clip("hypno"),
        robot: clip("robot"),
    }
}

/// The teammate under the mouse, if the ray meets one of `ids` within
/// click range (a friendly target is picked the way a villain is).
pub fn mate_under(all: &[EntityState], ids: &[NetId], from: Vec3, dir: Vec3) -> Option<NetId> {
    let dir = dir.normalize_or_zero();
    all.iter()
        .filter(|e| e.kind == EntityKind::Hero && ids.contains(&e.id))
        .filter_map(|e| {
            let t = ray_cylinder(from, dir, pos(e), 0.7, 2.1)?;
            (t <= CLICK_RANGE).then_some((t, e.id))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, id)| id)
}

/// What a hero reads when the town bills them ([`FxKind::Bill`]): the
/// words over their head and the note. `karma` was taken, for damage of
/// `thousands` thousand credits (0: an old bill, paid from what they
/// earned since); `owed`: they could not pay it all.
fn bill_words(karma: u16, thousands: u8, owed: bool) -> (String, String) {
    let float = if karma > 0 {
        format!("City bill: -{karma} karma")
    } else {
        "City bill: owed".to_string()
    };
    let damage = match thousands {
        0 => "The city collects what you owe".to_string(),
        255 => "You broke a fortune's worth of the city".to_string(),
        k => format!("You broke {k} 000 credits' worth of the city"),
    };
    let note = match (karma, owed) {
        (0, _) => format!("{damage}. You have no karma to pay: it comes off what you earn next."),
        (k, true) => format!("{damage}: -{k} karma, and the rest comes off what you earn next."),
        (k, false) => format!("{damage}: -{k} karma."),
    };
    (float, note)
}

#[cfg(test)]
mod tests {
    use super::*;
    use hw_net::CombatState;

    #[test]
    fn a_mob_back_on_its_feet_is_not_drawn_far_from_where_it_attacks() {
        let at = Vec3::new(10.0, 0.0, 4.0);
        // Thrown through a wall: lying 6 m off while the server's mob is up.
        assert!(ragdoll_strayed(true, at + Vec3::new(6.0, -0.3, 0.0), at));
        // Lying within a blow's reach (height does not count): kept.
        assert!(!ragdoll_strayed(true, at + Vec3::new(1.0, 2.0, 1.0), at));
        // Still knocked or cuffed (not up): it cannot attack, let it tumble.
        assert!(!ragdoll_strayed(false, at + Vec3::new(30.0, 0.0, 0.0), at));
    }

    fn villain(id: u32, at: [f64; 3]) -> EntityState {
        EntityState {
            id: NetId(id),
            kind: EntityKind::Brute,
            pos: at,
            combat: Some(CombatState {
                health: 255,
                level: 1,
                ..Default::default()
            }),
            ..Default::default()
        }
    }

    #[test]
    #[ignore = "daily (gameplay): scripts/check.sh --daily, and CI's first run of the day"]
    fn aimed_powers_pick_nearest_the_crosshair() {
        let all = vec![
            villain(1, [10.0, 0.0, 3.0]),
            villain(2, [10.0, 0.0, 0.0]),
            villain(3, [-10.0, 0.0, 0.0]),
        ];
        let eye = Vec3::new(0.0, 1.1, 0.0);
        assert_eq!(
            pick_target(&all, eye, Vec3::X, |_| true),
            Some(NetId(2)),
            "dead ahead"
        );
        // Behind the camera is never picked.
        assert_eq!(pick_target(&all[2..], eye, Vec3::X, |_| true), None);
    }

    #[test]
    #[ignore = "daily (gameplay): scripts/check.sh --daily, and CI's first run of the day"]
    fn tab_cycles_nearest_first_through_everyone_in_range() {
        let all = vec![
            villain(1, [12.0, 0.0, 3.0]),
            villain(2, [6.0, 0.0, 0.0]),
            villain(3, [-4.0, 0.0, 0.0]), // nearest, but behind the camera
            villain(4, [20.0, 0.0, -2.0]),
            villain(5, [90.0, 0.0, 0.0]), // out of range
        ];
        let from = Vec3::ZERO;
        let eye = Vec3::new(-3.0, 2.0, 0.0);
        let mut cycled = Vec::new();
        let mut target = None;
        let mut seen = Vec::new();
        for _ in 0..8 {
            target = cycle_target(&all, from, eye, Vec3::X, target, &mut cycled, |_| true);
            seen.push(target.unwrap().0);
        }
        // In view nearest first, then the one behind, then round again.
        assert_eq!(seen, [2, 1, 4, 3, 2, 1, 4, 3]);
    }

    #[test]
    #[ignore = "daily (gameplay): scripts/check.sh --daily, and CI's first run of the day"]
    fn tab_moves_on_even_when_the_order_shifts() {
        // The camera turns to the new target after every Tab, which
        // reorders the list; Tab must still go on to someone new.
        let all = vec![
            villain(1, [10.0, 0.0, 0.0]),
            villain(2, [0.0, 0.0, 11.0]),
            villain(3, [-12.0, 0.0, 0.0]),
        ];
        let mut cycled = Vec::new();
        let mut target = None;
        let mut seen = Vec::new();
        let mut look = Vec3::X;
        for _ in 0..3 {
            target = cycle_target(
                &all,
                Vec3::ZERO,
                Vec3::ZERO,
                look,
                target,
                &mut cycled,
                |_| true,
            );
            let t = all.iter().find(|e| Some(e.id) == target).unwrap();
            look = pos(t).normalize();
            seen.push(target.unwrap().0);
        }
        seen.sort();
        assert_eq!(seen, [1, 2, 3], "everyone once before any repeats");
    }

    #[test]
    #[ignore = "daily (gameplay): scripts/check.sh --daily, and CI's first run of the day"]
    fn a_struck_villain_rocks_back_and_returns() {
        let mut fight = FightView::new();
        fight.recoils.insert(NetId(1), (Vec3::X, 0.0));
        assert_eq!(recoil_shape(0.0), 0.0);
        assert!((recoil_shape(0.05) - 1.0).abs() < 1e-4, "full push at once");
        assert!(recoil_shape(0.2) < 0.5, "easing back");
        assert_eq!(recoil_shape(RECOIL_SECONDS), 0.0, "home again");
        fight.recoils.insert(NetId(1), (Vec3::X, 0.05));
        let (push, lean) = fight.recoil(NetId(1)).expect("recoiling");
        assert!(
            push.x > RECOIL_DISTANCE * 0.9 && lean < -RECOIL_LEAN * 0.9,
            "pushed {push}, leaning {lean}"
        );
        assert_eq!(fight.recoil(NetId(2)), None);
    }

    #[test]
    #[ignore = "daily (gameplay): scripts/check.sh --daily, and CI's first run of the day"]
    fn a_click_picks_the_villain_under_the_mouse_far_beyond_tab() {
        let eye = Vec3::new(0.0, 3.0, -4.0);
        let at = |x: f32, z: f32| (Vec3::new(x, 1.2, z) - eye).normalize();
        let all = [
            villain(1, [0.0, 0.0, 6.0]),
            villain(2, [0.0, 0.0, 12.0]),
            villain(3, [3.0, 0.0, 120.0]),
        ];
        // The nearer of two in a line.
        assert_eq!(
            villain_under(&all, eye, at(0.0, 6.0), |_| true),
            Some(NetId(1))
        );
        // One far down the street, twice Tab's reach.
        const { assert!(120.0 > TARGET_RANGE) };
        assert_eq!(
            villain_under(&all, eye, at(3.0, 120.0), |_| true),
            Some(NetId(3))
        );
        // Between them: nobody.
        assert_eq!(villain_under(&all, eye, at(1.5, 9.0), |_| true), None);
        // Not one hidden from the hero.
        assert_eq!(
            villain_under(&all, eye, at(0.0, 6.0), |e| e.id != NetId(1)),
            None,
            "the click went to the hidden one, not past it"
        );
        // Too far even for a click.
        let far = [villain(4, [0.0, 0.0, 200.0])];
        assert_eq!(villain_under(&far, eye, at(0.0, 200.0), |_| true), None);
    }

    #[test]
    #[ignore = "daily (gameplay): scripts/check.sh --daily, and CI's first run of the day"]
    fn villains_behind_a_wall_are_never_picked() {
        let all = vec![villain(1, [4.0, 0.0, 0.0]), villain(2, [9.0, 0.0, 0.0])];
        let behind = |e: &EntityState| e.id != NetId(1);
        assert_eq!(
            pick_target(&all, Vec3::ZERO, Vec3::X, behind),
            Some(NetId(2))
        );
        let mut cycled = Vec::new();
        for _ in 0..3 {
            let t = cycle_target(
                &all,
                Vec3::ZERO,
                Vec3::ZERO,
                Vec3::X,
                None,
                &mut cycled,
                behind,
            );
            assert_eq!(t, Some(NetId(2)));
        }
        let none = |_: &EntityState| false;
        assert_eq!(pick_target(&all, Vec3::ZERO, Vec3::X, none), None);
    }

    #[test]
    #[ignore = "daily (gameplay): scripts/check.sh --daily, and CI's first run of the day"]
    fn tab_after_an_auto_target_moves_on() {
        // The attacker became the target on its own: Tab goes to another.
        let all = vec![villain(1, [5.0, 0.0, 0.0]), villain(2, [8.0, 0.0, 0.0])];
        let mut cycled = Vec::new();
        let next = cycle_target(
            &all,
            Vec3::ZERO,
            Vec3::ZERO,
            Vec3::X,
            Some(NetId(1)),
            &mut cycled,
            |_| true,
        );
        assert_eq!(next, Some(NetId(2)));
        // A lone villain stays the target.
        let mut cycled = Vec::new();
        let one = &all[..1];
        let t = cycle_target(
            one,
            Vec3::ZERO,
            Vec3::ZERO,
            Vec3::X,
            Some(NetId(1)),
            &mut cycled,
            |_| true,
        );
        assert_eq!(t, Some(NetId(1)));
    }

    #[test]
    #[ignore = "daily (gameplay): scripts/check.sh --daily, and CI's first run of the day"]
    fn an_attacker_becomes_the_target_when_none_is_set() {
        let me = NetId(9);
        let all = vec![villain(1, [5.0, 0.0, 0.0])];
        let mut punch = Fx {
            tick: 0,
            kind: FxKind::Punch,
            from: NetId(1),
            to: me,
            at: [0.0; 3],
            amount: 12,
            knock: false,
            defeat: false,
            theme: 0,
            element: 0,
        };
        assert_eq!(attacker(&punch, Some(me), &all), Some(NetId(1)));
        // A blow on someone else, or a shell landing on nobody, picks no one.
        punch.to = NetId(4);
        assert_eq!(attacker(&punch, Some(me), &all), None);
        punch.to = punch.from;
        punch.kind = FxKind::Shell;
        assert_eq!(attacker(&punch, Some(me), &all), None);
        // Warnings are not attacks.
        punch.to = me;
        punch.kind = FxKind::Warn;
        assert_eq!(attacker(&punch, Some(me), &all), None);
        // A beaten villain is not picked.
        punch.kind = FxKind::Ray;
        let mut down = all.clone();
        down[0].combat.as_mut().unwrap().status = Status::Down;
        assert_eq!(attacker(&punch, Some(me), &down), None);
    }

    #[test]
    #[ignore = "daily (gameplay): scripts/check.sh --daily, and CI's first run of the day"]
    fn the_beaten_cannot_be_targeted() {
        let mut v = villain(1, [5.0, 0.0, 0.0]);
        v.combat.as_mut().unwrap().status = Status::Down;
        assert_eq!(pick_target(&[v], Vec3::ZERO, Vec3::X, |_| true), None);
        let mut cycled = Vec::new();
        assert_eq!(
            cycle_target(
                &[v],
                Vec3::ZERO,
                Vec3::ZERO,
                Vec3::X,
                None,
                &mut cycled,
                |_| true
            ),
            None
        );
    }

    #[test]
    #[ignore = "daily (gameplay): scripts/check.sh --daily, and CI's first run of the day"]
    fn a_hero_set_down_from_the_drone_animates_again() {
        // Down, carried off to hospital, standing again: the drone's
        // hanging pose must not outlive the ride (it held every clip off).
        let mut world = World::new();
        let mut fight = FightView::new();
        let id = NetId(7);
        let mut hero = EntityState {
            id,
            kind: EntityKind::Hero,
            combat: Some(CombatState {
                health: 255,
                level: 1,
                ..Default::default()
            }),
            ..Default::default()
        };
        let mut ents = BTreeMap::new();
        let body = world
            .place(crate::citymesh::hero_mesh(true), Place::new(0.0, 0.0, 0.0))
            .expect("body");
        ents.insert(id, (body, false));
        fight.statuses(&mut world, &[hero], &mut ents);
        for status in [Status::Down, Status::Carried] {
            hero.combat.as_mut().unwrap().status = status;
            fight.statuses(&mut world, &[hero], &mut ents);
        }
        assert_eq!(fight.action(id), Some("hover"), "hangs from the drone");
        assert!(ents.is_empty(), "the body on the ground is gone");
        hero.combat.as_mut().unwrap().status = Status::Standing;
        fight.statuses(&mut world, &[hero], &mut ents);
        assert_eq!(fight.action(id), None, "walks, idles and fights again");
    }

    #[test]
    #[ignore = "on demand (looks): scripts/check.sh --on-demand"]
    fn con_colours_follow_the_level_gap() {
        assert_eq!(con_colour(1, 1), egui::Color32::from_rgb(240, 240, 240));
        assert_eq!(con_colour(2, 1), egui::Color32::from_rgb(250, 220, 60));
        assert_eq!(con_colour(1, 5), egui::Color32::from_rgb(150, 150, 150));
    }

    #[test]
    #[ignore = "daily (gameplay): scripts/check.sh --daily, and CI's first run of the day"]
    fn the_fight_sounds_are_made() {
        let _ = make_sounds();
        let _ = drone_mesh(true);
        let _ = drone_mesh(false);
        let _ = ray_gun();
    }
}
