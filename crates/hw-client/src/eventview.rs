//! City events on the client ([`hw_sim::events`]): the town's alarm (a
//! siren, a banner, the event at the head of the wrist radio and on the
//! compass and map), star shells going up over the trouble so it is seen
//! from the far side of town, and the events' machines where the server
//! has them solid: the Zorrak mothership coming down out of the sky,
//! hanging over its neighbourhood with its great beam and searching rays,
//! and leaving; the Doctor's borer drilling up through the street, and its
//! wreck and hole afterwards.
//!
//! The machines' places are functions of the event's news and the game
//! clock ([`hw_sim::events::mothership_at`], [`hw_sim::events::borer_out`]),
//! the same the server's solids use.

use crate::eventmesh;
use crate::radioview::{Radio, StoryMark};
use engine::prelude::*;
use engine::ui::egui;
use glam::{DVec2, Vec3};
use hw_gen::urban::world::TownWorld;
use hw_net::protocol::EventCraft;
use hw_net::ToClient;
use hw_sim::events::{self, EventKind, Phase};
use std::collections::BTreeMap;
use std::sync::Arc;

/// The alarm's colour on the radio, the compass and the map.
pub const ALERT_RED: egui::Color32 = egui::Color32::from_rgb(255, 86, 64);

/// An event's own colour (its star shells, its banner's glyph), sRGB.
pub fn colour(kind: EventKind) -> (u8, u8, u8) {
    match kind {
        EventKind::Invasion => (110, 255, 160),
        EventKind::SkyRaid => (90, 230, 210),
        EventKind::March => (255, 60, 70),
        EventKind::Breach => (255, 170, 60),
    }
}

/// An event as its news told it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Told {
    pub id: u32,
    pub kind: EventKind,
    pub at: Vec3,
    pub facing: DVec2,
    pub phase: Phase,
    /// The game second its phase began.
    pub since: f64,
    pub sites: u8,
    pub won: u8,
    pub lost: u8,
    pub level: u8,
}

impl Told {
    pub fn from(m: &ToClient) -> Option<Told> {
        let ToClient::CityEvent {
            id,
            kind,
            at,
            yaw,
            phase,
            since,
            sites,
            won,
            lost,
            level,
            ..
        } = m
        else {
            return None;
        };
        let a = hw_sim::props::byte_to_yaw(*yaw);
        Some(Told {
            id: *id,
            kind: EventKind::from_code(*kind)?,
            at: Vec3::from_array(*at),
            facing: DVec2::new(a.sin(), a.cos()),
            phase: Phase::from_code(*phase)?,
            since: *since as f64 * hw_sim::DT,
            sites: *sites,
            won: *won,
            lost: *lost,
            level: *level,
        })
    }
}

/// What an event has in the world.
struct Live {
    told: Told,
    /// The mothership, its great beam and its searching rays.
    ship: Option<LodId>,
    beam: Option<EntityId>,
    rays: Vec<EntityId>,
    /// The borer's hull, its drill, and the broken street it came through.
    hull: Option<LodId>,
    drill: Option<EntityId>,
    hole: Option<LodId>,
    turn: f32,
    emitters: Vec<EmitterId>,
    /// Its own noise: the mothership's hum, the drill's grind.
    voice: Option<SoundId>,
    /// The raiders' airships and saucers flying in during the alarm (the
    /// raids draw their own once they are there).
    craft: Vec<(EventCraft, Option<LodId>)>,
    /// Where the first of them is now (screenshots).
    craft_at: Option<Vec3>,
}

impl Live {
    fn new(told: Told) -> Self {
        Live {
            told,
            ship: None,
            beam: None,
            rays: Vec::new(),
            hull: None,
            drill: None,
            hole: None,
            turn: 0.0,
            emitters: Vec::new(),
            voice: None,
            craft: Vec::new(),
            craft_at: None,
        }
    }

    /// The raiders' craft where the game clock has them, `age` seconds
    /// into the event's phase.
    fn fly_in(&mut self, world: &mut World, age: f64, clock: f32) {
        self.craft_at = None;
        if self.told.phase != Phase::Alarm {
            for (_, l) in self.craft.drain(..) {
                if let Some(l) = l {
                    world.despawn_lod(l);
                }
            }
            return;
        }
        let left = events::ALARM_SECONDS - age;
        for (c, lod) in self.craft.iter_mut() {
            let moor = Vec3::from_array(c.at).as_dvec3();
            let at = if c.saucer {
                hw_sim::roosts::saucer_arrival(moor, hw_core::det::dir2(c.yaw as f64), left)
            } else {
                Some(hw_sim::roosts::raid_arrival(
                    moor,
                    c.yaw as f64,
                    c.clear as f64,
                    left,
                ))
            };
            let Some(at) = at.map(|p| p.as_vec3()) else {
                continue;
            };
            self.craft_at.get_or_insert(at);
            let place = if c.saucer {
                Place::new(at.x, at.y, at.z)
                    .with_yaw_deg(clock * 24.0 + (left * left) as f32 * 60.0)
                    .with_roll_deg(8.0 * (left as f32 - 1.8).clamp(0.0, 1.0))
            } else {
                // Nose a little down while it still comes on.
                let coming = ((at - moor.as_vec3()).length() / 30.0).min(1.0);
                Place::new(at.x, at.y, at.z)
                    .with_yaw_deg(c.yaw.to_degrees())
                    .with_pitch_deg(3.0 * coming)
            };
            match lod {
                Some(l) => {
                    let _ = world.set_lod_places(*l, &[place]);
                }
                None => {
                    let levels = if c.saucer {
                        crate::factionview::saucer_levels()
                    } else {
                        crate::factionview::airship_levels()
                    };
                    *lod = world.spawn_lod_at(levels, &[place]).ok();
                }
            }
        }
    }

    fn clear(&mut self, world: &mut World) {
        for l in self
            .ship
            .take()
            .into_iter()
            .chain(self.hull.take())
            .chain(self.hole.take())
        {
            world.despawn_lod(l);
        }
        for e in self
            .beam
            .take()
            .into_iter()
            .chain(self.drill.take())
            .chain(self.rays.drain(..))
        {
            world.despawn(e);
        }
        for e in self.emitters.drain(..) {
            let _ = world.particles_mut().stop(e);
        }
        if let Some(v) = self.voice.take() {
            world.stop_sound(v, 1.5);
        }
        for (_, l) in self.craft.drain(..) {
            if let Some(l) = l {
                world.despawn_lod(l);
            }
        }
    }
}

/// A star shell: fired from the street, it climbs, hangs and sinks.
struct Flare {
    entity: EntityId,
    from: Vec3,
    drift: Vec3,
    age: f32,
}

/// How high a star shell climbs (m), how long it takes (s), and how long
/// it burns in all.
const FLARE_HIGH: f32 = 210.0;
const FLARE_CLIMB: f32 = 4.5;
const FLARE_BURNS: f32 = 26.0;
/// One goes up this often while an event is on (s).
const FLARE_EVERY: f32 = 7.0;

impl Flare {
    fn at(&self) -> Vec3 {
        let up = if self.age < FLARE_CLIMB {
            // Fast off the ground, slowing to its top.
            let s = self.age / FLARE_CLIMB;
            FLARE_HIGH * (1.0 - (1.0 - s) * (1.0 - s))
        } else {
            FLARE_HIGH - (self.age - FLARE_CLIMB) * 3.2
        };
        self.from + Vec3::Y * up + self.drift * self.age
    }
}

/// The big words over the screen when an event's state changes.
struct Banner {
    kind: EventKind,
    head: &'static str,
    line: String,
    good: bool,
    age: f32,
}

const BANNER_SECONDS: f32 = 7.0;

#[derive(Clone)]
struct Sounds {
    siren: Sound,
    hum: Sound,
    grind: Sound,
    rumble: Sound,
    boom: Sound,
    horn: Sound,
    fanfare: Sound,
    klaxon: Sound,
}

fn make_sounds() -> Option<Sounds> {
    let load = |name: &str, b: &'static [u8]| match Sound::from_bytes(b.to_vec()) {
        Ok(s) => Some(s),
        Err(e) => {
            eprintln!("event sound {name}: {e}");
            None
        }
    };
    Some(Sounds {
        siren: load(
            "air_raid_siren",
            include_bytes!("../assets/sound/air_raid_siren.ogg"),
        )?,
        hum: load(
            "mothership_hum",
            include_bytes!("../assets/sound/mothership_hum.ogg"),
        )?,
        grind: load(
            "drill_grind",
            include_bytes!("../assets/sound/drill_grind.ogg"),
        )?,
        rumble: load(
            "geyser_rumble",
            include_bytes!("../assets/sound/geyser_rumble.ogg"),
        )?,
        boom: load("boom", include_bytes!("../assets/sound/boom.ogg"))?,
        horn: load(
            "airship_horn",
            include_bytes!("../assets/sound/airship_horn.ogg"),
        )?,
        fanfare: load("fanfare", include_bytes!("../assets/sound/fanfare.ogg"))?,
        klaxon: load("klaxon", include_bytes!("../assets/robots/klaxon.ogg"))?,
    })
}

/// The city events as this player sees and hears them.
#[derive(Default)]
pub struct EventView {
    /// The town plan: where the mothership hangs clear of the roofs.
    pub town: Option<Arc<TownWorld>>,
    live: BTreeMap<u32, Live>,
    flares: Vec<Flare>,
    next_flare: f32,
    fired: u32,
    banner: Option<Banner>,
    sounds: Option<Sounds>,
    loading: Option<std::sync::mpsc::Receiver<Option<Sounds>>>,
    /// The town's siren, and how long it has wailed (s).
    siren: Option<(SoundId, f32)>,
    /// Sounds to play once they are loaded: (which, where, how loud).
    cues: Vec<(Cue, Option<Vec3>, f32)>,
    clock: f32,
}

#[derive(Clone, Copy, PartialEq)]
enum Cue {
    Siren,
    Rumble,
    Boom,
    Horn,
    Fanfare,
    Klaxon,
}

impl EventView {
    /// The event that is on (not what an earlier one left behind).
    pub fn current(&self) -> Option<&Told> {
        self.live
            .values()
            .map(|l| &l.told)
            .find(|t| t.phase != Phase::Aftermath)
    }

    /// Where the first raider flying in is now, for screenshots.
    pub fn craft_at(&self) -> Option<Vec3> {
        self.live.values().find_map(|l| l.craft_at)
    }

    /// Where the mothership is now, for screenshots.
    pub fn ship_at(&self, now: f64) -> Option<Vec3> {
        let w = self.town.as_ref()?;
        self.live.values().find_map(|l| {
            let t = &l.told;
            (t.kind == EventKind::Invasion).then_some(())?;
            let hover = events::mothership_hover(w, t.at.as_dvec3());
            events::mothership_at(hover, t.id, t.phase, now - t.since).map(|p| p.as_vec3())
        })
    }

    /// An event's news; false for other messages.
    pub fn hear(&mut self, world: &mut World, m: &ToClient, radio: &mut Radio) -> bool {
        let Some(told) = Told::from(m) else {
            return matches!(m, ToClient::CityEvent { .. });
        };
        if told.phase == Phase::Over {
            if let Some(mut l) = self.live.remove(&told.id) {
                l.clear(world);
            }
            return true;
        }
        let before = self.live.get(&told.id).map(|l| l.told);
        let live = self.live.entry(told.id).or_insert_with(|| Live::new(told));
        live.told = told;
        if let ToClient::CityEvent { craft, .. } = m {
            // Told once, with the alarm (a late joiner hears it again).
            if told.phase == Phase::Alarm && live.craft.is_empty() {
                live.craft = craft.iter().map(|c| (*c, None)).collect();
            }
        }
        let name = told.kind.name();
        let turned = before.map(|b| b.phase) != Some(told.phase);
        match told.phase {
            Phase::Alarm if turned => {
                self.banner = Some(Banner {
                    kind: told.kind,
                    head: "CITY ALERT",
                    line: format!("{name}!"),
                    good: false,
                    age: 0.0,
                });
                radio.flash = Some((format!("All heroes: {name}!"), 7.0));
                self.cues.push((Cue::Siren, None, 0.5));
                match told.kind {
                    EventKind::SkyRaid => self.cues.push((Cue::Horn, Some(told.at), 1.0)),
                    EventKind::March => self.cues.push((Cue::Klaxon, Some(told.at), 1.0)),
                    EventKind::Breach => self.cues.push((Cue::Rumble, Some(told.at), 1.0)),
                    EventKind::Invasion => {}
                }
                self.next_flare = 0.5;
            }
            Phase::Underway => {
                if let Some(b) = before.filter(|b| b.phase == Phase::Underway) {
                    // A site ended.
                    let word = if told.won > b.won {
                        format!("{} of {} beaten back!", told.won, told.sites)
                    } else {
                        "One lot got away.".to_string()
                    };
                    radio.flash = Some((word, 4.0));
                } else if turned && told.kind != EventKind::Invasion {
                    // They are here: the ground or the sky answers.
                    self.cues.push((Cue::Boom, Some(told.at), 1.0));
                }
            }
            Phase::Won if turned => {
                let all = told.won >= told.sites;
                self.banner = Some(Banner {
                    kind: told.kind,
                    head: if all {
                        "THE CITY IS SAVED"
                    } else {
                        "DRIVEN OFF"
                    },
                    line: match (told.kind, all) {
                        (EventKind::Invasion, _) => "The mothership turns tail.".into(),
                        (EventKind::SkyRaid, true) => "Not a crate left the street.".into(),
                        (EventKind::SkyRaid, false) => "The fleet runs with what it has.".into(),
                        (EventKind::March, _) => "The Doctor's machines lie in the street.".into(),
                        (EventKind::Breach, _) => "The borer will drill no more.".into(),
                    },
                    good: true,
                    age: 0.0,
                });
                self.cues.push((Cue::Fanfare, None, 0.8));
                self.stop_siren(world);
            }
            Phase::Lost if turned => {
                self.banner = Some(Banner {
                    kind: told.kind,
                    head: "THEY GOT AWAY",
                    line: match told.kind {
                        EventKind::Invasion => "The mothership leaves with its catch.".into(),
                        EventKind::SkyRaid => "The fleet sails off heavy with loot.".into(),
                        EventKind::March => "The colossus walks home unbeaten.".into(),
                        EventKind::Breach => "The borer sinks back with its haul.".into(),
                    },
                    good: false,
                    age: 0.0,
                });
                self.stop_siren(world);
            }
            _ => {}
        }
        true
    }

    fn stop_siren(&mut self, world: &mut World) {
        if let Some((v, _)) = self.siren.take() {
            world.stop_sound(v, 3.0);
        }
    }

    /// Everything gone (the world is left).
    pub fn clear(&mut self, world: &mut World) {
        for (_, mut l) in std::mem::take(&mut self.live) {
            l.clear(world);
        }
        for f in self.flares.drain(..) {
            world.despawn(f.entity);
        }
        self.stop_siren(world);
        self.banner = None;
        self.cues.clear();
    }

    fn load_sounds(&mut self) {
        if self.sounds.is_some() {
            return;
        }
        match &self.loading {
            None => {
                let (tx, rx) = std::sync::mpsc::channel();
                engine::parallel::spawn_background("event sounds", move || {
                    let _ = tx.send(make_sounds());
                })
                .expect("a thread for event sounds");
                self.loading = Some(rx);
            }
            Some(rx) => {
                if let Ok(s) = rx.try_recv() {
                    self.sounds = s;
                    if self.sounds.is_none() {
                        // Not to be had: say nothing more about it.
                        self.cues.clear();
                    }
                }
            }
        }
    }

    /// Each frame: the machines where the game clock has them (`now`, game
    /// seconds), star shells, sounds, and the event's line on the radio.
    pub fn update(&mut self, world: &mut World, dt: f32, now: f64, radio: &mut Radio) {
        self.clock += dt;
        if !self.live.is_empty() || !self.cues.is_empty() {
            self.load_sounds();
        }
        self.play_cues(world);
        if let Some((v, age)) = self.siren.as_mut() {
            // It winds down by itself after a while: the fight has its own
            // noise.
            *age += dt;
            if *age > 38.0 {
                world.stop_sound(*v, 6.0);
                self.siren = None;
            }
        }
        let town = self.town.clone();
        let sounds = self.sounds.clone();
        for live in self.live.values_mut() {
            let age = now - live.told.since;
            live.fly_in(world, age, self.clock);
            match live.told.kind {
                EventKind::Invasion => {
                    if let Some(w) = &town {
                        mothership(world, live, w, age, self.clock, sounds.as_ref());
                    }
                }
                EventKind::Breach => borer(world, live, age, dt, sounds.as_ref()),
                EventKind::SkyRaid | EventKind::March => {}
            }
        }
        self.star_shells(world, dt);
        if let Some(b) = self.banner.as_mut() {
            b.age += dt;
            if b.age > BANNER_SECONDS {
                self.banner = None;
            }
        }
        radio.event = self.current().map(|t| StoryMark {
            heading: "CITY ALERT".into(),
            goal: match t.phase {
                Phase::Alarm => t.kind.name().to_string(),
                Phase::Underway => {
                    format!("{}: {} of {} beaten back", t.kind.name(), t.won, t.sites)
                }
                Phase::Won => "The city is safe.".to_string(),
                _ => "They got away.".to_string(),
            },
            at: matches!(t.phase, Phase::Alarm | Phase::Underway).then_some(t.at),
            gauge: None,
        });
    }

    fn play_cues(&mut self, world: &mut World) {
        let Some(s) = self.sounds.clone() else {
            return;
        };
        for (cue, at, vol) in std::mem::take(&mut self.cues) {
            let clip = match cue {
                Cue::Siren => &s.siren,
                Cue::Rumble => &s.rumble,
                Cue::Boom => &s.boom,
                Cue::Horn => &s.horn,
                Cue::Fanfare => &s.fanfare,
                Cue::Klaxon => &s.klaxon,
            };
            if cue == Cue::Siren {
                // The whole town hears it, wherever one stands.
                self.stop_siren(world);
                let play = PlaySound::ambient()
                    .looped()
                    .volume(vol)
                    .bus(Bus::Ambience)
                    .fade_in(1.0);
                self.siren = Some((world.play_sound(clip, play), 0.0));
                continue;
            }
            let play = match at {
                // Heard across town, as big things are.
                Some(p) => PlaySound::at(p + Vec3::Y * 8.0)
                    .volume(vol)
                    .range(40.0, 1400.0),
                None => PlaySound::ambient().volume(vol).bus(Bus::Ui),
            };
            world.play_sound(clip, play);
        }
    }

    /// Star shells over every event that is on.
    fn star_shells(&mut self, world: &mut World, dt: f32) {
        let on: Vec<(Vec3, EventKind)> = self
            .live
            .values()
            .map(|l| &l.told)
            .filter(|t| matches!(t.phase, Phase::Alarm | Phase::Underway))
            .map(|t| (t.at, t.kind))
            .collect();
        self.next_flare -= dt;
        if !on.is_empty() && self.next_flare <= 0.0 {
            self.next_flare = FLARE_EVERY;
            for (at, kind) in on {
                // From a street corner or two away, a different one each
                // time, leaning on the wind.
                self.fired += 1;
                let a = self.fired as f32 * 2.4;
                let from = at + Vec3::new(a.cos(), 0.0, a.sin()) * 38.0;
                let (r, g, b) = colour(kind);
                let Ok(entity) = world.place(
                    eventmesh::flare(Color::rgb(r, g, b)),
                    Place::new(from.x, from.y, from.z),
                ) else {
                    continue;
                };
                let _ = world.particles_mut().burst(
                    ParticleEmitter::smoke(from + Vec3::Y * 1.5, 1.2)
                        .with_color(Color::rgba(230, 226, 220, 150)),
                );
                self.flares.push(Flare {
                    entity,
                    from,
                    drift: Vec3::new((a * 0.7).sin() * 1.6, 0.0, (a * 0.7).cos() * 1.6),
                    age: 0.0,
                });
            }
        }
        let clock = self.clock;
        self.flares.retain_mut(|f| {
            f.age += dt;
            if f.age > FLARE_BURNS {
                world.despawn(f.entity);
                return false;
            }
            let p = f.at();
            // It flickers, and gutters out at the end.
            let burn = ((FLARE_BURNS - f.age) / 4.0).clamp(0.0, 1.0);
            let flick = 0.86 + 0.14 * (clock * 23.0 + f.from.x).sin();
            let _ = world.set_place(
                f.entity,
                Place::new(p.x, p.y, p.z).with_scale((burn * flick).max(0.02)),
            );
            true
        });
    }

    /// The banner over the screen while an event's state is fresh.
    pub fn hud(&self, ctx: &egui::Context, eye: Vec3, look: Vec3) {
        let Some(b) = &self.banner else {
            return;
        };
        let screen = ctx.screen_rect();
        let fade =
            ((BANNER_SECONDS - b.age) / 0.8).clamp(0.0, 1.0) * (b.age / 0.25).clamp(0.0, 1.0);
        let painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new("city event banner"),
        ));
        let t = crate::uikit::now(ctx);
        let still = crate::uikit::reduced_motion(ctx);
        // It drops in from above.
        let drop = if still {
            0.0
        } else {
            (1.0 - (b.age / 0.35).clamp(0.0, 1.0)).powi(2) * -70.0
        };
        let c = egui::pos2(screen.center().x, screen.top() + 128.0 + drop);
        let (hr, hg, hb) = colour(b.kind);
        let own = egui::Color32::from_rgb(hr, hg, hb);
        let head_col = if b.good {
            crate::uikit::GOLD_LIGHT
        } else {
            ALERT_RED
        };
        // A navy plate with a rim in the alarm's colour.
        let w = 560.0_f32.min(screen.width() - 40.0);
        let r = egui::Rect::from_center_size(c, egui::vec2(w, 96.0));
        crate::googie::panel(&painter, r, 16.0, 0.94 * fade, b.kind.code() as u32 + 3);
        let rim = crate::uikit::with_alpha(head_col, fade);
        painter.add(egui::Shape::closed_line(
            crate::googie::outline(r, 16.0, 6.0),
            egui::Stroke::new(2.5_f32, rim),
        ));
        // The alarm's lamp: it pulses while the news is bad.
        let pulse = if b.good || still {
            1.0
        } else {
            0.6 + 0.4 * (t * 7.0).sin().abs()
        };
        let lamp = egui::pos2(r.left() + 56.0, c.y);
        painter.circle_filled(
            lamp,
            36.0,
            crate::uikit::with_alpha(egui::Color32::from_rgb(12, 20, 40), fade),
        );
        painter.circle_stroke(
            lamp,
            36.0,
            egui::Stroke::new(3.0_f32, crate::uikit::with_alpha(own, fade * pulse)),
        );
        glyph(
            &painter,
            b.kind,
            lamp,
            24.0,
            crate::uikit::with_alpha(own, fade * (0.5 + 0.5 * pulse)),
        );
        let x = r.left() + 108.0;
        painter.text(
            egui::pos2(x, c.y - 30.0),
            egui::Align2::LEFT_TOP,
            b.head,
            crate::uikit::logo_font(ctx, 30.0),
            crate::uikit::with_alpha(head_col, fade),
        );
        crate::uikit::fit_text(
            &painter,
            egui::pos2(x, c.y + 6.0),
            &b.line,
            crate::uikit::ui_font(ctx, 17.0),
            crate::uikit::with_alpha(egui::Color32::from_rgb(240, 236, 224), fade),
            r.right() - x - 14.0,
        );
        // Where: how far and which way, while there is somewhere to go.
        if let Some(told) = self
            .current()
            .filter(|t| !b.good && t.phase == Phase::Alarm)
        {
            let d = told.at - eye;
            let flat = glam::Vec2::new(d.x, d.z);
            let ahead = glam::Vec2::new(look.x, look.z).normalize_or_zero();
            painter.text(
                egui::pos2(x, c.y + 28.0),
                egui::Align2::LEFT_TOP,
                format!(
                    "{:.0} m at {} o'clock: follow the star shells",
                    flat.length(),
                    crate::radioview::clock(ahead, flat)
                ),
                crate::uikit::ui_font(ctx, 13.0),
                crate::uikit::with_alpha(crate::uikit::GOLD, fade),
            );
        }
    }
}

/// An event's glyph, about `r` in radius round `c`: a saucer, an airship,
/// a robot's head, a drill.
pub fn glyph(painter: &egui::Painter, kind: EventKind, c: egui::Pos2, r: f32, col: egui::Color32) {
    use egui::{pos2, vec2, Shape, Stroke};
    let dark = egui::Color32::from_rgba_unmultiplied(12, 20, 40, col.a());
    match kind {
        EventKind::Invasion => {
            // A dome on a disc, three rays under it.
            painter.add(Shape::ellipse_filled(
                c - vec2(0.0, r * 0.3),
                vec2(r * 0.42, r * 0.4),
                col,
            ));
            painter.add(Shape::ellipse_filled(c, vec2(r, r * 0.3), col));
            for k in -1..=1 {
                let x = k as f32 * r * 0.45;
                painter.line_segment(
                    [c + vec2(x * 0.6, r * 0.42), c + vec2(x * 1.3, r * 0.95)],
                    Stroke::new(r * 0.12, col),
                );
            }
        }
        EventKind::SkyRaid => {
            // An envelope with tail fins, a gondola slung under it.
            painter.add(Shape::ellipse_filled(
                c - vec2(0.0, r * 0.2),
                vec2(r, r * 0.42),
                col,
            ));
            painter.add(Shape::convex_polygon(
                vec![
                    c + vec2(-r * 0.75, -r * 0.2),
                    c + vec2(-r * 1.1, -r * 0.7),
                    c + vec2(-r * 1.1, r * 0.3),
                ],
                col,
                Stroke::NONE,
            ));
            painter.rect_filled(
                egui::Rect::from_center_size(c + vec2(0.05 * r, r * 0.5), vec2(r * 0.8, r * 0.26)),
                r * 0.08,
                col,
            );
            for x in [-0.25, 0.3] {
                painter.line_segment(
                    [c + vec2(x * r, r * 0.15), c + vec2(x * r, r * 0.4)],
                    Stroke::new(r * 0.07, col),
                );
            }
        }
        EventKind::March => {
            // A robot's head: a helmet, two eyes, an aerial.
            let head =
                egui::Rect::from_center_size(c + vec2(0.0, r * 0.12), vec2(r * 1.5, r * 1.3));
            painter.rect_filled(head, r * 0.3, col);
            for x in [-0.36, 0.36] {
                painter.circle_filled(c + vec2(x * r, 0.0), r * 0.2, dark);
            }
            painter.rect_filled(
                egui::Rect::from_center_size(c + vec2(0.0, r * 0.48), vec2(r * 0.8, r * 0.14)),
                0.0,
                dark,
            );
            painter.line_segment(
                [c + vec2(0.0, -r * 0.5), c + vec2(0.0, -r)],
                Stroke::new(r * 0.1, col),
            );
            painter.circle_filled(c + vec2(0.0, -r), r * 0.13, col);
        }
        EventKind::Breach => {
            // A drill's cone coming up out of broken ground.
            painter.add(Shape::convex_polygon(
                vec![
                    c + vec2(0.0, -r),
                    c + vec2(r * 0.62, r * 0.45),
                    c + vec2(-r * 0.62, r * 0.45),
                ],
                col,
                Stroke::NONE,
            ));
            for k in 0..3 {
                let y = -r * 0.45 + k as f32 * r * 0.34;
                let w = r * (0.2 + 0.17 * k as f32);
                painter.line_segment(
                    [c + vec2(-w, y + r * 0.16), c + vec2(w, y - r * 0.05)],
                    Stroke::new(r * 0.1, dark),
                );
            }
            painter.line_segment(
                [pos2(c.x - r, c.y + r * 0.6), pos2(c.x + r, c.y + r * 0.6)],
                Stroke::new(r * 0.14, col),
            );
            for x in [-0.8, 0.85] {
                painter.line_segment(
                    [c + vec2(x * r, r * 0.6), c + vec2(x * r * 1.2, r * 0.25)],
                    Stroke::new(r * 0.1, col),
                );
            }
        }
    }
}

/// The mothership where the clock has it, its beam and rays.
fn mothership(
    world: &mut World,
    live: &mut Live,
    w: &TownWorld,
    age: f64,
    clock: f32,
    sounds: Option<&Sounds>,
) {
    let t = live.told;
    let hover = events::mothership_hover(w, t.at.as_dvec3());
    let Some(at) = events::mothership_at(hover, t.id, t.phase, age) else {
        live.clear(world);
        return;
    };
    let at = at.as_vec3();
    // It turns slowly, the way its little saucers do.
    let place = Place::new(at.x, at.y, at.z).with_yaw_deg(clock * 7.0);
    match live.ship {
        Some(l) => {
            let _ = world.set_lod_places(l, &[place]);
        }
        None => {
            live.ship = world
                .spawn_lod_at(eventmesh::mothership_levels(), &[place])
                .ok();
        }
    }
    let lens = at - Vec3::Y * (eventmesh::MOTHERSHIP_LENS as f32 - 0.2);
    // The great beam, while it hangs there.
    if t.phase == Phase::Underway {
        if live.beam.is_none() {
            let len = lens.y - t.at.y;
            let (r, g, b) = colour(t.kind);
            live.beam = world
                .place(
                    eventmesh::light_cone(len, 4.0, 15.0, Color::rgb(r, g, b), 1.3),
                    Place::new(lens.x, lens.y, lens.z),
                )
                .ok();
        }
    } else if let Some(e) = live.beam.take() {
        world.despawn(e);
    }
    // Three thin rays sweep the streets round it as it comes and hangs.
    if matches!(t.phase, Phase::Alarm | Phase::Underway) {
        if live.rays.is_empty() {
            for _ in 0..3 {
                let mesh = eventmesh::light_cone(260.0, 0.8, 9.0, Color::rgb(190, 255, 215), 0.4);
                if let Ok(e) = world.place(mesh, Place::new(lens.x, lens.y, lens.z)) {
                    live.rays.push(e);
                }
            }
        }
        for (k, e) in live.rays.iter().enumerate() {
            let k = k as f32;
            let tilt = 24.0 + 9.0 * (clock * 0.31 + k * 2.1).sin();
            let from = lens
                + Vec3::new((k * 2.094).cos(), 0.0, (k * 2.094).sin())
                    * (hw_sim::events::MOTHERSHIP_RADIUS as f32 * 0.42);
            let _ = world.set_place(
                *e,
                Place::new(from.x, from.y + 1.0, from.z)
                    .with_yaw_deg(k * 120.0 + clock * (11.0 + k * 3.0))
                    .with_pitch_deg(tilt),
            );
        }
    } else {
        for e in live.rays.drain(..) {
            world.despawn(e);
        }
    }
    // Its hum, heard a long way off.
    match (live.voice, sounds) {
        (Some(v), _) => world.audio_mut().set_position(v, at),
        (None, Some(s)) => {
            let play = PlaySound::at(at)
                .looped()
                .volume(1.0)
                .range(60.0, 900.0)
                .fade_in(2.0);
            live.voice = Some(world.play_sound(&s.hum, play));
        }
        _ => {}
    }
}

/// The borer as far out of the street as the clock has it, its drill
/// turning while it works, steam and dust; its wreck and hole afterwards.
fn borer(world: &mut World, live: &mut Live, age: f64, dt: f32, sounds: Option<&Sounds>) {
    let t = live.told;
    let stopped = t.won > 0;
    let out = events::borer_out(t.phase, age, stopped);
    let at = t.at.as_dvec3();
    let yaw = t.facing.x.atan2(t.facing.y).to_degrees() as f32;
    let pitch = -(events::BORER_PITCH.to_degrees() as f32);
    // The street breaks open as its nose comes through.
    if out > 0.02 && live.hole.is_none() {
        let place = Place::new(t.at.x, t.at.y, t.at.z).with_yaw_deg(yaw);
        live.hole = world
            .spawn_lod_at(
                crate::factionview::broken_ground_levels(4.4, true, false),
                &[place],
            )
            .ok();
        if t.phase == Phase::Alarm {
            let ps = world.particles_mut();
            let _ = ps.burst(ParticleEmitter::dust(
                t.at + Vec3::Y * 0.6,
                9.0,
                Color::rgb(120, 104, 86),
            ));
            let _ = ps.burst(ParticleEmitter::sparks(
                t.at + Vec3::Y * 1.2,
                Vec3::Y * 7.0,
                90,
            ));
            if let Some(s) = sounds {
                world.play_sound(
                    &s.boom,
                    PlaySound::at(t.at + Vec3::Y * 2.0).range(30.0, 1200.0),
                );
            }
        }
    }
    if out <= 0.02 {
        // Under the street: nothing of it to draw (the hole stays).
        if let Some(l) = live.hull.take() {
            world.despawn_lod(l);
        }
        if let Some(e) = live.drill.take() {
            world.despawn(e);
        }
        for e in live.emitters.drain(..) {
            let _ = world.particles_mut().stop(e);
        }
        if let Some(v) = live.voice.take() {
            world.stop_sound(v, 1.0);
        }
        return;
    }
    let tail = events::borer_axis(at, t.facing, out, 0.0).as_vec3();
    let root = events::borer_axis(at, t.facing, out, events::BORER_HULL).as_vec3();
    let place = Place::new(tail.x, tail.y, tail.z)
        .with_yaw_deg(yaw)
        .with_pitch_deg(pitch);
    match live.hull {
        Some(l) => {
            let _ = world.set_lod_places(l, &[place]);
        }
        None => {
            live.hull = world
                .spawn_lod_at(eventmesh::borer_hull_levels(), &[place])
                .ok();
        }
    }
    // The drill turns while the borer is alive: fast as it cuts its way
    // up or down, idling while its crew is at work.
    let moving = matches!(t.phase, Phase::Alarm | Phase::Lost) && out < 0.999;
    let alive = matches!(t.phase, Phase::Alarm | Phase::Underway | Phase::Lost);
    if alive {
        live.turn += dt * if moving { 420.0 } else { 70.0 };
    }
    let drill_place = Place::new(root.x, root.y, root.z)
        .with_yaw_deg(yaw)
        .with_pitch_deg(pitch)
        .with_roll_deg(live.turn % 360.0);
    match live.drill {
        Some(e) => {
            let _ = world.set_place(e, drill_place);
        }
        None => {
            live.drill = world
                .place(
                    eventmesh::borer_drill(crate::carmesh::Lod::Near),
                    drill_place,
                )
                .ok();
        }
    }
    // Steam from its stacks while it lives; black smoke from a wreck.
    if live.emitters.is_empty() {
        let stacks = events::borer_axis(at, t.facing, out, 1.4).as_vec3() + Vec3::Y * 4.2;
        let e = if alive {
            ParticleEmitter::smoke(stacks, 1.2)
                .with_rate(9.0)
                .with_velocity(Vec3::Y * 3.5)
                .with_color(Color::rgba(236, 236, 240, 170))
        } else {
            ParticleEmitter::smoke(stacks, 1.6)
                .with_rate(7.0)
                .with_velocity(Vec3::Y * 2.2)
                .with_color(Color::rgba(34, 32, 32, 190))
        };
        if let Ok(e) = world.particles_mut().start(e) {
            live.emitters.push(e);
        }
    }
    if !alive && live.emitters.len() == 1 && t.phase == Phase::Won && age < 1.0 {
        // Stopped: its boiler lets go.
        for e in live.emitters.drain(..) {
            let _ = world.particles_mut().stop(e);
        }
        let _ = world.particles_mut().burst(ParticleEmitter::sparks(
            root + Vec3::Y,
            Vec3::Y * 5.0,
            120,
        ));
    }
    if moving {
        let _ = world.particles_mut().burst(
            ParticleEmitter::dust(t.at + Vec3::Y * 0.5, 4.0, Color::rgb(120, 104, 86))
                .with_burst_count(2),
        );
    }
    // The drill's grind, louder as it cuts.
    match (live.voice, sounds, alive) {
        (Some(v), _, true) => {
            let a = world.audio_mut();
            a.set_volume(v, if moving { 1.0 } else { 0.35 });
            a.set_pitch(v, if moving { 1.15 } else { 0.8 });
        }
        (Some(v), _, false) => {
            world.stop_sound(v, 1.5);
            live.voice = None;
        }
        (None, Some(s), true) => {
            let play = PlaySound::at(root)
                .looped()
                .volume(0.35)
                .range(12.0, 420.0)
                .fade_in(0.6);
            live.voice = Some(world.play_sound(&s.grind, play));
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn news(phase: u8, won: u8) -> ToClient {
        ToClient::CityEvent {
            id: 5,
            kind: EventKind::Breach.code(),
            at: [10.0, 2.0, -30.0],
            yaw: 64,
            phase,
            since: 900,
            sites: 2,
            won,
            lost: 0,
            level: 4,
            craft: Vec::new(),
        }
    }

    #[test]
    fn an_event_is_told_on_the_radio_until_it_is_over() {
        let mut world = World::new();
        let mut radio = Radio::default();
        let mut view = EventView::default();
        assert!(view.hear(&mut world, &news(0, 0), &mut radio));
        let t = *view.current().expect("the alarm");
        assert_eq!((t.kind, t.phase), (EventKind::Breach, Phase::Alarm));
        assert!((t.since - 30.0).abs() < 1e-9);
        assert!(radio.flash.as_ref().unwrap().0.contains("borer"));
        view.update(&mut world, 0.1, 31.0, &mut radio);
        let mark = radio.event.clone().expect("on the radio");
        assert_eq!(mark.at, Some(t.at));
        // Under way and a site won: the count moves.
        view.hear(&mut world, &news(1, 0), &mut radio);
        view.hear(&mut world, &news(1, 1), &mut radio);
        view.update(&mut world, 0.1, 70.0, &mut radio);
        assert!(radio.event.as_ref().unwrap().goal.contains("1 of 2"));
        // What a breach leaves is no alarm; gone, nothing is left.
        view.hear(&mut world, &news(4, 1), &mut radio);
        view.update(&mut world, 0.1, 120.0, &mut radio);
        assert!(view.current().is_none() && radio.event.is_none());
        assert_eq!(view.live.len(), 1);
        view.hear(&mut world, &news(5, 1), &mut radio);
        assert!(view.live.is_empty());
        assert!(!view.hear(
            &mut world,
            &ToClient::CarsCleared { cars: vec![] },
            &mut radio
        ));
    }

    #[test]
    fn a_star_shell_climbs_hangs_and_sinks() {
        let f = |age| Flare {
            entity: EntityId::from_raw(1),
            from: Vec3::ZERO,
            drift: Vec3::ZERO,
            age,
        };
        assert!(f(0.0).at().y < 1.0);
        assert!((f(FLARE_CLIMB).at().y - FLARE_HIGH).abs() < 0.5);
        assert!(f(FLARE_BURNS).at().y > 100.0, "burnt out before it lands");
        assert!(f(FLARE_BURNS).at().y < f(FLARE_CLIMB).at().y);
    }
}
