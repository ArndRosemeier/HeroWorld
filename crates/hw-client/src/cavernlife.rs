//! Molehaven's living lights: glow-jellies drifting high under the great
//! hall's roof, each carrying its own soft lamp, and drifts of glow-worms
//! on the rock above them (Engine's living lights).
//!
//! Client-side ambience only: they drift up in the air over the roofs,
//! where nobody walks, so nothing here collides or matters to the server.
//! The shapes are made on a worker; Engine lets a swarm sleep (and puts its
//! lamps out) while the camera is far from it.

use engine::prelude::*;
use glam::{DVec2, DVec3};
use hw_gen::urban::molehaven::{molehaven_layout, MolehavenLayout, BORE_R, HALL_HEIGHT};
use hw_gen::urban::underground::Void;
use hw_gen::urban::world::TownWorld;
use std::sync::mpsc::{channel, Receiver};

/// How far above the hall's floor the jellies keep (over every roof), and
/// how far below its ceiling.
const LOW: f64 = 8.5;
const HIGH: f64 = 1.6;
/// Glow-worms for each square metre of roof inside a drift, and at most.
const WORMS_PER_M2: f64 = 1.6;
const WORMS_MOST: usize = 5000;

/// The great hall as the drifters know it: where there is open air.
struct Hall {
    void: Void,
    layout: MolehavenLayout,
}

impl Hall {
    /// Open air for a drifter: inside the hall, above the roofs, clear of
    /// the rock columns, the stalactites and the drill's bore.
    fn air(&self, p: Vec3) -> bool {
        let q = DVec2::new(p.x as f64, p.z as f64);
        let y = p.y as f64;
        let f = self.layout.floor;
        if !self.void.covers(q, -1.5) || y < f + LOW || y > f + HALL_HEIGHT - HIGH {
            return false;
        }
        if self
            .layout
            .pillars
            .iter()
            .any(|&(at, r)| at.distance(q) < r + 1.0)
        {
            return false;
        }
        if self
            .layout
            .stalactites
            .iter()
            .any(|s| s.at.distance(q) < s.r + 0.8 && y > s.tip - 0.8)
        {
            return false;
        }
        if self
            .layout
            .houses
            .iter()
            .any(|h| h.at.distance(q) < h.cap + 0.8 && y < f + h.height + 1.0)
        {
            return false;
        }
        // The drill's bore comes down through the roof over the well.
        self.layout.well.0.distance(q) > BORE_R + 1.5 || y < self.layout.bore - 2.0
    }

    /// The rock's underside over `q`: up from the hall's ceiling to where
    /// the carved rock begins (the roof is lumpy, see `undergroundview::carve`).
    fn roof(&self, q: DVec2) -> Option<f64> {
        let mut y = self.void.ceiling_at(q)? - 1.0;
        for _ in 0..80 {
            if crate::undergroundview::carve(&self.void, DVec3::new(q.x, y, q.y)) >= 0.0 {
                return Some(y);
            }
            y += 0.1;
        }
        None
    }
}

/// What the worker makes.
struct Prepared {
    swarms: Vec<PreparedSwarm>,
    ceiling: Option<PreparedCeiling>,
}

fn prepare(hall: &Hall) -> EngineResult<Prepared> {
    let v = &hall.void;
    let f = hall.layout.floor;
    let size = v.max - v.min;
    // Three shoals along the hall: cyan, amber-rose, cyan.
    let reach = Vec3::new(
        (size.x.max(size.y) / 5.0).clamp(4.0, 10.0) as f32,
        ((HALL_HEIGHT - HIGH - LOW) * 0.5) as f32,
        (size.x.max(size.y) / 5.0).clamp(4.0, 10.0) as f32,
    );
    let mut swarms = Vec::new();
    for (i, t) in [0.22, 0.5, 0.78].into_iter().enumerate() {
        let p = v.world(v.min + size * DVec2::new(t, if i == 1 { 0.62 } else { 0.4 }));
        let home = Vec3::new(
            p.x as f32,
            (f + (LOW + HALL_HEIGHT - HIGH) * 0.5) as f32,
            p.y as f32,
        );
        let mut s = Swarm::new(Drifter::Jelly, home)
            .reach(reach)
            .count(if i == 1 { 5 } else { 6 })
            .lamps(2)
            .seed(0x6a65_6c6c + i as u64);
        if i == 1 {
            s = s.look(LivingLook::jelly(rgb(255, 176, 96), rgb(255, 208, 160)));
        }
        swarms.push(s.prepare()?);
    }
    // Glow-worms on the roof, gathered in drifts (a slow wave thins them out).
    let mut rng = engine::rng::SplitMix64::new(0x676c_6f77);
    let want = ((size.x * size.y * WORMS_PER_M2 * 0.5) as usize).min(WORMS_MOST);
    let mut worms = Vec::with_capacity(want);
    for _ in 0..want * 3 {
        if worms.len() >= want {
            break;
        }
        let l = v.min + size * DVec2::new(rng.unit() as f64, rng.unit() as f64);
        if (l.x * 0.19).sin() * (l.y * 0.23).cos() + (l.x * 0.07 + l.y * 0.05).sin() * 0.5 < 0.05 {
            continue;
        }
        let q = v.world(l);
        if hall.layout.well.0.distance(q) < BORE_R + 1.0
            || hall
                .layout
                .stalactites
                .iter()
                .any(|s| s.at.distance(q) < s.r + 0.2)
            || hall
                .layout
                .pillars
                .iter()
                .any(|&(at, r)| at.distance(q) < r + 0.3)
        {
            continue;
        }
        if let Some(y) = hall.roof(q) {
            worms.push(Vec3::new(q.x as f32, y as f32 - 0.12, q.y as f32));
        }
    }
    let ceiling = if worms.is_empty() {
        None
    } else {
        let mut c = GlowCeiling::new(worms);
        // The jellies carry the light; the worms only shine.
        c.worms_per_lamp = 0;
        c.thread_m = 0.4;
        Some(c.prepare()?)
    };
    Ok(Prepared { swarms, ceiling })
}

pub struct CavernLife {
    hall: Option<Hall>,
    pending: Option<Receiver<(Hall, EngineResult<Prepared>)>>,
    lights: Option<LivingLights>,
    ids: Vec<LivingId>,
}

impl CavernLife {
    /// Starts the worker; the town's underground is planned by then or on it.
    pub fn new(town: &std::sync::Arc<TownWorld>) -> Self {
        let (tx, rx) = channel();
        let town = town.clone();
        std::thread::Builder::new()
            .name("cavern life".into())
            .spawn(move || {
                engine::parallel::background_thread();
                let u = town.underground();
                let hall = u.cavern.as_ref().and_then(|c| {
                    Some(Hall {
                        void: u.voids[*c.chambers.first()?].clone(),
                        layout: molehaven_layout(u)?,
                    })
                });
                // No Molehaven under this town: the channel just closes.
                if let Some(hall) = hall {
                    let made = prepare(&hall);
                    let _ = tx.send((hall, made));
                }
            })
            .expect("spawn the cavern life worker");
        Self {
            hall: None,
            pending: Some(rx),
            lights: None,
            ids: Vec::new(),
        }
    }

    /// Every frame: takes the worker's shapes when they are in, then lets
    /// the jellies drift. `eye` is the camera.
    pub fn update(&mut self, world: &mut World, eye: Vec3, dt: f32) -> EngineResult<()> {
        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Ok((hall, made)) => {
                    self.pending = None;
                    self.hall = Some(hall);
                    let made = made?;
                    let mut lights = LivingLights::new();
                    for s in made.swarms {
                        self.ids.push(lights.add(world, s)?);
                    }
                    if let Some(c) = made.ceiling {
                        self.ids.push(lights.add_ceiling(world, c)?);
                    }
                    self.lights = Some(lights);
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
                Err(std::sync::mpsc::TryRecvError::Disconnected) => self.pending = None,
            }
        }
        let (Some(lights), Some(hall)) = (self.lights.as_mut(), self.hall.as_ref()) else {
            return Ok(());
        };
        lights.update(world, &|p| hall.air(p), eye, &[eye], dt)
    }

    pub fn clear(&mut self, world: &mut World) {
        if let Some(mut lights) = self.lights.take() {
            for id in self.ids.drain(..) {
                lights.remove(world, id);
            }
        }
        self.pending = None;
    }
}
