//! A fingerprint of what a seed generates, section by section: run it before
//! and after a change that must not alter the world, and compare the lines.
//!
//! ```
//! cargo run --release -p hw-gen --example world_print -- [seeds, default 1,2,3] [people, default 40000]
//! ```
//!
//! Every section is the `Debug` text of the plans, hashed: floats print
//! exactly, so a change in the last bit shows. "motion" is not the generated
//! world but where the ships and the airship are at fixed times.

use glam::DVec2;
use hw_core::Seed;
use hw_gen::layout::office;
use hw_gen::planet::{choose_home, PlanetMap, PlanetPatch};
use hw_gen::urban::deep::tile_of;
use hw_gen::urban::mast::MastRoute;
use hw_gen::urban::{params::TownParams, world::TownWorld};
use std::collections::hash_map::DefaultHasher;
use std::fmt::{Debug, Write};
use std::hash::Hasher;

/// Hashes `Debug` text as it is written, without keeping it.
struct Print(DefaultHasher);

impl Write for Print {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        self.0.write(s.as_bytes());
        Ok(())
    }
}

impl Print {
    fn new() -> Self {
        Self(DefaultHasher::new())
    }
    fn add(&mut self, what: &impl Debug) {
        let _ = write!(self, "{what:?}");
    }
    fn done(self, seed: u64, section: &str) {
        println!("seed {seed} {section:<12} {:016x}", self.0.finish());
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let seeds: Vec<u64> = args
        .next()
        .unwrap_or_else(|| "1,2,3".into())
        .split(',')
        .filter_map(|s| s.parse().ok())
        .collect();
    let people: f64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(40_000.0);
    for n in seeds {
        let seed = Seed(n);
        let map = PlanetMap::build(seed, 192);
        let home = choose_home(&map);
        let patch = std::sync::Arc::new(PlanetPatch::new(&map, home));
        let mut p = Print::new();
        p.add(&home);
        for j in -20..=20 {
            for i in -20..=20 {
                let at = DVec2::new(i as f64, j as f64) * 400.0;
                p.add(&patch.ground_parts(at));
                p.add(&patch.climate(at));
                p.add(&patch.cover(at, patch.ground(at)));
            }
        }
        p.done(n, "planet");

        let params = TownParams::on_planet(seed, people, &patch);
        let w = TownWorld::generate_on_or_stop(seed, params, Some(patch), &hw_core::Cancel::new())
            .expect("not cancelled");
        let mut p = Print::new();
        p.add(&w.town.network.roads);
        p.add(&w.main_roads);
        p.add(&w.main_bridges);
        p.add(&w.landmarks);
        p.add(&w.harbour);
        p.done(n, "town");

        let half = w.half();
        let mut p = Print::new();
        let steps = 120;
        for j in 0..=steps {
            for i in 0..=steps {
                let at = DVec2::new(i as f64, j as f64) * (2.0 * half / steps as f64)
                    - DVec2::splat(half);
                p.add(&(w.ground(at), w.water_at(at), w.road_height(at)));
            }
        }
        p.done(n, "ground");

        let mut p = Print::new();
        for u in w.all_units() {
            p.add(&*w.quarter(u));
        }
        p.done(n, "quarters");

        let mut p = Print::new();
        p.add(w.underground());
        let core = w.core();
        for j in -2..=2 {
            for i in -2..=2 {
                let k = tile_of(core + DVec2::new(i as f64, j as f64) * 300.0);
                p.add(&*w.deep_tile(k));
            }
        }
        p.done(n, "underground");

        let mut p = Print::new();
        for k in 0..12u64 {
            let size = DVec2::new(40.0 + 3.0 * k as f64, 38.0 + 2.0 * k as f64);
            let s = Seed(n * 100 + k);
            p.add(&office::plan(s, size, 3 + (k % 4) as u32));
            p.add(&office::plan_town(s, size, 3));
            p.add(&office::plan_flats(s, size, 4));
            p.add(&office::plan_villa(s, size));
            p.add(&office::plan_loft(s, size));
            p.add(&hw_gen::layout::den::plan(s, size, 3));
        }
        p.done(n, "interiors");

        let mut p = Print::new();
        for t in 0..400 {
            let t = t as f64 * 7.3;
            if let Some(h) = &w.harbour {
                p.add(&h.ships_at(t));
            }
            for mast in w.landmarks.iter() {
                if matches!(
                    mast.kind,
                    hw_gen::urban::landmarks::LandmarkKind::MooringMast
                ) {
                    p.add(&MastRoute::new(&w, mast).pose(t));
                }
            }
        }
        p.done(n, "motion");
    }
}
