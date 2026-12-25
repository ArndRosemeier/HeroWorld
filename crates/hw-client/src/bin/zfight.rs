//! Finds z-fighting in a generated city: faces that lie in the same plane,
//! face the same way and overlap, so they flicker.
//!
//! cargo run -p hw-client --bin zfight -- [seed] [--cut LEVEL] [--far] [--all] [--svg FILE] [--radius M]
//! cargo run -p hw-client --bin zfight -- [seed] --town PEOPLE   (a town's streets and junctions)
//! cargo run -p hw-client --bin zfight -- [seed] --town PEOPLE --at X,Z   (only the square round a spot)
//!
//! Prints the worst spots (where, which colours, which meshes) and exits
//! with 1 if any differently coloured faces fight. Buildings are drawn in
//! near detail unless `--far`. `--all` also lists
//! doubled faces of one colour (wasted, but invisible). `--svg` draws the
//! spots on a map of the city.

use hw_client::buildingmesh::Detail;
use hw_client::zfight::{self, hex, Clash};
use hw_core::Seed;
use hw_sim::GeneratedCity;
use std::fmt::Write as _;

fn main() {
    let mut seed = 1u64;
    let mut cut = None;
    let mut all = false;
    let mut svg = None;
    let mut detail = Detail::Near;
    let mut params = hw_gen::city::CityParams::default();
    let mut town = None;
    let mut at = None;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--cut" => cut = args.next().and_then(|s| s.parse().ok()),
            "--all" => all = true,
            "--svg" => svg = args.next(),
            "--far" => detail = Detail::Far,
            "--at" => {
                let v = args.next().expect("--at X,Z");
                let (x, z) = v.split_once(',').expect("--at X,Z");
                at = Some(glam::DVec2::new(
                    x.parse().expect("--at X,Z"),
                    z.parse().expect("--at X,Z"),
                ));
            }
            "--town" => town = args.next().and_then(|s| s.parse::<f64>().ok()),
            "--radius" => {
                let r = args
                    .next()
                    .and_then(|s| s.parse().ok())
                    .expect("--radius metres");
                params = hw_gen::city::CityParams::with_radius(r);
            }
            s => seed = s.parse().unwrap_or_else(|_| panic!("not a seed: {s}")),
        }
    }
    if let Some(people) = town {
        let t = hw_sim::GeneratedTown::generate(Seed(seed), people);
        let report = match at {
            Some(p) => zfight::town_roads_at(&t.world, p),
            None => zfight::town_roads(&t.world),
        };
        println!(
            "seed {seed}, town of {people} people, streets: {}",
            report.summary(25)
        );
        if let Some(p) = at {
            faces_near(&t.world, p);
            bare_near(&t.world, p);
        }
        std::process::exit(i32::from(!report.is_clean()));
    }
    let city = GeneratedCity::generate_with(Seed(seed), &params);
    let report = zfight::city_report(&city, cut, detail);
    println!(
        "seed {seed}{}{}: {}",
        cut.map(|l| format!(", cut at floor {l}"))
            .unwrap_or_default(),
        if detail == Detail::Far {
            ", far detail"
        } else {
            ""
        },
        report.summary(25)
    );
    if all {
        let doubled: Vec<Clash> = report.doubled().copied().collect();
        let spots = engine::zfight::spots(&doubled, 10.0);
        println!("\nDoubled (same look, {} spots, worst first):", spots.len());
        for c in spots.iter().take(25) {
            println!(
                "  {:>8.2} m²  at ({:.1}, {:.2}, {:.1})  {}  [{} / {}]",
                c.area,
                c.at.x,
                c.at.y,
                c.at.z,
                hex(c.colors[0]),
                report.source_name(c.sources[0]),
                report.source_name(c.sources[1])
            );
        }
    }
    if let Some(path) = svg {
        std::fs::write(&path, map(&city, &report.spots(10.0))).expect("write svg");
        println!("\nmap: {path}");
    }
    if !report.is_clean() {
        std::process::exit(1);
    }
}

/// Prints every road face within 1.5 m of `at`: which mesh, its corners
/// and its colour, to see what lies on what at a spot.
fn faces_near(world: &hw_gen::urban::world::TownWorld, at: glam::DVec2) {
    let pad = glam::DVec2::splat(60.0);
    for r in world.roads_in(at - pad, at + pad) {
        let d = r
            .pts
            .windows(2)
            .map(|w| hw_gen::water::segment_distance(at, w[0], w[1]))
            .fold(f64::INFINITY, f64::min);
        if d < r.half + r.pavement + 3.0 {
            println!(
                "  road {}: {:?} {:?} half {:.2} pavement {:.2} layer {} main {} centre line {:.2} m away, ends {:.1} and {:.1} m away",
                r.id.0,
                r.class,
                r.style,
                r.half,
                r.pavement,
                r.layer(),
                r.main,
                d,
                r.pts[0].distance(at),
                r.pts[r.pts.len() - 1].distance(at)
            );
        }
    }
    for (name, mesh) in hw_client::townmesh::road_meshes(world, at - pad, at + pad) {
        let m = mesh.build();
        for ix in m.indices.as_chunks::<3>().0 {
            let p = ix.map(|i| m.positions[i as usize]);
            let mid = (p[0] + p[1] + p[2]) / 3.0;
            let lo = p[0].min(p[1]).min(p[2]);
            let hi = p[0].max(p[1]).max(p[2]);
            let (x, z) = (at.x as f32, at.y as f32);
            if x < lo.x - 0.2 || x > hi.x + 0.2 || z < lo.z - 0.2 || z > hi.z + 0.2 {
                continue;
            }
            let c = m.colors[ix[0] as usize];
            println!(
                "  {name}: mid ({:.2}, {:.3}, {:.2}) colour ({:.2} {:.2} {:.2}) {}",
                mid.x,
                mid.y,
                mid.z,
                c.x,
                c.y,
                c.z,
                p.map(|v| format!("({:.3},{:.3},{:.3})", v.x, v.y, v.z))
                    .join(" ")
            );
        }
    }
}

/// Counts the places on the roads within 60 m of `at` that no road face
/// covers (sampled every 0.2 m), and prints the first few: a hole in the
/// road shows the ground through it.
fn bare_near(world: &hw_gen::urban::world::TownWorld, at: glam::DVec2) {
    use glam::DVec2;
    use hw_gen::urban::surface::within_strip;
    const CELL: f64 = 2.0;
    let pad = DVec2::splat(60.0);
    let roads = world.roads_in(at - pad * 2.0, at + pad * 2.0);
    let mut grid: std::collections::HashMap<(i64, i64), Vec<[DVec2; 3]>> = Default::default();
    for (_, mesh) in hw_client::townmesh::road_meshes(world, at - pad * 2.0, at + pad * 2.0) {
        let m = mesh.build();
        for ix in m.indices.as_chunks::<3>().0 {
            let t = ix.map(|i| {
                let v = m.positions[i as usize];
                DVec2::new(v.x as f64, v.z as f64)
            });
            let (lo, hi) = (t[0].min(t[1]).min(t[2]), t[0].max(t[1]).max(t[2]));
            for x in (lo.x / CELL).floor() as i64..=(hi.x / CELL).floor() as i64 {
                for y in (lo.y / CELL).floor() as i64..=(hi.y / CELL).floor() as i64 {
                    grid.entry((x, y)).or_default().push(t);
                }
            }
        }
    }
    let covered = |p: DVec2| {
        let key = ((p.x / CELL).floor() as i64, (p.y / CELL).floor() as i64);
        grid.get(&key).is_some_and(|v| {
            v.iter().any(|t| {
                let s = [0, 1, 2].map(|i| (t[(i + 1) % 3] - t[i]).perp_dot(p - t[i]));
                s.iter().all(|d| *d >= -1e-3) || s.iter().all(|d| *d <= 1e-3)
            })
        })
    };
    let (mut on, mut bare) = (0usize, Vec::new());
    for i in -300..300 {
        for j in -300..300 {
            let p = at + DVec2::new(i as f64, j as f64) * 0.2;
            if !roads
                .iter()
                .any(|r| within_strip(r, p, r.half + r.pavement, 0.3))
            {
                continue;
            }
            on += 1;
            if !covered(p) {
                bare.push(p);
            }
        }
    }
    println!(
        "  {} of {on} places on roads within 60 m are not drawn on",
        bare.len()
    );
    for p in bare.iter().take(12) {
        println!("    bare at ({:.1}, {:.1})", p.x, p.y);
    }
}

/// The city's blocks in grey, spots in magenta sized by area.
fn map(city: &GeneratedCity, spots: &[Clash]) -> String {
    let r = city.plan.params.radius + 100.0;
    let mut s = String::new();
    let _ = write!(
        s,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="{} {} {} {}" width="1200" height="1200"><rect x="{}" y="{}" width="{}" height="{}" fill="#20242a"/>"##,
        -r,
        -r,
        2.0 * r,
        2.0 * r,
        -r,
        -r,
        2.0 * r,
        2.0 * r
    );
    for b in &city.plan.blocks {
        let pts: Vec<String> = b
            .poly
            .pts
            .iter()
            .map(|p| format!("{:.1},{:.1}", p.x, p.y))
            .collect();
        let _ = write!(
            s,
            r##"<polygon points="{}" fill="#3a4048"/>"##,
            pts.join(" ")
        );
    }
    for c in spots {
        let rad = 3.0 + c.area.sqrt() * 2.0;
        let _ = write!(
            s,
            r##"<circle cx="{:.1}" cy="{:.1}" r="{:.1}" fill="#ff00ff" fill-opacity="0.7"/>"##,
            c.at.x, c.at.z, rad
        );
    }
    s.push_str("</svg>");
    s
}
