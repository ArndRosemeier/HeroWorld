//! A fingerprint of what a seed generates, to prove that a change to the
//! generator (a speed-up, a clean-up) left the world as it was: run it
//! before and after and compare the lines. It also times each part.
//!
//! `cargo run --release -p hw-gen --example world_hash -- 20000 40000`
//!
//! Hashed per seed and size: every quarter round the start (streets,
//! buildings, props, quays), the shallow underground, every deep tile
//! there with its ways up and the holes in the street, and the landmarks
//! with their solid parts, and the highest thing under an airship's box
//! at some six hundred places.

use glam::DVec2;
use hw_core::Seed;
use hw_gen::urban::airspace::{highest_under, SkyBox};
use hw_gen::urban::{deep, world::TownWorld, TownParams};
use std::fmt::Write as _;
use std::time::Instant;

/// FNV-1a over the text.
fn hash(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

fn main() {
    let pops: Vec<f64> = std::env::args()
        .skip(1)
        .filter_map(|a| a.parse().ok())
        .collect();
    let reach = 1300.0;
    for pop in pops {
        for seed in [Seed(1), Seed(5)] {
            let t = Instant::now();
            let w = TownWorld::generate(seed, TownParams::sample(seed, pop));
            let plan = t.elapsed();
            let (start, _) = w.spawn_line();
            let (lo, hi) = (start - DVec2::splat(reach), start + DVec2::splat(reach));

            let t = Instant::now();
            let mut text = String::new();
            for u in w.units_in(lo, hi) {
                let q = w.quarter(u);
                let _ = write!(
                    text,
                    "{:?}{:?}{:?}{:?}{:?}{:?}",
                    q.roads(),
                    q.bridges(),
                    q.buildings,
                    q.props,
                    q.quays,
                    q.water_steps
                );
            }
            let (quarters, quarters_time) = (hash(&text), t.elapsed());

            let t = Instant::now();
            let under = hash(&format!("{:?}", w.underground()));
            let under_time = t.elapsed();

            let t = Instant::now();
            let mut text = String::new();
            let (a, b) = (deep::tile_of(lo), deep::tile_of(hi));
            for x in a.0..=b.0 {
                for y in a.1..=b.1 {
                    let _ = write!(text, "{:?}{:?}", w.deep_tile((x, y)), w.tube_exits((x, y)));
                }
            }
            let _ = write!(text, "{:?}", w.street_holes(lo, hi));
            let (deeps, deep_time) = (hash(&text), t.elapsed());

            let t = Instant::now();
            let mut text = String::new();
            for l in &w.landmarks {
                let _ = write!(text, "{l:?}{:?}", l.footprints());
            }
            let (marks, marks_time) = (hash(&text), t.elapsed());

            // The highest roof or landmark under an airship's box, on a
            // grid over the town and round every landmark.
            let t = Instant::now();
            let mut text = String::new();
            let mut spots: Vec<DVec2> = w.landmarks.iter().map(|l| l.pos).collect();
            for i in -6..=6 {
                for j in -6..=6 {
                    spots.push(start + DVec2::new(i as f64, j as f64) * 200.0);
                }
            }
            for (n, c) in spots.iter().enumerate() {
                for d in [DVec2::ZERO, DVec2::new(35.0, 0.0), DVec2::new(0.0, -70.0)] {
                    let along = hw_core::det::dir2(n as f64 * 0.7);
                    let sky = SkyBox::new(*c + d, along, 30.0, 8.0);
                    let _ = write!(text, "{:?}", highest_under(&w, &sky, &[]));
                }
            }
            let (roofs, roofs_time) = (hash(&text), t.elapsed());

            println!(
                "{pop} people, seed {}: quarters {quarters:016x} underground {under:016x} deep {deeps:016x} landmarks {marks:016x} roofs {roofs:016x}",
                seed.0
            );
            eprintln!(
                "  times: town {:.2} s, quarters {:.2} s, underground {:.2} s, deep {:.2} s, landmarks {:.3} s, roofs {:.2} s",
                plan.as_secs_f64(),
                quarters_time.as_secs_f64(),
                under_time.as_secs_f64(),
                deep_time.as_secs_f64(),
                marks_time.as_secs_f64(),
                roofs_time.as_secs_f64()
            );
        }
    }
}
