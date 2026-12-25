//! The hero's base in the game: their trophies under the glass bells of
//! the town's base (`hw_gen::urban::herobase`, drawn by `basemesh` with
//! the other landmarks), the room's own light, and the brass plate read
//! out when the hero stands in front of a plinth.
//!
//! The shelf (`trophies::Shelf`) is the hero's own and lives in their
//! file; this view fills it from the deeds the paper prints and from the
//! city events' endings, and `main` saves it. Every player sees their own
//! trophies in the town's base.
//!
//! The trophies are drawn only while the hero is near the base, and their
//! meshes are made on a worker thread.

use crate::basemesh;
use crate::headlines::Deed;
use crate::trophies::{Shelf, Tier, Trophy};
use engine::egui;
use engine::lamps::{Lamp, LampId};
use engine::parallel::Job;
use engine::prelude::*;
use glam::DVec2;
use hw_gen::urban::herobase::{self, Base};
use hw_gen::urban::landmarks::{Landmark, LandmarkKind};
use hw_gen::urban::world::TownWorld;
use hw_net::ToClient;
use hw_sim::events::{EventKind, Phase};
use std::collections::BTreeMap;

/// The trophies are drawn, and the room lit, within this of the base (m).
const SHOW: f32 = 90.0;
/// A plinth's plate is read from this near (m, in plan).
const READ: f64 = 1.75;

/// A trophy made on the worker: its plinth, what it shows, its mesh.
type Made = (usize, (Tier, String), PreparedMesh);

/// A new trophy, or an old one won again, to tell the player of.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Word {
    pub trophy: Trophy,
    /// New on the shelf (or taken from a new nemesis).
    pub new: bool,
    pub text: String,
}

#[derive(Default)]
pub struct BaseView {
    /// The hero's trophies (saved by `main` when they change).
    pub shelf: Shelf,
    /// The town's base and the yaw (degrees) it stands at.
    site: Option<(Landmark, Base, f32)>,
    /// The trophies in the world: by plinth, with what they show.
    drawn: BTreeMap<usize, (EntityId, (Tier, String))>,
    /// Trophies being made, and the count of [`Self::load`]s they are for.
    making: Option<(Job<Vec<Made>>, u64)>,
    loads: u64,
    lamps: Vec<LampId>,
    /// The last phase seen of each city event (by its number).
    phases: BTreeMap<u32, Phase>,
    /// What there is to tell (taken by `main` for the chat).
    pub words: Vec<Word>,
    /// A plinth whose plate shows wherever the hero stands (screenshots:
    /// `HW_PLINTH` with `HW_TROPHIES`).
    pub demo_plate: Option<usize>,
    /// The plinth the hero stands in front of.
    reading: Option<usize>,
}

/// The room's lamps, in the base's own frame: on by day too (under that
/// roof it is dim at noon), four round the stem so it shades none of the
/// plinths.
pub fn room_lamps() -> Vec<Lamp> {
    (0..4)
        .map(|k| {
            let a = std::f32::consts::FRAC_PI_2 * k as f32;
            Lamp::point(
                (3.5 * a.sin(), 2.55, 3.5 * a.cos()),
                rgb(255, 238, 208),
                7.0,
                8.5,
            )
        })
        .collect()
}

impl BaseView {
    /// A town to play in: where its base stands (if it has one).
    pub fn set_town(&mut self, world: &mut World, town: &TownWorld) {
        self.clear(world);
        self.phases.clear();
        self.site = town
            .landmarks
            .iter()
            .find(|l| l.kind == LandmarkKind::HeroBase)
            .and_then(|l| {
                let yaw = l.dir.x.atan2(l.dir.y).to_degrees() as f32;
                Some((l.clone(), herobase::base(l)?, yaw))
            });
    }

    /// Another hero is played: their shelf.
    pub fn load(&mut self, shelf: Shelf) {
        self.shelf = shelf;
        self.words.clear();
        self.loads += 1;
    }

    /// Where the base's doorway is, for the map and the debug menu.
    pub fn door(&self) -> Option<Vec3> {
        self.site.as_ref().map(|s| s.1.door.as_vec3())
    }

    fn won(&mut self, trophy: Trophy, new: bool) {
        let Some(w) = self.shelf.get(trophy) else {
            return;
        };
        let title = trophy.title(&w.whose);
        let text = if new {
            format!("{title} stands in your base.")
        } else if Tier::of(w.count) > Tier::of(w.count - 1) && !trophy.personal() {
            format!("{title} in your base stands on {} now.", w.tier().name())
        } else {
            return;
        };
        self.words.push(Word { trophy, new, text });
    }

    /// A deed the paper prints: is it worth a trophy?
    pub fn note(&mut self, deed: &Deed) {
        if let Some((t, new)) = self.shelf.note(deed) {
            self.won(t, new);
        }
    }

    /// News from the server: a city event that ends won before our eyes
    /// is worth its trophy (one that was already won when we joined is
    /// not ours).
    pub fn hear(&mut self, m: &ToClient) {
        let ToClient::CityEvent {
            id, kind, phase, ..
        } = m
        else {
            return;
        };
        let (Some(kind), Some(phase)) = (EventKind::from_code(*kind), Phase::from_code(*phase))
        else {
            return;
        };
        let before = self.phases.insert(*id, phase);
        if phase == Phase::Won && matches!(before, Some(Phase::Alarm | Phase::Underway)) {
            let (t, new) = self.shelf.event_won(kind);
            self.won(t, new);
        }
        if phase == Phase::Over {
            self.phases.remove(id);
        }
    }

    /// Every frame: the trophies and the light while the camera (at `eye`)
    /// is near the base, and the plinth our hero (at `hero`) stands in
    /// front of.
    pub fn update(&mut self, world: &mut World, eye: Vec3, hero: Option<Vec3>) -> EngineResult<()> {
        self.reading = self.demo_plate;
        let Some((l, base, yaw)) = self.site.clone() else {
            return Ok(());
        };
        let middle = base.middle.as_vec3();
        if eye.distance(middle) > SHOW {
            self.clear(world);
            return Ok(());
        }
        if self.lamps.is_empty() {
            for mut lamp in room_lamps() {
                let p = lamp.position;
                let q = l.to_plan(DVec2::new(p.x as f64, p.z as f64));
                lamp.position = Vec3::new(q.x as f32, l.base as f32 + p.y, q.y as f32);
                self.lamps.push(world.add_lamp(lamp)?);
            }
        }
        // What should stand there, what does, what is missing.
        let want: BTreeMap<usize, (Tier, String)> = self
            .shelf
            .won()
            .iter()
            .map(|w| (w.trophy.slot(), (w.tier(), w.whose.clone())))
            .collect();
        let stale: Vec<usize> = self
            .drawn
            .iter()
            .filter(|(k, (_, shows))| want.get(k) != Some(shows))
            .map(|(k, _)| *k)
            .collect();
        for k in stale {
            if let Some((e, _)) = self.drawn.remove(&k) {
                world.despawn(e);
            }
        }
        if let Some((job, loads)) = &self.making {
            if let Some(done) = job.poll() {
                let loads = *loads;
                self.making = None;
                for (k, shows, mesh) in done.map_err(EngineError::InvalidValue)? {
                    // Made for another hero, or won again meanwhile: not this one.
                    if loads != self.loads
                        || want.get(&k) != Some(&shows)
                        || self.drawn.contains_key(&k)
                    {
                        continue;
                    }
                    let (at, turn) = basemesh::trophy_place(k);
                    let p = l.to_plan(DVec2::new(at.x, at.z));
                    let place = Place::new(p.x as f32, (l.base + at.y) as f32, p.y as f32)
                        .with_yaw_deg(yaw + turn as f32);
                    let e = world.place_prepared(mesh, place)?;
                    self.drawn.insert(k, (e, shows));
                }
            }
        }
        if self.making.is_none() {
            let missing: Vec<(usize, (Tier, String))> = want
                .iter()
                .filter(|(k, _)| !self.drawn.contains_key(k))
                .map(|(k, shows)| (*k, shows.clone()))
                .collect();
            if !missing.is_empty() {
                let job = Job::start("hw-trophies", move || {
                    missing
                        .into_iter()
                        .filter_map(|(k, shows)| {
                            let mesh = basemesh::trophy(Trophy::from_slot(k)?, shows.0, 24);
                            Some((k, shows, mesh.prepare()))
                        })
                        .collect()
                })?;
                self.making = Some((job, self.loads));
            }
        }
        // The plinth our hero stands in front of, inside the room.
        if let Some(hero) = hero.filter(|h| herobase::inside(&l, h.as_dvec3())) {
            let flat = DVec2::new(hero.x as f64, hero.z as f64);
            self.reading = base
                .slots
                .iter()
                .enumerate()
                .map(|(k, s)| (DVec2::new(s.x, s.z).distance(flat), k))
                .filter(|(d, _)| *d < READ)
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .map(|(_, k)| k);
        }
        Ok(())
    }

    /// The plate of the plinth our hero stands in front of: what stands
    /// there and why, or what the empty bell is waiting for.
    pub fn plate(&self) -> Option<(String, String, Option<Tier>)> {
        let t = Trophy::from_slot(self.reading?)?;
        Some(match self.shelf.get(t) {
            Some(w) => (t.title(&w.whose), t.story(w.count), Some(w.tier())),
            None => ("An empty bell".to_string(), t.hint().to_string(), None),
        })
    }

    /// The plate on screen (bottom middle, over the tray).
    pub fn hud(&self, ctx: &egui::Context) {
        let Some((title, story, tier)) = self.plate() else {
            return;
        };
        egui::Area::new(egui::Id::new("base-plate"))
            // Words only: the pointer over it must not take the keys.
            .interactable(false)
            .anchor(egui::Align2::CENTER_BOTTOM, egui::vec2(0.0, -210.0))
            .show(ctx, |ui| {
                crate::googie::plate(ui, false, |ui| {
                    ui.set_max_width(560.0);
                    let colour = match tier {
                        Some(Tier::Gold) => crate::uikit::GOLD,
                        Some(Tier::Silver) => egui::Color32::from_rgb(226, 232, 240),
                        Some(Tier::Bronze) => egui::Color32::from_rgb(226, 150, 90),
                        None => crate::uikit::DIM,
                    };
                    ui.label(
                        egui::RichText::new(title)
                            .color(colour)
                            .font(crate::uikit::ui_font(ui.ctx(), 19.0)),
                    );
                    ui.label(
                        egui::RichText::new(story)
                            .color(crate::uikit::CREAM)
                            .size(15.0),
                    );
                    if let Some(t) = tier {
                        let next = match t {
                            Tier::Bronze => format!("Silver at {}.", Tier::SILVER),
                            Tier::Silver => format!("Gold at {}.", Tier::GOLD),
                            Tier::Gold => String::new(),
                        };
                        let personal = self
                            .reading
                            .and_then(Trophy::from_slot)
                            .is_some_and(Trophy::personal);
                        if !next.is_empty() && !personal {
                            ui.label(
                                egui::RichText::new(format!("On {}. {next}", t.name()))
                                    .color(crate::uikit::DIM)
                                    .size(13.0),
                            );
                        }
                    }
                });
            });
    }

    /// Takes the trophies and the light out of the world (the shelf stays).
    pub fn clear(&mut self, world: &mut World) {
        for (_, (e, _)) in std::mem::take(&mut self.drawn) {
            world.despawn(e);
        }
        for id in self.lamps.drain(..) {
            world.remove_lamp(id);
        }
        self.making = None;
        self.reading = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::headlines::Grudge;

    fn event(id: u32, kind: EventKind, phase: Phase) -> ToClient {
        ToClient::CityEvent {
            id,
            kind: kind.code(),
            at: [0.0; 3],
            yaw: 0,
            phase: phase.code(),
            since: 0,
            sites: 2,
            won: 1,
            lost: 0,
            level: 3,
            craft: Vec::new(),
        }
    }

    #[test]
    fn an_event_won_before_our_eyes_is_a_trophy_once() {
        let mut v = BaseView::default();
        // Already won when we joined: somebody else's.
        v.hear(&event(1, EventKind::Invasion, Phase::Won));
        assert!(v.shelf.is_empty());
        v.hear(&event(2, EventKind::March, Phase::Alarm));
        v.hear(&event(2, EventKind::March, Phase::Underway));
        assert!(v.shelf.is_empty());
        v.hear(&event(2, EventKind::March, Phase::Won));
        v.hear(&event(2, EventKind::March, Phase::Won));
        v.hear(&event(2, EventKind::March, Phase::Over));
        assert_eq!(v.shelf.get(Trophy::ColossusEye).map(|w| w.count), Some(1));
        // Lost: nothing.
        v.hear(&event(3, EventKind::Breach, Phase::Underway));
        v.hear(&event(3, EventKind::Breach, Phase::Lost));
        assert!(v.shelf.get(Trophy::DrillBit).is_none());
        assert_eq!(v.words.len(), 1);
        assert!(v.words[0].new && v.words[0].text.contains("colossus"));
    }

    #[test]
    fn the_player_hears_of_new_trophies_and_new_collars_only() {
        let mut v = BaseView::default();
        let gang = hw_sim::missions::GANGS[1].name.to_string();
        for _ in 0..Tier::SILVER {
            v.note(&Deed::Case(gang.clone()));
        }
        v.note(&Deed::StreetCrime);
        let texts: Vec<&str> = v.words.iter().map(|w| w.text.as_str()).collect();
        assert_eq!(texts.len(), 2, "{texts:?}");
        assert!(texts[0].contains("stands in your base"));
        assert!(texts[1].contains("silver"));
        v.words.clear();
        v.note(&Deed::Nemesis(Grudge::Caught, "Vex".into()));
        assert!(v.words[0].text.starts_with("Vex's pirate radio"));
        // Another hero: their own shelf, nothing left to tell.
        v.load(Shelf::default());
        assert!(v.shelf.is_empty() && v.words.is_empty());
    }

    #[test]
    fn the_plate_names_what_stands_there_or_what_is_missing() {
        let mut v = BaseView::default();
        assert!(v.plate().is_none());
        v.reading = Some(Trophy::Saucer.slot());
        let (title, hint, tier) = v.plate().expect("a plate");
        assert_eq!((title.as_str(), tier), ("An empty bell", None));
        assert!(hint.contains("mothership"));
        v.shelf.event_won(EventKind::Invasion);
        let (title, _, tier) = v.plate().expect("a plate");
        assert!(title.contains("mothership"));
        assert_eq!(tier, Some(Tier::Bronze));
    }

    #[test]
    fn the_room_is_lit_from_inside_it() {
        for lamp in room_lamps() {
            let p = lamp.position;
            let r = (p.x * p.x + p.z * p.z).sqrt() as f64;
            assert!(r > herobase::STEM_R + 1.0 && r < herobase::ROOM_R - 1.0);
            assert!((p.y as f64) < herobase::roof_under(r) - 0.3);
        }
    }
}
