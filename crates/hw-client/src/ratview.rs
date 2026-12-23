//! Rats in the utility tunnels: they scurry along the walls in short runs,
//! pause, sniff and turn back. Where each one is at any moment is a pure
//! function of the tunnel, the slot and the game time. They are drawn as two
//! Engine crowds, one per coat, of AssetGenerator's rat
//! (`assets/creatures/rat_*.glb`, see `tools/creatures`), loaded on a worker
//! the first time the camera goes below ground.

use engine::parallel::Job;
use engine::prelude::*;
use glam::DVec2;
use hw_gen::urban::underground::{VoidKind, TUNNEL_HALF};
use hw_gen::urban::world::TownWorld;
use std::collections::BTreeMap;
use std::sync::Arc;

/// Rats are drawn within this of the camera (m), at most [`MAX`].
const SHOWN_M: f64 = 40.0;
const MAX: usize = 40;
/// One slot of rat territory every so many metres of tunnel.
const SLOT: f64 = 16.0;
const SPEED: f64 = 1.9;
/// The coats: `assets/creatures/rat_<coat>.glb`.
const COATS: [&str; 2] = ["brown", "dark"];
/// The ground speed of the model's running clip (m/s).
const CLIP_MPS: f32 = 1.13;

fn hash(a: u32, b: u32) -> u32 {
    let mut h = a.wrapping_mul(0x9e37_79b1) ^ b.wrapping_mul(0x85eb_ca6b);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^ (h >> 12)
}

/// Where along `a..b` (`length` m) a rat is at `t`, which way it faces and
/// whether it is running: out, a pause, back, a pause.
fn run(length: f64, pause: f64, t: f64) -> (f64, f64, bool) {
    let walk = length / SPEED;
    let period = 2.0 * (walk + pause);
    let t = t.rem_euclid(period);
    if t < walk {
        (t * SPEED, 1.0, true)
    } else if t < walk + pause {
        (length, 1.0, false)
    } else if t < 2.0 * walk + pause {
        (length - (t - walk - pause) * SPEED, -1.0, true)
    } else {
        (0.0, -1.0, false)
    }
}

/// A rat's model and its light one for the crowd.
type Rat = (Arc<AnimatedModel>, FarModel);

fn load_rats() -> EngineResult<Vec<Rat>> {
    let dir = crate::critterview::creatures_dir()
        .ok_or_else(|| EngineError::InvalidValue("assets/creatures not found".into()))?
        .canonicalize()?;
    COATS
        .iter()
        .map(|coat| {
            let file = dir.join(format!("rat_{coat}.glb"));
            let model = AnimatedModel::load_with(file, &dir, &EngineLimits::default())?;
            let far = FarModel::simplify(&model, 0.12);
            Ok((Arc::new(model), far))
        })
        .collect()
}

/// One rat that is about: which it is, how far off, where, how fast.
struct Seen {
    id: (usize, u32),
    dist: f64,
    place: Place,
    mps: f32,
    coat: usize,
}

/// The rats of the tunnels, drawn near the camera while it is below ground.
#[derive(Default)]
pub struct RatView {
    loading: Option<Job<EngineResult<Vec<Rat>>>>,
    failed: bool,
    crowds: Vec<CrowdId>,
    /// The rats in the crowds, by tunnel and slot.
    shown: BTreeMap<(usize, u32), (CrowdId, CrowdAgentId)>,
    nearest: Option<(Vec3, f32)>,
}

impl RatView {
    /// Are the crowds there? Starts loading them the first time.
    fn ready(&mut self, world: &mut World) -> EngineResult<bool> {
        if !self.crowds.is_empty() {
            return Ok(true);
        }
        if self.failed {
            return Ok(false);
        }
        if self.loading.is_none() {
            self.loading = Some(Job::start("hw-rats", load_rats)?);
        }
        let Some(done) = self.loading.as_ref().and_then(Job::poll) else {
            return Ok(false);
        };
        self.loading = None;
        match done.map_err(EngineError::InvalidValue).and_then(|r| r) {
            Ok(rats) => {
                for (model, far) in rats {
                    let profile = CrowdProfile::new("Idle", "Run")
                        .walk_speed(CLIP_MPS)
                        .near(9.0, 5)
                        .far(SHOWN_M as f32 + 5.0)
                        .shadows_within(12.0)
                        .far_simplified(far);
                    self.crowds.push(world.add_crowd(model, profile)?);
                }
                Ok(true)
            }
            Err(e) => {
                self.failed = true;
                eprintln!("no rats: {e}");
                Ok(false)
            }
        }
    }

    pub fn update(
        &mut self,
        world: &mut World,
        eye: Vec3,
        game_s: f64,
        town: &TownWorld,
    ) -> EngineResult<()> {
        let eye2 = DVec2::new(eye.x as f64, eye.z as f64);
        let below = (eye.y as f64) < town.ground(eye2) - 3.0;
        if !below && self.shown.is_empty() || !self.ready(world)? {
            return Ok(());
        }
        let mut found = if below {
            rats_near(town, eye2, game_s)
        } else {
            Vec::new()
        };
        found.sort_by(|a, b| a.dist.total_cmp(&b.dist));
        found.truncate(MAX);
        self.nearest = (found.first()).map(|r| (r.place.position, r.place.yaw_degrees));
        let seen: std::collections::BTreeSet<_> = found.iter().map(|r| r.id).collect();
        self.shown.retain(|id, (crowd, agent)| {
            seen.contains(id) || {
                world.remove_crowd_agent(*crowd, *agent);
                false
            }
        });
        for r in found {
            let (crowd, agent) = match self.shown.get(&r.id) {
                Some(&s) => s,
                None => {
                    let crowd = self.crowds[r.coat];
                    let s = (crowd, world.add_crowd_agent(crowd, r.place)?);
                    self.shown.insert(r.id, s);
                    s
                }
            };
            world.set_crowd_agent(crowd, agent, r.place, r.mps)?;
        }
        Ok(())
    }

    /// The rat nearest the camera at the last update: where, which way it
    /// faces (degrees).
    pub fn nearest(&self) -> Option<(Vec3, f32)> {
        self.nearest
    }

    /// Takes the rats out of the world.
    pub fn clear(&mut self, world: &mut World) {
        for crowd in self.crowds.drain(..) {
            world.remove_crowd(crowd);
        }
        self.shown.clear();
    }
}

/// The rats about in the tunnels round `eye` at `game_s`.
fn rats_near(town: &TownWorld, eye: DVec2, game_s: f64) -> Vec<Seen> {
    let mut found = Vec::new();
    let u = town.underground();
    for i in u.near(eye, SHOWN_M) {
        let v = &u.voids[i];
        if v.kind != VoidKind::Tunnel {
            continue;
        }
        let len = v.max.x - v.max.y;
        let seed = hash(
            v.origin.x.round() as i32 as u32,
            v.origin.y.round() as i32 as u32,
        );
        let slots = (len / SLOT).floor() as u32;
        for k in 0..slots {
            let h = hash(seed, k);
            if h % 100 >= 55 {
                continue;
            }
            let length = 4.0 + (h >> 8) as f64 % 9.0;
            let x0 = k as f64 * SLOT + (h >> 12) as f64 % 3.0;
            if x0 + length > len {
                continue;
            }
            let side = if (h >> 3) & 1 == 0 { 1.0 } else { -1.0 };
            let off = side * (0.9 + ((h >> 16) % 8) as f64 * 0.15).min(TUNNEL_HALF - 0.35);
            let pause = 1.5 + ((h >> 20) % 50) as f64 / 10.0;
            let t = game_s + (h % 997) as f64;
            let (d, dir, running) = run(length, pause, t);
            let p = v.world(DVec2::new(x0 + d, 0.0)) + v.inward() * off;
            let dist = p.distance(eye);
            if dist > SHOWN_M {
                continue;
            }
            let heading = v.along * dir;
            // A sniffing turn of the head and shoulders when still.
            let sway = if running {
                0.0
            } else {
                (t * 1.3 + k as f64).sin() * 14.0
            };
            let yaw = heading.x.atan2(heading.y).to_degrees() + sway;
            // Some are bigger than others.
            let size = 0.8 + ((h >> 24) % 8) as f32 * 0.05;
            found.push(Seen {
                id: (i, k),
                dist,
                place: Place::new(p.x as f32, v.floor_at(p) as f32 + 0.04, p.y as f32)
                    .with_yaw_deg(yaw as f32)
                    .with_scale(size),
                mps: if running { SPEED as f32 } else { 0.0 },
                coat: ((h >> 5) % COATS.len() as u32) as usize,
            });
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rat_stays_on_its_run_and_turns_back() {
        let mut moved = 0;
        for k in 0..2000 {
            let t = k as f64 * 0.05;
            let (d, dir, running) = run(9.0, 2.0, t);
            assert!((0.0..=9.0 + 1e-9).contains(&d), "off its run at {d}");
            assert!(dir == 1.0 || dir == -1.0);
            moved += running as usize;
        }
        assert!(moved > 500, "it runs for a good part of the time");
    }
}
