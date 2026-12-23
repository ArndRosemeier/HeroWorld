//! House cats: they sit on benches, groom, nap in the sun, hunt at dusk, come
//! over to a hero who stands about and dart off when someone rushes them.
//!
//! What a cat does is Engine's [`Cats`]; the models are AssetGenerator's house
//! cat in four coats (`assets/creatures/cat_*.glb`, see `tools/creatures`).
//! Every [`BLOCK`] of town may have a cat or two: a worker loads the models
//! and finds each block's cats, benches and open ground, and the blocks
//! round the hero get theirs, one block a frame. They are scenery each
//! player sees for themselves, like the butterflies.

use engine::parallel::Job;
use engine::prelude::*;
use glam::{DVec2, Vec2};
use hw_gen::urban::greenery::Greenery;
use hw_gen::urban::props::PropKind;
use hw_gen::urban::world::{TownWorld, WATER_LEVEL};
use std::collections::BTreeMap;
use std::sync::Arc;

/// The coats and how common each is: `assets/creatures/cat_<coat>.glb`.
const COATS: [(&str, f32); 4] = [
    ("tabby", 3.0),
    ("ginger", 2.0),
    ("black", 2.0),
    ("grey", 1.5),
];
/// A cat's home ground: one square of this side (m).
const BLOCK: f64 = 96.0;
/// Blocks whose middle is this near the hero have their cats...
const NEAR: f64 = 130.0;
/// ...until it is this far.
const FAR: f64 = 180.0;
/// The seat of a street bench (m).
const SEAT: f64 = 0.46;

type BlockKey = (i64, i64);

/// A block with cats: how many, and the benches they like.
struct Block {
    key: BlockKey,
    count: usize,
    spots: Vec<CatSpot>,
}

fn block_centre(k: BlockKey) -> DVec2 {
    DVec2::new(k.0 as f64 + 0.5, k.1 as f64 + 0.5) * BLOCK
}

fn load_models() -> EngineResult<Vec<Arc<AnimatedModel>>> {
    let dir = crate::critterview::creatures_dir()
        .ok_or_else(|| EngineError::InvalidValue("assets/creatures not found".into()))?
        .canonicalize()?;
    COATS
        .iter()
        .map(|(coat, _)| {
            let file = dir.join(format!("cat_{coat}.glb"));
            AnimatedModel::load_with(file, &dir, &EngineLimits::default()).map(Arc::new)
        })
        .collect()
}

/// May a cat walk here? Pavements, lawns and yards; not the carriageway,
/// houses, water or a steep bank.
fn free(town: &TownWorld, green: &Greenery, p: DVec2) -> bool {
    let (road, other) = green.clearances(town, p);
    // `road` counts from the pavement's outer edge: a cat keeps to the
    // pavement's house side.
    if road < -1.2 || other < 0.35 {
        return false;
    }
    let h = town.ground(p);
    let slope = (town.ground(p + DVec2::X) - h)
        .abs()
        .max((town.ground(p + DVec2::Y) - h).abs());
    h > WATER_LEVEL + 0.6 && slope < 0.5 && town.water_at(p).is_none()
}

/// The cats of a block: none in most, more where there are benches.
fn block(town: &TownWorld, green: &Greenery, key: BlockKey) -> Block {
    let c = block_centre(key);
    let half = DVec2::splat(BLOCK * 0.5);
    let (lo, hi) = (c - half, c + half);
    let inside = |p: DVec2| p.x >= lo.x && p.x < hi.x && p.y >= lo.y && p.y < hi.y;
    let mut spots = Vec::new();
    let mut houses = 0;
    for q in town.quarters_in(lo, hi) {
        houses += q.buildings.iter().filter(|b| inside(b.site.origin)).count();
        for p in q.props.iter().filter(|p| inside(p.pos)) {
            if p.kind == PropKind::Bench {
                let at = Vec3::new(p.pos.x as f32, (p.y + SEAT) as f32, p.pos.y as f32);
                let yaw = p.dir.x.atan2(p.dir.y).to_degrees() as f32;
                spots.push(CatSpot::new(at).facing(yaw));
            }
        }
    }
    let mut rng = town.seed.child("cats").cell(key.0, key.1).rng();
    // Looking at the ground here also has the town and its lawns worked out
    // on this thread, before the cats ask for them on the main one.
    let n = (BLOCK / 6.0) as i32 + 2;
    let open = (-1..n)
        .flat_map(|j| (-1..n).map(move |i| DVec2::new(i as f64, j as f64) * 6.0))
        .filter(|&d| free(town, green, lo + d))
        .count();
    let count = if houses < 2 || open < 25 {
        0
    } else {
        rng.weighted(&[0.45, 0.35, 0.2])
    };
    Block { key, count, spots }
}

/// The town's cats near the hero.
#[derive(Default)]
pub struct CatView {
    cats: Cats,
    kinds: Vec<(CatKind, f32)>,
    loading: Option<Job<EngineResult<Vec<Arc<AnimatedModel>>>>>,
    /// Models still to be made into kinds, one a frame.
    models: Vec<Arc<AnimatedModel>>,
    failed: bool,
    asking: Option<Job<Block>>,
    /// The blocks looked at round the hero, and the cats let loose there.
    blocks: BTreeMap<BlockKey, Option<CatTownId>>,
    /// The hero's place a frame ago, and how long they have stood about (s).
    hero: Option<(Vec3, f32)>,
}

impl CatView {
    pub fn new() -> Self {
        Self::default()
    }

    /// The cat nearest `eye`: where it is and which way it faces (degrees).
    pub fn nearest(&self, eye: Vec3) -> Option<(Vec3, f32)> {
        self.cats
            .cats()
            .min_by(|a, b| {
                a.at.distance_squared(eye)
                    .total_cmp(&b.at.distance_squared(eye))
            })
            .map(|c| (c.at, c.yaw))
    }

    /// Takes every cat out of the world (another town comes).
    pub fn clear(&mut self, world: &mut World) {
        for id in std::mem::take(&mut self.blocks).into_values().flatten() {
            self.cats.remove_town(world, id);
        }
        self.asking = None;
        self.hero = None;
    }

    /// Are all the coats there? Loads them, then makes one a frame.
    fn ready(&mut self, world: &mut World) -> EngineResult<bool> {
        if self.kinds.len() == COATS.len() {
            return Ok(true);
        }
        if self.failed {
            return Ok(false);
        }
        if let Some(model) = self.models.pop() {
            let (coat, share) = COATS[self.models.len()];
            let cat = Cat::new(coat, model)
                .speeds(0.354, 0.68, 2.0)
                .stalk_speed(0.1)
                .far(80.0);
            self.kinds.push((self.cats.add_kind(cat)?, share));
            self.cats.prepare(world)?;
            return Ok(false);
        }
        if self.loading.is_none() {
            self.loading = Some(Job::start("hw-cats", load_models)?);
        }
        if let Some(done) = self.loading.as_ref().and_then(Job::poll) {
            self.loading = None;
            match done.map_err(EngineError::InvalidValue).and_then(|r| r) {
                Ok(models) => self.models = models,
                Err(e) => {
                    self.failed = true;
                    eprintln!("no cats: {e}");
                }
            }
        }
        Ok(false)
    }

    /// Moves the cats on by `dt`. `focus` is the hero (or the camera without
    /// one), `people` whoever else is near enough to be watched.
    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &mut self,
        world: &mut World,
        town: &Arc<TownWorld>,
        green: &Arc<Greenery>,
        focus: Vec3,
        people: &[Vec3],
        daylight: f32,
        dt: f32,
    ) -> EngineResult<()> {
        if !self.ready(world)? {
            return Ok(());
        }
        let here = DVec2::new(focus.x as f64, focus.z as f64);
        let ground = |x: f32, z: f32| town.ground(DVec2::new(x as f64, z as f64)) as f32;
        let open = |x: f32, z: f32| free(town, green, DVec2::new(x as f64, z as f64));
        // Blocks left behind.
        let cats = &mut self.cats;
        self.blocks.retain(|k, id| {
            let keep = block_centre(*k).distance(here) < FAR;
            if let (false, Some(id)) = (keep, *id) {
                cats.remove_town(world, id);
            }
            keep
        });
        // A block the worker has looked at: its cats come.
        if let Some(done) = self.asking.as_ref().and_then(Job::poll) {
            self.asking = None;
            let b = done.map_err(EngineError::InvalidValue)?;
            let id = if b.count == 0 {
                None
            } else {
                let c = block_centre(b.key);
                let home = CatHome::new(Vec2::new(c.x as f32, c.y as f32), BLOCK as f32 * 0.5)
                    .spots(b.spots);
                let seed = (town.seed.child("cat").cell(b.key.0, b.key.1).0 >> 32) as u32;
                Some(self.cats.add_town_of(
                    world,
                    &self.kinds,
                    home,
                    b.count,
                    seed,
                    &ground,
                    &open,
                )?)
            };
            self.blocks.insert(b.key, id);
        }
        // The next one to look at: the nearest not looked at yet.
        if self.asking.is_none() {
            let r = (NEAR / BLOCK).ceil() as i64;
            let (i, j) = (
                (here.x / BLOCK).floor() as i64,
                (here.y / BLOCK).floor() as i64,
            );
            let next = (-r..=r)
                .flat_map(|a| (-r..=r).map(move |b| (i + a, j + b)))
                .filter(|k| !self.blocks.contains_key(k))
                .map(|k| (block_centre(k).distance(here), k))
                .filter(|(d, _)| *d < NEAR)
                .min_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((_, key)) = next {
                let (town, green) = (town.clone(), green.clone());
                self.asking = Some(Job::start("hw-cat-block", move || {
                    block(&town, &green, key)
                })?);
            }
        }
        // Whom they watch: the hero, who may be standing about, and the rest.
        let (was, still) = self.hero.unwrap_or((focus, 0.0));
        let velocity = if dt > 0.0 {
            (focus - was) / dt
        } else {
            Vec3::ZERO
        };
        let still_s = if velocity.length() < 0.3 {
            still + dt
        } else {
            0.0
        };
        self.hero = Some((focus, still_s));
        let watched: Vec<CatPerson> = std::iter::once(CatPerson {
            at: focus,
            velocity,
            still_s,
        })
        .chain(people.iter().map(|&at| CatPerson {
            at,
            velocity: Vec3::ZERO,
            still_s: 0.0,
        }))
        .collect();
        self.cats.tick(
            world,
            dt,
            &CatScene {
                ground: &ground,
                free: &open,
                people: &watched,
                daylight,
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "daily (gameplay): scripts/check.sh --daily, and CI's first run of the day"]
    fn cats_live_among_the_houses_and_keep_off_the_road() {
        let g = hw_sim::GeneratedTown::generate(hw_core::Seed(1), 20_000.0);
        let green = Arc::new(Greenery::new(&g.world));
        let mut world = World::new();
        let mut view = CatView::new();
        let focus = {
            let (p, _) = g.world.spawn_line();
            Vec3::new(p.x as f32, g.world.ground(p) as f32, p.y as f32)
        };
        let start = std::time::Instant::now();
        let mut slowest = 0.0f64;
        let mut ticks = 0;
        while ticks < 1500 {
            let t = std::time::Instant::now();
            view.update(&mut world, &g.world, &green, focus, &[], 1.0, 1.0 / 30.0)
                .expect("cats");
            assert!(!view.failed, "the cats' models load");
            // Every block round the hero looked at, then most of a minute.
            if view.asking.is_none() && !view.blocks.is_empty() {
                ticks += 1;
                slowest = slowest.max(t.elapsed().as_secs_f64() * 1e3);
            } else {
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
            assert!(start.elapsed().as_secs() < 90, "the cats come in time");
        }
        let cats: Vec<_> = view.cats.cats().collect();
        eprintln!(
            "{} cats, {} up on something, {} blocks, slowest frame {slowest:.2} ms",
            cats.len(),
            cats.iter().filter(|c| c.perched.is_some()).count(),
            view.blocks.len()
        );
        assert!(!cats.is_empty(), "no cats round the hero");
        for c in cats {
            let p = DVec2::new(c.at.x as f64, c.at.z as f64);
            assert!(
                c.perched.is_some()
                    || c.activity == CatActivity::Jumping
                    || free(&g.world, &green, p),
                "a cat at {p} walks where it should not"
            );
        }
    }
}
