//! The machines of the city events ([`hw_sim::events`]): the Zorrak
//! mothership that hangs over a neighbourhood, the Doctor's borer that
//! drills up through a street, and the star shells the Patrol fires over
//! the trouble.
//!
//! Built the way the saucers and cars are: lathed and lofted surfaces with
//! smooth normals, hard edges only where the real thing has them, three
//! levels each. Their shapes come from the same numbers the server makes
//! them solid by ([`hw_sim::roosts::SAUCER_UNDER`] times
//! [`hw_sim::events::MOTHERSHIP_SCALE`]; [`hw_sim::events::borer_r`]).
//!
//! Units are metres, +y up; each model says where its origin is.

use crate::carmesh::{lathe, surface, tube, Lod, Paint};
use crate::citymesh::{MeshBuilder, Surf};
use engine::prelude::*;
use glam::DVec3;
use hw_sim::events::{BORER_HULL, BORER_NOSE, BORER_R, MOTHERSHIP_SCALE};
use hw_sim::roosts::{SAUCER_TOP, SAUCER_UNDER};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

fn plain(c: Color) -> Paint {
    Some((Surf::Plain, c))
}

fn metal(c: Color) -> Paint {
    Some((Surf::Metal, c))
}

fn glow(c: Color) -> Paint {
    Some((Surf::Glow, c))
}

/// A ball of radius `r` round `at`, squashed to `flat` of its height along
/// `axis`.
fn ball(b: &mut MeshBuilder, at: DVec3, axis: DVec3, r: f64, flat: f64, seg: usize, paint: Paint) {
    let rows = (seg / 2).max(3);
    let profile: Vec<(f64, f64)> = (0..=rows)
        .map(|i| {
            let a = PI * i as f64 / rows as f64;
            let rad = if i == 0 || i == rows {
                0.0
            } else {
                r * a.sin()
            };
            (rad, -r * flat * a.cos())
        })
        .collect();
    lathe(b, at, axis, &profile, seg, move |_| paint);
}

/// A ring (a torus) of radius `big` round `axis` through `at`, its section
/// `small` thick.
fn ring(
    b: &mut MeshBuilder,
    at: DVec3,
    axis: DVec3,
    big: f64,
    small: f64,
    seg: usize,
    paint: Paint,
) {
    let n = 8;
    let profile: Vec<(f64, f64)> = (0..=n)
        .map(|i| {
            let a = TAU * i as f64 / n as f64;
            (big + small * a.cos(), small * a.sin())
        })
        .collect();
    lathe(b, at, axis, &profile, seg, move |_| paint);
}

/// Height of a `(radius, height)` profile at radius `r`.
fn profile_at(p: &[(f64, f64)], r: f64) -> f64 {
    for w in p.windows(2) {
        let (a, b) = (w[0], w[1]);
        let (lo, hi) = if a.0 <= b.0 { (a, b) } else { (b, a) };
        if r >= lo.0 && r <= hi.0 {
            let t = if hi.0 > lo.0 {
                (r - lo.0) / (hi.0 - lo.0)
            } else {
                0.0
            };
            return lo.1 + (hi.1 - lo.1) * t;
        }
    }
    p.last().map_or(0.0, |q| q.1)
}

// ------------------------------------------------------------ mothership

/// The mothership's lens (the great beam's) hangs this far under its
/// rim's plane (m).
pub const MOTHERSHIP_LENS: f64 = hw_sim::roosts::SAUCER_UNDER_DEPTH * MOTHERSHIP_SCALE;

/// The Zorrak mothership: a raiding saucer's shape four times the size,
/// and everything on it at its true size, so it reads as huge: a chrome
/// disc sixty metres across with a red rim, three rings of running lights,
/// a row of lit ports under the red band, a ring of gun blisters and ribs
/// over the top, a glass command dome with a glowing city of consoles
/// inside and a tall aerial; underneath a gunmetal belly with chrome
/// hoops, six engine bulbs in cups, a ring of lit hangar slots and the
/// great beam's lens in the middle. Origin at the middle of the rim's
/// plane (it is round: no front).
pub fn mothership(lod: Lod) -> Mesh {
    let s = MOTHERSHIP_SCALE;
    let mut b = MeshBuilder::new();
    let seg = lod.pick(144, 64, 28);
    let chrome = rgb(214, 218, 226);
    let dull = rgb(150, 156, 168);
    let gunmetal = rgb(66, 70, 80);
    let dark = rgb(44, 46, 54);
    let red = rgb(196, 30, 36);
    let lens = rgb(120, 255, 170);
    let glass = rgb(150, 220, 190);
    let under: Vec<(f64, f64)> = SAUCER_UNDER.iter().map(|p| (p.0 * s, p.1 * s)).collect();
    let top: Vec<(f64, f64)> = SAUCER_TOP.iter().map(|p| (p.0 * s, p.1 * s)).collect();
    let rim_r = under.last().map_or(0.0, |p| p.0);
    let foot = top[5];
    // The disc in one smooth lathe: lens, belly, rim, top, the dome's foot.
    let mut profile = under.clone();
    profile.extend(top[1..5].iter().copied());
    profile.push(foot);
    lathe(&mut b, DVec3::ZERO, DVec3::Y, &profile, seg, |k| match k {
        0 => glow(lens),
        1 => metal(chrome),
        2 | 4 => metal(gunmetal),
        3 => metal(dark),
        5 | 6 => metal(red),
        7 => metal(dull),
        8 => metal(chrome),
        9 => metal(red),
        _ => metal(chrome),
    });
    // The command dome, half an ellipse of tinted glass.
    let crown = top[8].1;
    let rows = lod.pick(18, 10, 5);
    let dome: Vec<(f64, f64)> = (0..=rows)
        .map(|i| {
            let t = FRAC_PI_2 * i as f64 / rows as f64;
            let r = if i == rows { 0.0 } else { foot.0 * t.cos() };
            (r, foot.1 + (crown - foot.1) * t.sin())
        })
        .collect();
    lathe(&mut b, DVec3::ZERO, DVec3::Y, &dome, seg, |_| {
        Some((Surf::Glass, glass))
    });
    // Under the glass: a stepped city of glowing consoles.
    let tiers: [(f64, f64, f64, Color); 3] = [
        (foot.0 * 0.82, 0.0, 1.6, rgb(70, 170, 130)),
        (foot.0 * 0.55, 1.6, 2.4, rgb(110, 230, 170)),
        (foot.0 * 0.26, 4.0, 3.2, rgb(200, 255, 220)),
    ];
    for (r, y0, h, c) in tiers {
        lathe(
            &mut b,
            DVec3::Y * (foot.1 - 0.6 + y0),
            DVec3::Y,
            &[(0.0, 0.0), (r, 0.0), (r * 0.9, h), (0.0, h)],
            lod.pick(48, 24, 10),
            move |k| if k == 1 { glow(c) } else { metal(chrome) },
        );
    }
    // The belly's height and the top's at a radius.
    let belly = |r: f64| profile_at(&under, r);
    let roof = |r: f64| profile_at(&top[..6], r);
    let round = |a: f64, r: f64, y: f64| DVec3::new(a.cos() * r, y, a.sin() * r);
    // Running lights: the rim's, amber and red by turns, and a second ring
    // of white ones high on the top.
    let n = lod.pick(96, 48, 24);
    for k in 0..n {
        let a = TAU * k as f64 / n as f64;
        let c = if k % 2 == 0 {
            rgb(255, 196, 70)
        } else {
            rgb(255, 70, 50)
        };
        let r = lod.pick(0.34, 0.42, 0.7);
        ball(
            &mut b,
            round(a, rim_r - 0.05, 0.0),
            DVec3::Y,
            r,
            1.0,
            lod.pick(10, 6, 4),
            glow(c),
        );
    }
    if lod != Lod::Far {
        let n = lod.pick(64, 32, 0);
        for k in 0..n {
            let a = TAU * (k as f64 + 0.5) / n as f64;
            let r = 3.7 * s;
            ball(
                &mut b,
                round(a, r, roof(r) + 0.05),
                DVec3::Y,
                0.26,
                0.6,
                lod.pick(8, 6, 4),
                glow(rgb(240, 250, 255)),
            );
        }
        // Lit ports in a row round the outer top, and their chrome sill.
        let ports = lod.pick(72, 36, 0);
        for k in 0..ports {
            let a = TAU * k as f64 / ports as f64;
            let r = 7.0 * s;
            let at = round(a, r, roof(r) + 0.02);
            let out = DVec3::new(a.cos() * 0.35, 1.0, a.sin() * 0.35).normalize();
            ball(
                &mut b,
                at,
                out,
                0.5,
                0.3,
                lod.pick(12, 8, 4),
                glow(rgb(150, 255, 200)),
            );
        }
        let r = 7.3 * s;
        ring(
            &mut b,
            DVec3::Y * (roof(r) + 0.02),
            DVec3::Y,
            r,
            0.16,
            seg,
            metal(chrome),
        );
        // Ribs over the top, between the ports and the red band.
        let ribs = lod.pick(24, 12, 0);
        for k in 0..ribs {
            let a = TAU * (k as f64 + 0.5) / ribs as f64;
            let path: Vec<DVec3> = (0..=8)
                .map(|i| {
                    let r = (6.75 - 2.5 * i as f64 / 8.0) * s;
                    round(a, r, roof(r) + 0.06)
                })
                .collect();
            tube(&mut b, &path, (0.16, 0.1), 6, metal(chrome));
        }
        // Gun blisters on the top: a chrome dome each, a stubby barrel and
        // its red eye.
        let guns = 8;
        for k in 0..guns {
            let a = TAU * k as f64 / guns as f64;
            let r = 5.35 * s;
            let at = round(a, r, roof(r));
            let out = DVec3::new(a.cos(), 0.0, a.sin());
            ball(
                &mut b,
                at,
                DVec3::Y,
                1.25,
                0.8,
                lod.pick(20, 12, 6),
                metal(dull),
            );
            let aim = (out + DVec3::Y * 0.35).normalize();
            lathe(
                &mut b,
                at + aim * 0.7,
                aim,
                &[
                    (0.0, 0.0),
                    (0.2, 0.0),
                    (0.16, 1.5),
                    (0.26, 1.55),
                    (0.26, 1.8),
                    (0.0, 1.8),
                ],
                lod.pick(14, 8, 6),
                |_| metal(gunmetal),
            );
            ball(
                &mut b,
                at + aim * 2.55,
                aim,
                0.17,
                1.0,
                8,
                glow(rgb(255, 60, 50)),
            );
        }
        // The aerial on the crown: a spire with three glowing balls.
        lathe(
            &mut b,
            DVec3::Y * (crown - 0.1),
            DVec3::Y,
            &[
                (0.0, 0.0),
                (0.45, 0.0),
                (0.3, 0.5),
                (0.12, 2.5),
                (0.05, 7.0),
                (0.0, 7.0),
            ],
            lod.pick(16, 10, 6),
            |_| metal(chrome),
        );
        for (y, r) in [(2.6, 0.34), (4.8, 0.26), (7.1, 0.3)] {
            ball(
                &mut b,
                DVec3::Y * (crown + y),
                DVec3::Y,
                r,
                1.0,
                12,
                glow(rgb(255, 70, 60)),
            );
        }
        // Underneath: chrome hoops round the belly.
        for r in [2.35 * s, 4.5 * s, 6.4 * s, 7.45 * s] {
            ring(
                &mut b,
                DVec3::Y * (belly(r) - 0.05),
                DVec3::Y,
                r,
                0.2,
                seg,
                metal(chrome),
            );
        }
        // The lens's three bright rings.
        for (r, c) in [
            (1.0 * s, rgb(210, 255, 225)),
            (0.66 * s, rgb(160, 255, 195)),
            (0.33 * s, rgb(230, 255, 240)),
        ] {
            ring(
                &mut b,
                DVec3::Y * (belly(0.0) - 0.04),
                DVec3::Y,
                r,
                0.12,
                lod.pick(64, 32, 12),
                glow(c),
            );
        }
        // Lit hangar slots: short glowing arcs in a ring.
        let slots = 12;
        for k in 0..slots {
            let a0 = TAU * k as f64 / slots as f64;
            let r = 5.5 * s;
            let path: Vec<DVec3> = (0..=6)
                .map(|i| {
                    let a = a0 + 0.3 * (i as f64 / 6.0 - 0.5);
                    round(a, r, belly(r) - 0.02)
                })
                .collect();
            tube(&mut b, &path, (0.5, 0.12), 6, glow(rgb(255, 214, 120)));
        }
    }
    // Six engine bulbs under the belly, glowing orange in chrome cups.
    for k in 0..6 {
        let a = TAU * k as f64 / 6.0 + 0.5;
        let r = 3.45 * s;
        let at = round(a, r, belly(r) + 0.25);
        lathe(
            &mut b,
            at,
            -DVec3::Y,
            &[(0.0, -0.1), (2.3, -0.1), (2.2, 0.5), (1.7, 0.9), (0.0, 0.9)],
            lod.pick(32, 16, 8),
            |k| {
                if k == 0 {
                    metal(chrome)
                } else {
                    metal(gunmetal)
                }
            },
        );
        ball(
            &mut b,
            at - DVec3::Y * 0.95,
            DVec3::Y,
            1.35,
            0.9,
            lod.pick(20, 12, 6),
            glow(rgb(255, 150, 60)),
        );
    }
    b.finish()
}

pub fn mothership_levels() -> Vec<LodLevel> {
    vec![
        LodLevel::new(mothership(Lod::Near), 260.0),
        LodLevel::new(mothership(Lod::Mid), 900.0),
        LodLevel::new(mothership(Lod::Far), 6000.0),
    ]
}

/// A cone of light: from radius `r0` at the origin widening to `r1`
/// `len` metres along -y, brightest at the top and fading to nothing at
/// its foot, with a soft ring of light where it lands. See-through (its
/// points' alpha), glowing in `colour`; a `strength` under 1 thins it too.
pub fn light_cone(len: f32, r0: f32, r1: f32, colour: Color, strength: f32) -> Mesh {
    const SIDES: usize = 48;
    let mut m = Mesh::new();
    let point = |m: &mut Mesh, p: Vec3, n: Vec3, alpha: f32| {
        let id = m.add_point(p).expect("finite point");
        let c = Color {
            a: (alpha * strength.min(1.0)).clamp(0.0, 1.0),
            ..colour
        };
        m.set_point_color(id, c).expect("point exists");
        m.set_point_normal(id, n).expect("point exists");
        id
    };
    let len = len.max(1.0);
    let rows: [(f32, f32); 6] = [
        (0.0, 0.42),
        (0.06, 0.32),
        (0.3, 0.2),
        (0.65, 0.14),
        (0.93, 0.1),
        (1.0, 0.0),
    ];
    let rings: Vec<Vec<PointId>> = rows
        .iter()
        .map(|&(t, alpha)| {
            (0..SIDES)
                .map(|i| {
                    let a = std::f32::consts::TAU * i as f32 / SIDES as f32;
                    let out = Vec3::new(a.cos(), 0.0, a.sin());
                    let r = r0 + (r1 - r0) * t;
                    point(&mut m, out * r - Vec3::Y * (t * len), out, alpha)
                })
                .collect()
        })
        .collect();
    for w in rings.windows(2) {
        for i in 0..SIDES {
            let j = (i + 1) % SIDES;
            // Both sides: it is seen from inside too.
            m.add_triangle(w[0][i], w[1][j], w[0][j]).expect("tri");
            m.add_triangle(w[0][i], w[1][i], w[1][j]).expect("tri");
            m.add_triangle(w[0][i], w[0][j], w[1][j]).expect("tri");
            m.add_triangle(w[0][i], w[1][j], w[1][i]).expect("tri");
        }
    }
    let band: [(f32, f32); 3] = [(r1 * 0.86, 0.0), (r1, 0.7), (r1 * 1.14, 0.0)];
    let circles: Vec<Vec<PointId>> = band
        .iter()
        .map(|&(r, alpha)| {
            (0..SIDES * 2)
                .map(|i| {
                    let a = std::f32::consts::TAU * i as f32 / (SIDES * 2) as f32;
                    point(
                        &mut m,
                        Vec3::new(a.cos() * r, 0.12 - len, a.sin() * r),
                        Vec3::Y,
                        alpha,
                    )
                })
                .collect()
        })
        .collect();
    let n = SIDES * 2;
    for w in circles.windows(2) {
        for i in 0..n {
            let j = (i + 1) % n;
            m.add_triangle(w[0][i], w[0][j], w[1][j]).expect("tri");
            m.add_triangle(w[0][i], w[1][j], w[1][i]).expect("tri");
        }
    }
    m.set_surface_material(SurfaceMaterial {
        roughness: 0.4,
        emission: strength,
        ..SurfaceMaterial::DEFAULT
    });
    m
}

// ----------------------------------------------------------------- borer

fn iron() -> Color {
    rgb(58, 56, 58)
}
fn plate() -> Color {
    rgb(84, 82, 86)
}
fn brass() -> Color {
    rgb(200, 152, 72)
}
fn steel() -> Color {
    rgb(172, 176, 180)
}
/// The Doctor's violet (his lance, his lamps).
fn aether() -> Color {
    rgb(190, 120, 255)
}

/// The Doctor's borer, without its drill: a riveted iron hull like a
/// boiler laid on its side, in plates with raised hoops and rows of
/// rivets, a hazard-striped band behind a brass collar where the drill
/// turns, four caterpillar tracks along it on the diagonals, violet
/// portholes in brass bezels down both flanks, an open crew hatch on top,
/// two headlamps on the collar and a pair of exhaust stacks at the back.
/// Origin at the middle of its tail's end, its axis along +z ([`BORER_HULL`]
/// long, the drill goes on at the far end), +y its top.
pub fn borer_hull(lod: Lod) -> Mesh {
    let mut b = MeshBuilder::new();
    let seg = lod.pick(56, 28, 14);
    let r = BORER_R;
    let len = BORER_HULL;
    let z = DVec3::Z;
    // The shell: a rounded tail, plates by turns a little lighter and
    // darker, the striped band and the collar.
    let plates = 6;
    let p0 = 0.8;
    let p1 = len - 1.7;
    let mut profile: Vec<(f64, f64)> = vec![(0.0, 0.0), (r * 0.55, 0.0), (r * 0.86, 0.3), (r, p0)];
    for k in 1..=plates {
        profile.push((r, p0 + (p1 - p0) * k as f64 / plates as f64));
    }
    // The band (hazard stripes are laid over it below), then the collar.
    profile.extend([
        (r, len - 0.85),
        (r + 0.2, len - 0.8),
        (r + 0.25, len - 0.45),
        (r + 0.25, len - 0.1),
        (r + 0.1, len),
        (0.0, len),
    ]);
    lathe(&mut b, DVec3::ZERO, z, &profile, seg, |k| match k {
        0..=2 => metal(iron()),
        k if k < 3 + plates => {
            if k % 2 == 0 {
                metal(plate())
            } else {
                metal(plate().lerp(iron(), 0.35))
            }
        }
        k if k == 3 + plates => plain(rgb(226, 178, 40)),
        _ => metal(brass()),
    });
    let round = |a: f64, rad: f64, s: f64| DVec3::new(a.sin() * rad, a.cos() * rad, s);
    // Black hazard stripes slanting across the yellow band.
    if lod != Lod::Far {
        let stripes = lod.pick(18, 10, 0);
        for k in 0..stripes {
            let a = TAU * k as f64 / stripes as f64;
            let w = TAU / stripes as f64 * 0.25;
            let (s0, s1) = (p1 + 0.03, len - 0.88);
            let rr = r + 0.012;
            let lean = 0.16;
            b.quad(
                [
                    round(a - w, rr, s0),
                    round(a + w, rr, s0),
                    round(a + w + lean, rr, s1),
                    round(a - w + lean, rr, s1),
                ],
                round(a, 1.0, 0.0),
                rgb(24, 24, 26),
            );
        }
    }
    // Hoops where the plates meet, and rivets along both sides of each.
    for k in 0..=plates {
        let s = p0 + (p1 - p0) * k as f64 / plates as f64;
        ring(&mut b, z * s, z, r + 0.02, 0.07, seg, metal(iron()));
        if lod == Lod::Near {
            let rivets = 28;
            for side in [-0.17, 0.17] {
                for i in 0..rivets {
                    let a = TAU * (i as f64 + 0.5) / rivets as f64;
                    let at = round(a, r + 0.005, s + side);
                    ball(&mut b, at, round(a, 1.0, 0.0), 0.05, 0.6, 6, metal(steel()));
                }
            }
        }
    }
    // Four caterpillar tracks on the diagonals: a long rounded pod each,
    // cleats across it.
    for k in 0..4 {
        let a = TAU * (k as f64 + 0.5) / 4.0;
        let out = round(a, 1.0, 0.0);
        let (s0, s1) = (1.3, len - 2.2);
        let path: Vec<DVec3> = (0..=10)
            .map(|i| {
                let t = i as f64 / 10.0;
                // Its ends curve in to the hull.
                let lift = 0.34 - 0.3 * ((t - 0.5).abs() * 2.0).powi(6);
                out * (r + lift) + z * (s0 + (s1 - s0) * t)
            })
            .collect();
        tube(
            &mut b,
            &path,
            (0.62, 0.3),
            lod.pick(12, 8, 6),
            metal(rgb(30, 30, 32)),
        );
        if lod != Lod::Far {
            let cleats = lod.pick(26, 13, 0);
            let across = out.cross(z).normalize();
            for i in 0..cleats {
                let s = s0 + 0.5 + (s1 - s0 - 1.0) * i as f64 / (cleats - 1) as f64;
                b.surf = Surf::Metal;
                b.oriented_box(
                    out * (r + 0.66) + z * s,
                    across,
                    DVec3::new(0.56, 0.05, 0.09),
                    steel().lerp(iron(), 0.45),
                );
                b.surf = Surf::Plain;
            }
        }
    }
    // Portholes down both flanks: violet glass in a brass bezel.
    if lod != Lod::Far {
        for side in [-1.0, 1.0] {
            for i in 0..3 {
                let s = 3.1 + 2.9 * i as f64;
                let a = side * FRAC_PI_2;
                let out = round(a, 1.0, 0.0);
                let at = round(a, r - 0.02, s);
                lathe(
                    &mut b,
                    at,
                    out,
                    &[(0.5, 0.0), (0.5, 0.12), (0.36, 0.12), (0.36, 0.05)],
                    lod.pick(24, 12, 8),
                    |_| metal(brass()),
                );
                ball(
                    &mut b,
                    at + out * 0.04,
                    out,
                    0.36,
                    0.3,
                    lod.pick(16, 10, 6),
                    glow(aether()),
                );
            }
        }
        // The crew's hatch on top, its lid thrown open.
        let s = len * 0.56;
        let at = DVec3::new(0.0, r - 0.05, s);
        lathe(
            &mut b,
            at,
            DVec3::Y,
            &[(0.78, 0.0), (0.78, 0.3), (0.66, 0.3), (0.66, 0.0)],
            lod.pick(28, 14, 8),
            |_| metal(iron()),
        );
        let hinge = at + DVec3::new(0.0, 0.3, -0.78);
        let up = DVec3::new(0.0, 0.94, -0.34).normalize();
        lathe(
            &mut b,
            hinge + up * 0.78,
            up.cross(DVec3::X).normalize(),
            &[(0.0, -0.05), (0.78, -0.05), (0.78, 0.05), (0.0, 0.05)],
            lod.pick(28, 14, 8),
            |_| metal(plate()),
        );
        // A wheel on the lid's inside.
        ring(
            &mut b,
            hinge + up * 0.78 + up.cross(DVec3::X).normalize() * 0.12,
            up.cross(DVec3::X).normalize(),
            0.3,
            0.035,
            16,
            metal(brass()),
        );
        // Two headlamps on the collar, either side of the top.
        for side in [-1.0, 1.0] {
            let a = side * 0.62;
            let at = round(a, r + 0.42, len - 0.5);
            lathe(
                &mut b,
                at - z * 0.3,
                z,
                &[
                    (0.0, 0.0),
                    (0.2, 0.0),
                    (0.34, 0.45),
                    (0.34, 0.55),
                    (0.0, 0.55),
                ],
                lod.pick(20, 12, 8),
                |k| {
                    if k == 3 {
                        glow(rgb(255, 244, 200))
                    } else {
                        metal(brass())
                    }
                },
            );
            tube(
                &mut b,
                &[round(a, r + 0.1, len - 0.5), at - z * 0.1],
                (0.07, 0.07),
                6,
                metal(iron()),
            );
        }
    }
    // Two exhaust stacks at the back, bent up and back.
    for side in [-1.0, 1.0] {
        let a = side * 0.45;
        let foot = round(a, r - 0.1, 2.0);
        let up = round(a, 1.0, 0.0);
        let path = [
            foot,
            foot + up * 0.7,
            foot + up * 1.3 - z * 0.25,
            foot + up * 2.1 - z * 0.8,
        ];
        tube(&mut b, &path, (0.2, 0.2), lod.pick(12, 8, 6), metal(iron()));
        ring(
            &mut b,
            path[3],
            (path[3] - path[2]).normalize(),
            0.21,
            0.05,
            lod.pick(14, 8, 6),
            metal(brass()),
        );
    }
    b.finish()
}

/// The borer's drill: a fluted cone of bright steel, three spiral cutting
/// flutes round it, on a short shank. Origin at the middle of its root (on
/// the hull's collar), its tip [`BORER_NOSE`] along +z; it turns about z.
pub fn borer_drill(lod: Lod) -> Mesh {
    let mut b = MeshBuilder::new();
    let len = BORER_NOSE;
    let br = BORER_R + 0.25;
    let along = lod.pick(96, 40, 14);
    let around = lod.pick(64, 32, 14);
    let flutes = 3.0;
    let twist = 2.2;
    let blade = |a: f64, t: f64| {
        let ph = a * flutes - TAU * twist * t * flutes;
        (ph.sin() * 0.5 + 0.5).powf(1.6)
    };
    let rows: Vec<Vec<DVec3>> = (0..=along)
        .map(|i| {
            // From the tip (t 0) back to the root (t 1).
            let t = i as f64 / along as f64;
            let base = if t < 0.07 {
                br * 0.16 * (1.0 - (1.0 - t / 0.07).powi(2)).sqrt()
            } else if t < 0.9 {
                br * (0.16 + 0.84 * (t - 0.07) / 0.83)
            } else {
                br
            };
            (0..around)
                .map(|j| {
                    let a = TAU * j as f64 / around as f64;
                    let k = if t >= 0.9 {
                        0.9
                    } else {
                        0.8 + 0.2 * blade(a, t)
                    };
                    let rad = base * k;
                    DVec3::new(a.sin() * rad, a.cos() * rad, len * (1.0 - t))
                })
                .collect()
        })
        .collect();
    surface(&mut b, &rows, true, |i, j| {
        let a = TAU * j as f64 / around as f64;
        let t = i as f64 / along as f64;
        // Bright worn edges on the blades, darker steel in the hollows.
        metal(steel().lerp(rgb(88, 92, 98), (1.0 - blade(a, t)) as f32 * 0.6))
    });
    // The root's back face (seen when it is drawn apart from the hull).
    lathe(
        &mut b,
        DVec3::ZERO,
        -DVec3::Z,
        &[(br * 0.9, 0.0), (br * 0.6, 0.12), (0.0, 0.12)],
        around,
        |_| metal(iron()),
    );
    b.finish()
}

pub fn borer_hull_levels() -> Vec<LodLevel> {
    vec![
        LodLevel::new(borer_hull(Lod::Near), 45.0),
        LodLevel::new(borer_hull(Lod::Mid), 170.0),
        LodLevel::new(borer_hull(Lod::Far), 1500.0),
    ]
}

// ----------------------------------------------------------------- flare

/// A star shell hanging in the sky: a small core too bright to look at
/// and a wide soft halo round it, both glowing in `colour`. See-through
/// (its points' alpha); origin at its middle.
pub fn flare(colour: Color) -> Mesh {
    const SEG: usize = 20;
    let mut m = Mesh::new();
    let mut shell = |r: f32, alpha: f32, edge: f32| {
        let rows = SEG / 2;
        let ids: Vec<Vec<PointId>> = (0..=rows)
            .map(|i| {
                let a = std::f32::consts::PI * i as f32 / rows as f32;
                (0..SEG)
                    .map(|j| {
                        let t = std::f32::consts::TAU * j as f32 / SEG as f32;
                        let n = Vec3::new(a.sin() * t.cos(), a.cos(), a.sin() * t.sin());
                        let id = m.add_point(n * r).expect("finite point");
                        let c = Color {
                            a: alpha + (edge - alpha) * (i as f32 / rows as f32 - 0.5).abs() * 2.0,
                            ..colour
                        };
                        m.set_point_color(id, c).expect("point exists");
                        m.set_point_normal(id, n).expect("point exists");
                        id
                    })
                    .collect()
            })
            .collect();
        for w in ids.windows(2) {
            for j in 0..SEG {
                let k = (j + 1) % SEG;
                m.add_triangle(w[0][j], w[0][k], w[1][k]).expect("tri");
                m.add_triangle(w[0][j], w[1][k], w[1][j]).expect("tri");
            }
        }
    };
    shell(1.4, 1.0, 1.0);
    shell(4.5, 0.3, 0.3);
    shell(9.0, 0.1, 0.1);
    m.set_surface_material(SurfaceMaterial {
        roughness: 0.4,
        emission: 6.0,
        ..SurfaceMaterial::DEFAULT
    });
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    fn span(m: &Mesh) -> (Vec3, Vec3) {
        m.bounds().expect("a mesh with points")
    }

    #[test]
    fn the_mothership_is_as_big_as_it_is_solid() {
        let (lo, hi) = span(&mothership(Lod::Far));
        let r = hw_sim::events::MOTHERSHIP_RADIUS as f32;
        assert!(
            (hi.x - r).abs() < 0.8 && (lo.x + r).abs() < 0.8,
            "{lo} {hi}"
        );
        assert!((lo.y + MOTHERSHIP_LENS as f32).abs() < 1.5, "{lo}");
    }

    #[test]
    fn the_borer_is_as_long_and_thick_as_it_is_solid() {
        let (lo, hi) = span(&borer_hull(Lod::Mid));
        assert!(lo.z.abs() < 0.05 && (hi.z - BORER_HULL as f32).abs() < 0.05);
        // The hull, its tracks standing a little proud of it.
        assert!(hi.x < BORER_R as f32 + 1.1 && hi.x > BORER_R as f32);
        let (lo, hi) = span(&borer_drill(Lod::Mid));
        assert!((hi.z - BORER_NOSE as f32).abs() < 0.05 && lo.z > -0.2);
        // The close-up carries a close-up's detail.
        let near = borer_hull(Lod::Near).build().triangle_count()
            + borer_drill(Lod::Near).build().triangle_count();
        assert!(near > 12_000, "{near} triangles");
    }
}
