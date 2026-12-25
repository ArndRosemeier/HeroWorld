//! The hero's base (`hw_gen::urban::herobase`) and what stands in it.
//!
//! The building: a round room of glass between gold fins under a white
//! "tulip" roof that sweeps up from one stem, turquoise underneath, with a
//! gold star on a pylon over it and an atomic starburst on a mast by the
//! path. Inside, a terrazzo floor and sixteen white plinths with brass
//! collars under glass bells.
//!
//! The trophies ([`trophy`]): one small model per [`Trophy`], each on a
//! collar of bronze, silver or gold. They are built in their own frame:
//! the origin on the plinth's velvet, +z towards whoever looks at it.
//!
//! Everything is built from the numbers its collision uses.

use crate::carmesh::{lathe, Paint};
use crate::citymesh::{MeshBuilder, Surf};
use crate::interior::pieces::{brass, chrome, Maker, Mat};
use crate::landmarkview::star_upright;
use crate::skins::{Base, Skin, Tex, Wear};
use crate::trophies::{Tier, Trophy};
use engine::prelude::*;
use glam::{DVec2, DVec3};
use hw_gen::urban::herobase::*;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

fn white() -> Color {
    rgb(244, 240, 230)
}
/// The base's own colour: the turquoise of the roof's underside.
pub fn aqua() -> Color {
    rgb(58, 186, 182)
}
fn gold() -> Color {
    rgb(226, 180, 72)
}
fn warm() -> Color {
    rgb(255, 232, 186)
}
fn velvet() -> Color {
    rgb(34, 38, 92)
}

/// The point at angle `a` (from +z towards +x), `r` out, `y` up.
fn at(a: f64, r: f64, y: f64) -> DVec3 {
    DVec3::new(r * a.sin(), y, r * a.cos())
}

/// A grid whose faces look the way `out_at` points at each of them.
fn facing(
    b: &mut MeshBuilder,
    rows: &[Vec<DVec3>],
    wrap: bool,
    out_at: impl Fn(DVec3) -> DVec3,
    paint: Paint,
) {
    let mut acc = 0.0;
    for i in 0..rows.len().saturating_sub(1) {
        for j in 0..rows[i].len().saturating_sub(1) {
            let du = rows[i + 1][j] - rows[i][j];
            let dv = rows[i][j + 1] - rows[i][j];
            acc += du.cross(dv).dot(out_at(rows[i][j] + (du + dv) * 0.5));
        }
    }
    b.grid(rows, wrap, acc >= 0.0, |_, _| paint);
}

/// A piece of a solid of revolution about the y axis, between two angles:
/// `profile` is (radius, height) round its section, which faces away from
/// its own middle.
fn arc(b: &mut MeshBuilder, profile: &[(f64, f64)], (a0, a1): (f64, f64), n: usize, paint: Paint) {
    let rows: Vec<Vec<DVec3>> = profile
        .iter()
        .map(|&(r, y)| {
            (0..=n)
                .map(|j| at(a0 + (a1 - a0) * j as f64 / n as f64, r, y))
                .collect()
        })
        .collect();
    let k = profile.len() as f64;
    let (rc, yc) = profile
        .iter()
        .fold((0.0, 0.0), |s, p| (s.0 + p.0 / k, s.1 + p.1 / k));
    facing(
        b,
        &rows,
        false,
        |p| {
            let flat = DVec3::new(p.x, 0.0, p.z);
            let r = flat.length().max(1e-9);
            p - (flat * (rc / r) + DVec3::Y * yc)
        },
        paint,
    );
}

/// A flat ring lying at `y`, facing up.
fn flat_ring(b: &mut MeshBuilder, (r0, r1): (f64, f64), y: f64, seg: usize, paint: Paint) {
    let ring = |r: f64| -> Vec<DVec3> {
        (0..seg)
            .map(|j| at(TAU * j as f64 / seg as f64, r, y))
            .collect()
    };
    facing(b, &[ring(r0), ring(r1)], true, |_| DVec3::Y, paint);
}

fn enamel(b: &mut MeshBuilder, near: bool) {
    b.surf = Surf::Plain;
    b.tex = near.then(|| Tex::from(Skin::new(Base::Enamel, Wear::Fresh)));
}

/// The base, in its own frame: origin on the plinth's top, the doorway
/// towards +z.
pub fn base(b: &mut MeshBuilder, near: bool) {
    let seg = if near { 72 } else { 20 };
    let round = if near { 24 } else { 8 };
    let plain = |c: Color| -> Paint { Some((Surf::Plain, c)) };
    let metal = |c: Color| -> Paint { Some((Surf::Metal, c)) };

    // The stem and the roof in one turn: up the stem, out along the
    // underside, round the rim and back over the top.
    let mut prof = vec![
        (STEM_R + 0.1, 0.0),
        (STEM_R + 0.06, 0.1),
        (STEM_R - 0.04, 0.3),
        (STEM_R - 0.14, 1.3),
        (STEM_R - 0.12, 2.1),
        (STEM_R, ROOF_UNDER.0),
    ];
    let stem = prof.len() - 1;
    for r in [1.3, 2.2, 3.4, 4.6, 5.8, ROOM_R, 7.6, 8.2, 8.8, 9.3] {
        prof.push((r, roof_under(r)));
    }
    prof.push((ROOF_R, ROOF_UNDER.1));
    let rim = prof.len() - 1;
    prof.push((ROOF_R, roof_top(ROOF_R) - 0.05));
    prof.push((ROOF_R - 0.1, roof_top(ROOF_R - 0.1)));
    for r in [8.0, 6.0, 4.0, 2.0, 0.6] {
        prof.push((r, roof_top(r)));
    }
    prof.push((0.0, ROOF_TOP.1));
    enamel(b, near);
    lathe(b, DVec3::ZERO, DVec3::Y, &prof, seg, |k| {
        if k < stem {
            plain(white())
        } else if k < rim {
            plain(aqua())
        } else if k == rim {
            metal(gold())
        } else {
            plain(white())
        }
    });
    b.tex = None;

    // The pylon on the roof and its star.
    let top = DVec3::Y * ROOF_TOP.1;
    lathe(
        b,
        top - DVec3::Y * 0.12,
        DVec3::Y,
        &[
            (0.55, 0.0),
            (0.32, 0.5),
            (0.15, 3.4),
            (0.09, PYLON_TOP - ROOF_TOP.1 - 0.75),
            (0.0, PYLON_TOP - ROOF_TOP.1 - 0.7),
        ],
        round,
        |_| plain(white()),
    );
    for (r, y) in [(0.6, 1.3), (0.46, 2.3), (0.33, 3.2)] {
        lathe(
            b,
            top + DVec3::Y * y,
            DVec3::Y,
            &[(0.0, 0.0), (r, 0.04), (r, 0.12), (0.0, 0.16)],
            round,
            |_| metal(gold()),
        );
    }
    b.surf = Surf::Metal;
    star_upright(b, DVec3::Y * PYLON_TOP, 0.85, 0.16, gold());
    b.surf = Surf::Plain;

    let a0 = door_angle();
    let mid_r = ROOM_R - WALL_T * 0.5;
    if !near {
        // From afar: the glass as one dark band.
        arc(
            b,
            &[(ROOM_R, 0.0), (ROOM_R, WALL_TOP)],
            (a0, TAU - a0),
            seg,
            Some((Surf::Glass, rgb(60, 110, 120))),
        );
        return;
    }

    // The kerb the glass stands on.
    arc(
        b,
        &[
            (ROOM_R + 0.1, 0.0),
            (ROOM_R + 0.1, 0.3),
            (ROOM_R + 0.04, 0.36),
            (ROOM_R - WALL_T - 0.04, 0.36),
            (ROOM_R - WALL_T - 0.04, 0.0),
        ],
        (a0, TAU - a0),
        seg,
        plain(rgb(214, 206, 190)),
    );
    // The glass: one sheet seen from outside, one from inside.
    let pane = Some((Surf::Glass, rgb(170, 222, 226).with_alpha(0.2)));
    let sheet = |r: f64| -> Vec<Vec<DVec3>> {
        [0.3, WALL_TOP + 0.03]
            .iter()
            .map(|&y| {
                (0..=seg)
                    .map(|j| at(a0 + (TAU - 2.0 * a0) * j as f64 / seg as f64, r, y))
                    .collect()
            })
            .collect()
    };
    let flat = |p: DVec3| DVec3::new(p.x, 0.0, p.z);
    facing(b, &sheet(ROOM_R - 0.04), false, flat, pane);
    facing(b, &sheet(ROOM_R - WALL_T + 0.04), false, |p| -flat(p), pane);
    // Gold fins between the panes, and the doorway's two posts.
    b.surf = Surf::Metal;
    for k in (0..=WALL_PIECES).step_by(2) {
        let a = if k == WALL_PIECES {
            wall_piece(k - 1).1
        } else {
            wall_piece(k).0
        };
        let post = k == 0 || k == WALL_PIECES;
        let (w, d) = if post { (0.09, 0.2) } else { (0.035, 0.19) };
        b.oriented_box(
            at(a, mid_r, (0.3 + WALL_TOP) * 0.5 + 0.03),
            at(a + FRAC_PI_2, 1.0, 0.0),
            DVec3::new(w, (WALL_TOP - 0.3) * 0.5 + 0.05, d),
            gold(),
        );
    }
    b.surf = Surf::Plain;
    // Over the doorway: a turquoise header with the heroes' star.
    let door_z = mid_r * a0.cos();
    let head_y = (DOOR_H + WALL_TOP) * 0.5 + 0.04;
    enamel(b, near);
    b.oriented_box(
        DVec3::new(0.0, head_y, door_z),
        DVec3::X,
        DVec3::new(
            DOOR_HALF + 0.02,
            (WALL_TOP - DOOR_H) * 0.5 + 0.04,
            WALL_T * 0.5 + 0.03,
        ),
        aqua(),
    );
    b.tex = None;
    b.surf = Surf::Metal;
    star_upright(
        b,
        DVec3::new(0.0, head_y, door_z + WALL_T * 0.5 + 0.05),
        0.34,
        0.05,
        gold(),
    );
    b.surf = Surf::Plain;

    // The floor: terrazzo a centimetre over the plinth, a brass ring let
    // into it, a brass threshold.
    b.tex = Some(Tex::from(Skin::new(Base::Terrazzo, Wear::Fresh)));
    let floor: Vec<DVec3> = (0..seg)
        .map(|j| at(-TAU * j as f64 / seg as f64, ROOM_R - WALL_T, 0.012))
        .collect();
    b.polygon(&floor, DVec3::Y, rgb(232, 226, 210));
    b.tex = None;
    flat_ring(b, (3.72, 3.86), 0.024, seg, metal(brass()));
    flat_ring(b, (0.95, 1.05), 0.024, seg, metal(brass()));
    {
        let mut m = Maker::new(b, DVec3::ZERO, DVec3::Z, 24, Wear::Fresh);
        m.block(
            Mat::Brass,
            DVec3::new(-DOOR_HALF + 0.1, 0.0, ROOM_R - WALL_T - 0.1),
            DVec3::new(DOOR_HALF - 0.1, 0.03, ROOM_R + 0.14),
        );
    }

    // The plinths under their bells, each facing the aisle, a light in
    // the ceiling over it.
    for k in 0..SLOTS {
        let p = slot(k);
        let face = if k < WALL_SLOTS { -p } else { p };
        let mut m = Maker::new(
            b,
            DVec3::new(p.x, 0.0, p.y),
            DVec3::new(face.x, 0.0, face.y),
            24,
            Wear::Fresh,
        );
        plinth(&mut m);
        let r = p.length();
        lathe(
            b,
            DVec3::new(p.x, roof_under(r) - 0.07, p.y),
            DVec3::Y,
            &[(0.0, 0.0), (0.1, 0.0), (0.13, 0.05), (0.13, 0.14)],
            16,
            |j| {
                if j == 0 {
                    Some((Surf::Glow, warm()))
                } else {
                    metal(brass())
                }
            },
        );
    }

    // Lights under the eaves.
    b.surf = Surf::Glow;
    for k in 0..28 {
        let a = TAU * (k as f64 + 0.5) / 28.0;
        b.oriented_box(
            at(a, 8.7, roof_under(8.7) - 0.02),
            at(a + FRAC_PI_2, 1.0, 0.0),
            DVec3::new(0.11, 0.05, 0.11),
            warm(),
        );
    }
    b.surf = Surf::Plain;

    // The sign mast by the path: three turquoise and gold saucers on a
    // white mast, an atomic starburst on top.
    let foot = DVec3::new(SIGN.0, 0.0, SIGN.1);
    lathe(
        b,
        foot,
        DVec3::Y,
        &[
            (SIGN_R, 0.0),
            (SIGN_R - 0.03, 0.14),
            (0.19, 0.3),
            (0.08, SIGN_TOP - 0.3),
            (0.0, SIGN_TOP - 0.28),
        ],
        round,
        |_| plain(white()),
    );
    for (k, (r, y)) in [(0.62, 3.0), (0.48, 3.9), (0.36, 4.7)]
        .into_iter()
        .enumerate()
    {
        lathe(
            b,
            foot + DVec3::Y * y,
            DVec3::Y,
            &[
                (0.0, 0.0),
                (r * 0.6, 0.03),
                (r, 0.1),
                (r, 0.16),
                (r * 0.5, 0.24),
                (0.0, 0.26),
            ],
            round,
            |j| {
                if j == 2 {
                    metal(gold())
                } else if k == 1 {
                    plain(white())
                } else {
                    plain(aqua())
                }
            },
        );
    }
    let burst = foot + DVec3::Y * (SIGN_TOP + 0.05);
    let mut m = Maker::new(b, burst, DVec3::Z, 16, Wear::Fresh);
    m.blob(Mat::Brass, DVec3::ZERO, DVec3::splat(0.17), 0.0, (1.0, 1.0));
    let rays = 14;
    for k in 0..rays {
        // Evenly over the ball (a golden spiral), long and short in turn.
        let y = 1.0 - 2.0 * (k as f64 + 0.5) / rays as f64;
        let ring = (1.0 - y * y).sqrt();
        let a = k as f64 * 2.399_963;
        let d = DVec3::new(ring * a.cos(), y, ring * a.sin());
        let len = if k % 2 == 0 { 0.85 } else { 0.55 };
        m.tube(Mat::Brass, &[d * 0.1, d * len], 0.02);
        m.blob(Mat::Brass, d * len, DVec3::splat(0.055), 0.0, (1.0, 1.0));
    }
}

/// One plinth with its velvet and its glass bell, standing at the maker's
/// origin, its brass plate towards +z.
fn plinth(m: &mut Maker) {
    let r = PLINTH_R;
    m.lathe(
        Mat::Plain(white()),
        DVec3::ZERO,
        &[
            (r + 0.02, 0.0),
            (r + 0.02, 0.07),
            (r - 0.05, 0.12),
            (r - 0.1, 0.84),
            (0.0, 0.84),
        ],
    );
    m.lathe(
        Mat::Brass,
        DVec3::Y * 0.8,
        &[
            (r - 0.07, 0.0),
            (r, 0.06),
            (r, PLINTH_H - 0.8),
            (0.0, PLINTH_H - 0.8),
        ],
    );
    m.lathe(
        Mat::Plain(velvet()),
        DVec3::Y * PLINTH_H,
        &[(TROPHY_R + 0.07, 0.0), (TROPHY_R + 0.07, PAD), (0.0, PAD)],
    );
    // The plate with the trophy's name.
    m.block(
        Mat::Brass,
        DVec3::new(-0.1, 0.5, 0.2),
        DVec3::new(0.1, 0.63, r - 0.045),
    );
    // The bell: thin glass, a brass knob on top.
    let (o, seg) = (m.p(DVec3::Y * PLINTH_H), m.seg);
    let top = BELL_TOP - PLINTH_H;
    lathe(
        m.b,
        o,
        DVec3::Y,
        &[
            (r - 0.035, 0.0),
            (r - 0.035, top - 0.42),
            (r - 0.08, top - 0.26),
            (r - 0.2, top - 0.13),
            (0.05, top - 0.085),
            (0.0, top - 0.08),
        ],
        seg,
        |_| Some((Surf::Glass, rgb(206, 236, 240).with_alpha(0.13))),
    );
    m.blob(
        Mat::Brass,
        DVec3::Y * (BELL_TOP - 0.065),
        DVec3::splat(0.04),
        0.0,
        (1.0, 1.0),
    );
}

/// The velvet's thickness: a trophy stands this far above its plinth.
pub const PAD: f64 = 0.02;
/// A trophy's widest: it has to fit under the bell.
pub const TROPHY_R: f64 = 0.27;
/// ... and its tallest.
pub const TROPHY_H: f64 = 0.98;

fn tier_colour(t: Tier) -> Color {
    match t {
        Tier::Bronze => rgb(184, 118, 66),
        Tier::Silver => chrome(),
        Tier::Gold => rgb(236, 188, 64),
    }
}

/// A turned part in any colour and surface, about `axis` from `o`.
fn turn(m: &mut Maker, paint: (Surf, Color), o: DVec3, axis: DVec3, profile: &[(f64, f64)]) {
    let (o, axis, seg) = (m.p(o), m.d(axis), m.seg);
    lathe(m.b, o, axis, profile, seg, |_| Some(paint));
}

/// A ball.
fn ball(m: &mut Maker, mat: Mat, c: DVec3, r: f64) {
    m.blob(mat, c, DVec3::splat(r), 0.0, (1.0, 1.0));
}

/// A five-pointed star facing the maker's +z.
fn star(m: &mut Maker, paint: (Surf, Color), c: DVec3, r: f64, t: f64) {
    let before = m.b.frame;
    m.b.frame = Some((m.p(DVec3::ZERO), m.d(DVec3::X), m.d(DVec3::Z)));
    m.b.surf = paint.0;
    star_upright(m.b, c, r, t, paint.1);
    m.b.surf = Surf::Plain;
    m.b.frame = before;
}

/// A trophy's model: the origin on the velvet, +z to the front. `seg`:
/// sides of its round parts (24 up close).
pub fn trophy(t: Trophy, tier: Tier, seg: usize) -> Mesh {
    let mut b = MeshBuilder::new();
    let mut m = Maker::new(&mut b, DVec3::ZERO, DVec3::Z, seg, Wear::Fresh);
    trophy_into(&mut m, t, tier);
    b.finish()
}

/// The same into a maker's frame.
pub fn trophy_into(m: &mut Maker, t: Trophy, tier: Tier) {
    let metal = (Surf::Metal, tier_colour(tier));
    // The collar every trophy stands on.
    turn(
        m,
        metal,
        DVec3::ZERO,
        DVec3::Y,
        &[(0.25, 0.0), (0.25, 0.025), (0.21, 0.06), (0.0, 0.06)],
    );
    let up = |y: f64| DVec3::Y * y;
    let v = DVec3::new;
    let steel = rgb(96, 102, 112);
    let iron = rgb(58, 60, 66);
    let red = rgb(196, 44, 40);
    match t {
        Trophy::Medal => {
            // A medal on its ribbon, hung from a little chrome stand.
            m.lathe(
                Mat::Chrome,
                up(0.06),
                &[(0.035, 0.0), (0.016, 0.1), (0.014, 0.62), (0.0, 0.63)],
            );
            m.tube(Mat::Chrome, &[v(-0.1, 0.66, 0.0), v(0.1, 0.66, 0.0)], 0.014);
            m.block(Mat::Plain(red), v(-0.06, 0.4, 0.03), v(0.06, 0.66, 0.045));
            m.block(
                Mat::Plain(white()),
                v(-0.016, 0.403, 0.02),
                v(0.016, 0.657, 0.058),
            );
            m.ring(
                Mat::Brass,
                v(0.0, 0.405, 0.04),
                DVec3::X,
                DVec3::Y,
                0.024,
                0.007,
            );
            turn(
                m,
                metal,
                v(0.0, 0.27, 0.026),
                DVec3::Z,
                &[
                    (0.0, 0.0),
                    (0.125, 0.0),
                    (0.135, 0.014),
                    (0.125, 0.028),
                    (0.0, 0.028),
                ],
            );
            m.ring(
                Mat::Brass,
                v(0.0, 0.27, 0.04),
                DVec3::X,
                DVec3::Y,
                0.118,
                0.009,
            );
            star(m, (Surf::Metal, brass()), v(0.0, 0.27, 0.058), 0.085, 0.016);
        }
        Trophy::SentryEye => {
            // A robo-sentry's eye: a steel ball on its torn-off neck, the
            // red lens still glowing, its aerial bent.
            m.lathe(
                Mat::Plain(steel),
                up(0.06),
                &[
                    (0.09, 0.0),
                    (0.06, 0.05),
                    (0.05, 0.2),
                    (0.075, 0.24),
                    (0.0, 0.25),
                ],
            );
            for y in [0.12, 0.17, 0.22] {
                m.ring(Mat::Chrome, up(y), DVec3::X, DVec3::Z, 0.056, 0.012);
            }
            ball(m, Mat::Plain(steel), up(0.47), 0.2);
            m.ring(Mat::Chrome, up(0.47), DVec3::X, DVec3::Z, 0.2, 0.014);
            turn(
                m,
                (Surf::Metal, chrome()),
                v(0.0, 0.47, 0.13),
                DVec3::Z,
                &[(0.13, 0.0), (0.135, 0.07), (0.115, 0.09), (0.1, 0.075)],
            );
            turn(
                m,
                (Surf::Glow, rgb(255, 60, 40)),
                v(0.0, 0.47, 0.17),
                DVec3::Z,
                &[(0.104, 0.0), (0.09, 0.04), (0.05, 0.062), (0.0, 0.068)],
            );
            m.tube(
                Mat::Chrome,
                &[
                    v(0.07, 0.65, -0.03),
                    v(0.09, 0.8, -0.03),
                    v(0.15, 0.9, -0.01),
                ],
                0.008,
            );
            ball(m, Mat::Plain(red), v(0.15, 0.9, -0.01), 0.022);
            for x in [-0.09, 0.09] {
                ball(m, Mat::Chrome, v(x, 0.61, 0.1), 0.018);
            }
        }
        Trophy::Strongbox => {
            // The Syndicate's strongbox, its door hanging open on the
            // gold inside.
            let green = rgb(40, 84, 62);
            // Set back on its collar, so the open door stays under the bell.
            let m = &mut m.sub(v(0.0, 0.0, -0.09), 0.0);
            m.blob(
                Mat::Plain(green),
                up(0.25),
                v(0.2, 0.19, 0.15),
                0.0,
                (0.25, 0.25),
            );
            // The dark inside, and bars of gold in it.
            m.block(
                Mat::Plain(rgb(20, 24, 22)),
                v(-0.15, 0.11, 0.1),
                v(0.15, 0.39, 0.162),
            );
            for (x, y) in [(-0.07, 0.125), (0.05, 0.125), (-0.01, 0.185)] {
                m.blob(
                    Mat::Brass,
                    v(x, y + 0.03, 0.15),
                    v(0.055, 0.028, 0.05),
                    0.0,
                    (0.35, 0.35),
                );
            }
            // The door, swung open to the right on its hinges.
            let mut door = m.sub(v(0.185, 0.0, 0.16), 0.55);
            door.blob(
                Mat::Plain(green),
                v(-0.16, 0.25, 0.015),
                v(0.165, 0.165, 0.022),
                0.0,
                (0.25, 0.25),
            );
            turn(
                &mut door,
                (Surf::Metal, brass()),
                v(-0.16, 0.25, 0.03),
                DVec3::Z,
                &[
                    (0.0, 0.0),
                    (0.06, 0.0),
                    (0.06, 0.02),
                    (0.035, 0.035),
                    (0.0, 0.035),
                ],
            );
            door.tube(
                Mat::Chrome,
                &[
                    v(-0.07, 0.25, 0.04),
                    v(-0.07, 0.25, 0.07),
                    v(-0.07, 0.17, 0.07),
                ],
                0.01,
            );
            for y in [0.14, 0.36] {
                ball(m, Mat::Chrome, v(0.19, y, 0.155), 0.02);
            }
            // A sack on top that never made it out of the door.
            m.blob(
                Mat::Plain(rgb(190, 170, 128)),
                v(-0.04, 0.5, 0.0),
                v(0.09, 0.075, 0.08),
                0.0,
                (0.8, 0.7),
            );
            m.lathe(
                Mat::Plain(rgb(190, 170, 128)),
                v(-0.04, 0.555, 0.0),
                &[(0.03, 0.0), (0.02, 0.03), (0.045, 0.07), (0.0, 0.06)],
            );
        }
        Trophy::ShipsWheel => {
            // A ship's wheel of dark wood and brass on a stand.
            let wood = rgb(110, 66, 38);
            m.lathe(
                Mat::Plain(wood),
                up(0.06),
                &[(0.07, 0.0), (0.035, 0.06), (0.03, 0.22), (0.0, 0.23)],
            );
            let c = v(0.0, 0.52, 0.0);
            m.ring(Mat::Plain(wood), c, DVec3::X, DVec3::Y, 0.19, 0.022);
            m.ring(
                Mat::Brass,
                c + DVec3::Z * 0.018,
                DVec3::X,
                DVec3::Y,
                0.19,
                0.012,
            );
            for k in 0..8 {
                let a = TAU * k as f64 / 8.0 + 0.2;
                let d = v(a.sin(), a.cos(), 0.0);
                m.tube(Mat::Plain(wood), &[c + d * 0.04, c + d * 0.24], 0.012);
                // The handle: turned, thicker towards its end.
                turn(
                    m,
                    (Surf::Plain, wood),
                    c + d * 0.21,
                    d,
                    &[(0.012, 0.0), (0.02, 0.02), (0.017, 0.045), (0.0, 0.055)],
                );
            }
            turn(
                m,
                (Surf::Metal, brass()),
                c - DVec3::Z * 0.03,
                DVec3::Z,
                &[
                    (0.0, 0.0),
                    (0.05, 0.0),
                    (0.055, 0.03),
                    (0.045, 0.06),
                    (0.02, 0.075),
                    (0.0, 0.075),
                ],
            );
        }
        Trophy::Saucer => {
            // The mothership to scale, banking on a chrome rod.
            m.tube(
                Mat::Chrome,
                &[up(0.06), v(0.0, 0.3, 0.0), v(0.0, 0.46, 0.0)],
                0.012,
            );
            let c = v(0.0, 0.5, 0.0);
            let tilt = v(0.26, 0.96, 0.08).normalize();
            turn(
                m,
                (Surf::Plain, rgb(142, 150, 160)),
                c - tilt * 0.05,
                tilt,
                &[
                    (0.0, 0.0),
                    (0.09, 0.005),
                    (0.2, 0.035),
                    (0.255, 0.05),
                    (0.2, 0.068),
                    (0.11, 0.09),
                    (0.0, 0.092),
                ],
            );
            let (e1, e2) = {
                let e1 = tilt.cross(DVec3::Z).normalize();
                (e1, tilt.cross(e1))
            };
            m.ring(Mat::Glow(rgb(120, 255, 150)), c, e1, e2, 0.258, 0.009);
            turn(
                m,
                (Surf::Glass, rgb(140, 255, 190).with_alpha(0.55)),
                c + tilt * 0.035,
                tilt,
                &[(0.1, 0.0), (0.09, 0.05), (0.055, 0.085), (0.0, 0.098)],
            );
            for k in 0..3 {
                let a = TAU * k as f64 / 3.0;
                let d = e1 * a.cos() + e2 * a.sin();
                ball(
                    m,
                    Mat::Glow(rgb(120, 255, 150)),
                    c + d * 0.14 - tilt * 0.035,
                    0.022,
                );
            }
        }
        Trophy::ColossusEye => {
            // The colossus's eye: a riveted iron ring round a red lens the
            // size of a dinner plate, on its broken bracket.
            m.blob(
                Mat::Plain(iron),
                v(0.0, 0.13, -0.02),
                v(0.1, 0.08, 0.07),
                0.0,
                (0.4, 0.4),
            );
            let c = v(0.0, 0.47, 0.0);
            let back = v(0.0, 0.26, 0.966);
            let (e1, e2) = (DVec3::X, back.cross(DVec3::X));
            m.ring(Mat::Plain(iron), c, e1, e2, 0.215, 0.04);
            turn(
                m,
                (Surf::Plain, iron),
                c - back * 0.07,
                back,
                &[(0.0, 0.0), (0.16, 0.0), (0.21, 0.035), (0.2, 0.07)],
            );
            turn(
                m,
                (Surf::Glow, rgb(255, 52, 30)),
                c + back * 0.0,
                back,
                &[(0.19, 0.0), (0.16, 0.035), (0.09, 0.062), (0.0, 0.07)],
            );
            turn(
                m,
                (Surf::Glow, rgb(255, 190, 120)),
                c + back * 0.058,
                back,
                &[(0.05, 0.0), (0.035, 0.02), (0.0, 0.026)],
            );
            for k in 0..12 {
                let a = TAU * k as f64 / 12.0;
                ball(
                    m,
                    Mat::Chrome,
                    c + (e1 * a.cos() + e2 * a.sin()) * 0.215 + back * 0.038,
                    0.014,
                );
            }
        }
        Trophy::DoctorsHelmet => {
            // The Doctor's thinking helmet on a wig stand: a copper dome,
            // a coil on its crown, two aerials with green sparks.
            let copper = rgb(196, 118, 72);
            let arc = rgb(150, 255, 110);
            m.lathe(
                Mat::Plain(white()),
                up(0.06),
                &[(0.08, 0.0), (0.04, 0.05), (0.035, 0.2), (0.0, 0.21)],
            );
            m.blob(
                Mat::Plain(white()),
                up(0.36),
                v(0.1, 0.125, 0.11),
                0.0,
                (0.9, 0.9),
            );
            turn(
                m,
                (Surf::Metal, copper),
                up(0.37),
                DVec3::Y,
                &[
                    (0.135, 0.0),
                    (0.138, 0.05),
                    (0.12, 0.11),
                    (0.08, 0.15),
                    (0.0, 0.165),
                ],
            );
            m.ring(Mat::Brass, up(0.375), DVec3::X, DVec3::Z, 0.137, 0.014);
            for k in 0..4 {
                m.ring(
                    Mat::Chrome,
                    up(0.545 + 0.022 * k as f64),
                    DVec3::X,
                    DVec3::Z,
                    0.035,
                    0.008,
                );
            }
            m.lathe(
                Mat::Chrome,
                up(0.53),
                &[(0.015, 0.0), (0.012, 0.13), (0.0, 0.135)],
            );
            ball(m, Mat::Glow(arc), up(0.685), 0.028);
            for s in [-1.0, 1.0] {
                m.tube(
                    Mat::Chrome,
                    &[
                        v(s * 0.11, 0.46, 0.0),
                        v(s * 0.17, 0.6, 0.0),
                        v(s * 0.19, 0.74, 0.0),
                    ],
                    0.007,
                );
                ball(m, Mat::Glow(arc), v(s * 0.19, 0.75, 0.0), 0.02);
                // Dials over the temples.
                turn(
                    m,
                    (Surf::Metal, brass()),
                    v(s * 0.118, 0.42, 0.045),
                    v(s, 0.0, 0.35).normalize(),
                    &[(0.0, 0.0), (0.03, 0.0), (0.03, 0.018), (0.0, 0.018)],
                );
            }
            // Goggles pushed up on the brim.
            for s in [-1.0, 1.0] {
                turn(
                    m,
                    (Surf::Metal, brass()),
                    v(s * 0.05, 0.43, 0.118),
                    DVec3::Z,
                    &[(0.036, 0.0), (0.036, 0.03), (0.028, 0.034)],
                );
                turn(
                    m,
                    (Surf::Glass, rgb(120, 220, 150).with_alpha(0.6)),
                    v(s * 0.05, 0.43, 0.142),
                    DVec3::Z,
                    &[(0.03, 0.0), (0.02, 0.008), (0.0, 0.011)],
                );
            }
        }
        Trophy::DrillBit => {
            // The borer's point: a dark steel cone, a bright cutting
            // spiral wound up it, bolts round its foot.
            let cone = [(0.16, 0.19), (0.54, 0.11), (0.84, 0.04), (0.94, 0.0)];
            let r_at = |y: f64| -> f64 {
                cone.windows(2).find(|w| y <= w[1].0).map_or(0.0, |w| {
                    let t = ((y - w[0].0) / (w[1].0 - w[0].0)).clamp(0.0, 1.0);
                    w[0].1 + (w[1].1 - w[0].1) * t
                })
            };
            let mut prof = vec![(0.21, 0.0), (0.215, 0.05)];
            prof.extend(cone.iter().map(|&(y, r)| (r, y - 0.06)));
            turn(
                m,
                (Surf::Metal, rgb(84, 90, 102)),
                up(0.06),
                DVec3::Y,
                &prof,
            );
            m.ring(Mat::Plain(iron), up(0.1), DVec3::X, DVec3::Z, 0.212, 0.022);
            let path: Vec<DVec3> = (0..=64)
                .map(|i| {
                    let u = i as f64 / 64.0;
                    let y = 0.19 + 0.66 * u;
                    let r = r_at(y) + 0.004;
                    let a = TAU * 3.0 * u;
                    v(r * a.sin(), y, r * a.cos())
                })
                .collect();
            m.tube(Mat::Chrome, &path, 0.014);
            for k in 0..8 {
                let a = TAU * k as f64 / 8.0;
                ball(
                    m,
                    Mat::Chrome,
                    v(0.214 * a.sin(), 0.115, 0.214 * a.cos()),
                    0.016,
                );
            }
        }
        Trophy::Airship => {
            // The pirate flagship to scale: a red hull with a black
            // band, tail fins, a gondola, on a chrome rod.
            m.tube(Mat::Chrome, &[up(0.06), up(0.47)], 0.012);
            let c = v(0.0, 0.6, 0.0);
            let dark = rgb(34, 30, 32);
            m.blob(
                Mat::Plain(rgb(150, 34, 34)),
                c,
                v(0.265, 0.085, 0.085),
                0.0,
                (1.0, 1.0),
            );
            m.ring(
                Mat::Plain(dark),
                c + DVec3::X * 0.05,
                DVec3::Y,
                DVec3::Z,
                0.081,
                0.012,
            );
            m.ring(
                Mat::Plain(dark),
                c - DVec3::X * 0.09,
                DVec3::Y,
                DVec3::Z,
                0.073,
                0.012,
            );
            m.blob(
                Mat::Plain(dark),
                v(0.02, 0.49, 0.0),
                v(0.09, 0.028, 0.03),
                0.0,
                (0.5, 0.6),
            );
            for z in [-0.02, 0.02] {
                m.tube(Mat::Brass, &[v(-0.03, 0.51, z), v(-0.03, 0.535, z)], 0.004);
                m.tube(Mat::Brass, &[v(0.07, 0.51, z), v(0.07, 0.535, z)], 0.004);
            }
            for k in 0..4 {
                let a = FRAC_PI_2 * k as f64 + PI / 4.0;
                let d = v(0.0, a.cos(), a.sin());
                m.blob_axes(
                    Mat::Plain(dark),
                    c + v(-0.215, 0.0, 0.0) + d * 0.065,
                    [DVec3::X, d, DVec3::X.cross(d)],
                    v(0.05, 0.05, 0.006),
                    (0.5, 0.5),
                );
            }
            // The engines' propellers either side of the gondola.
            for z in [-0.06, 0.06] {
                ball(m, Mat::Chrome, v(-0.02, 0.5, z), 0.016);
                m.ring(
                    Mat::Brass,
                    v(-0.04, 0.5, z),
                    DVec3::Y,
                    DVec3::Z,
                    0.026,
                    0.003,
                );
            }
        }
        Trophy::IronMask => {
            // A legionary's helmet: an iron face with slits for eyes and
            // a red crest, on a post.
            m.lathe(
                Mat::Plain(steel),
                up(0.06),
                &[(0.07, 0.0), (0.035, 0.05), (0.03, 0.2), (0.0, 0.21)],
            );
            let c = up(0.44);
            m.blob(
                Mat::Plain(iron),
                c,
                v(0.125, 0.165, 0.135),
                0.0,
                (0.8, 0.75),
            );
            // The face plate, flatter, a ridge down its middle.
            m.blob(
                Mat::Plain(rgb(84, 88, 96)),
                c + v(0.0, -0.01, 0.085),
                v(0.1, 0.135, 0.06),
                0.0,
                (0.5, 0.6),
            );
            m.tube(
                Mat::Chrome,
                &[c + v(0.0, 0.1, 0.145), c + v(0.0, -0.12, 0.14)],
                0.01,
            );
            for s in [-1.0, 1.0] {
                m.blob(
                    Mat::Glow(rgb(255, 70, 40)),
                    c + v(s * 0.048, 0.03, 0.137),
                    v(0.03, 0.009, 0.012),
                    0.0,
                    (0.5, 0.5),
                );
                // Rivets down the cheeks.
                for y in [-0.08, -0.03, 0.08] {
                    ball(m, Mat::Chrome, c + v(s * 0.092, y, 0.105), 0.009);
                }
            }
            m.ring(
                Mat::Brass,
                c - DVec3::Y * 0.135,
                DVec3::X,
                DVec3::Z,
                0.09,
                0.014,
            );
            // The crest: a red brush front to back.
            m.blob(
                Mat::Plain(red),
                c + v(0.0, 0.2, -0.01),
                v(0.022, 0.07, 0.13),
                0.0,
                (0.6, 0.8),
            );
            m.tube(
                Mat::Brass,
                &[
                    c + v(0.0, 0.15, 0.11),
                    c + v(0.0, 0.165, 0.0),
                    c + v(0.0, 0.15, -0.12),
                ],
                0.012,
            );
        }
        Trophy::RayGun => {
            // A Zorrak ray gun in a brass cradle: a fat turquoise body,
            // three cooling fins, a glowing green emitter.
            for x in [-0.09, 0.08] {
                m.tube(Mat::Brass, &[v(x, 0.06, 0.0), v(x, 0.36, 0.0)], 0.01);
                m.ring(Mat::Brass, v(x, 0.41, 0.0), DVec3::Y, DVec3::Z, 0.05, 0.008);
            }
            let o = v(-0.2, 0.41, 0.0);
            turn(
                m,
                (Surf::Plain, rgb(48, 170, 170)),
                o,
                DVec3::X,
                &[
                    (0.0, 0.0),
                    (0.045, 0.01),
                    (0.07, 0.06),
                    (0.062, 0.16),
                    (0.04, 0.24),
                    (0.028, 0.3),
                    (0.0, 0.3),
                ],
            );
            for (x, r) in [(0.25, 0.06), (0.29, 0.07), (0.33, 0.06)] {
                turn(
                    m,
                    (Surf::Metal, chrome()),
                    o + DVec3::X * x,
                    DVec3::X,
                    &[(0.0, 0.0), (r, 0.0), (r, 0.012), (0.0, 0.012)],
                );
            }
            m.tube(
                Mat::Chrome,
                &[o + DVec3::X * 0.3, o + DVec3::X * 0.4],
                0.016,
            );
            ball(
                m,
                Mat::Glow(rgb(130, 255, 120)),
                o + DVec3::X * 0.425,
                0.034,
            );
            m.ring(
                Mat::Chrome,
                o + DVec3::X * 0.41,
                DVec3::Y,
                DVec3::Z,
                0.03,
                0.006,
            );
            // The grip, raked back, and the trigger guard.
            m.blob_axes(
                Mat::Plain(rgb(40, 40, 46)),
                o + v(0.07, -0.1, 0.0),
                [v(0.94, 0.34, 0.0), v(-0.34, 0.94, 0.0), DVec3::Z],
                v(0.03, 0.075, 0.022),
                (0.5, 0.5),
            );
            m.ring(
                Mat::Chrome,
                o + v(0.135, -0.065, 0.0),
                DVec3::X,
                DVec3::Y,
                0.03,
                0.005,
            );
            // A fin on its back, and a dial.
            m.blob(
                Mat::Plain(red),
                o + v(0.09, 0.085, 0.0),
                v(0.06, 0.03, 0.006),
                0.0,
                (0.6, 0.6),
            );
            turn(
                m,
                (Surf::Glow, rgb(130, 255, 120)),
                o + v(0.1, 0.0, 0.058),
                DVec3::Z,
                &[(0.0, 0.0), (0.02, 0.0), (0.02, 0.008), (0.0, 0.008)],
            );
        }
        Trophy::CityKey => {
            // The key to the city, a hand long, upright on a red cushion.
            m.blob(
                Mat::Plain(rgb(170, 30, 44)),
                up(0.14),
                v(0.2, 0.07, 0.16),
                0.0,
                (0.45, 0.6),
            );
            for (x, z) in [(-0.19, -0.15), (0.19, -0.15), (-0.19, 0.15), (0.19, 0.15)] {
                ball(m, Mat::Brass, v(x, 0.14, z), 0.022);
            }
            let g = (Surf::Metal, rgb(236, 188, 64));
            turn(
                m,
                g,
                up(0.2),
                DVec3::Y,
                &[
                    (0.03, 0.0),
                    (0.018, 0.03),
                    (0.018, 0.42),
                    (0.03, 0.45),
                    (0.018, 0.48),
                    (0.0, 0.48),
                ],
            );
            // The bow: a ring with a star in it.
            let c = up(0.79);
            m.ring(Mat::Brass, c, DVec3::X, DVec3::Y, 0.105, 0.02);
            star(m, g, c, 0.075, 0.012);
            // The bit: two wards.
            m.block(Mat::Brass, v(0.012, 0.27, -0.012), v(0.1, 0.33, 0.012));
            m.block(Mat::Brass, v(0.012, 0.37, -0.012), v(0.075, 0.41, 0.012));
            m.ring(Mat::Chrome, up(0.56), DVec3::X, DVec3::Z, 0.02, 0.008);
        }
        Trophy::Radio => {
            // The set they taunted over: a bakelite cabinet with an amber
            // dial, two knobs, a whip aerial and a microphone.
            let bakelite = rgb(72, 40, 30);
            m.blob(
                Mat::Plain(bakelite),
                v(-0.03, 0.2, 0.0),
                v(0.19, 0.135, 0.11),
                0.0,
                (0.3, 0.3),
            );
            turn(
                m,
                (Surf::Glow, rgb(255, 190, 90)),
                v(-0.1, 0.24, 0.1),
                DVec3::Z,
                &[(0.0, 0.0), (0.06, 0.0), (0.055, 0.02), (0.0, 0.026)],
            );
            m.ring(
                Mat::Brass,
                v(-0.1, 0.24, 0.112),
                DVec3::X,
                DVec3::Y,
                0.062,
                0.007,
            );
            // The speaker: brass bars over cloth.
            m.block(
                Mat::Plain(rgb(190, 160, 110)),
                v(-0.01, 0.16, 0.08),
                v(0.13, 0.31, 0.123),
            );
            for k in 0..4 {
                let y = 0.185 + 0.033 * k as f64;
                m.tube(Mat::Brass, &[v(-0.005, y, 0.13), v(0.125, y, 0.13)], 0.006);
            }
            for x in [-0.14, -0.06] {
                turn(
                    m,
                    (Surf::Plain, rgb(226, 214, 186)),
                    v(x, 0.12, 0.1),
                    DVec3::Z,
                    &[(0.0, 0.0), (0.022, 0.0), (0.018, 0.03), (0.0, 0.032)],
                );
            }
            m.tube(
                Mat::Chrome,
                &[
                    v(0.1, 0.33, -0.05),
                    v(0.12, 0.62, -0.05),
                    v(0.13, 0.92, -0.05),
                ],
                0.005,
            );
            ball(m, Mat::Plain(red), v(0.13, 0.93, -0.05), 0.014);
            // The microphone on its little stand, in front.
            m.lathe(
                Mat::Chrome,
                v(0.17, 0.06, 0.13),
                &[(0.04, 0.0), (0.01, 0.02), (0.008, 0.2), (0.0, 0.2)],
            );
            m.blob(
                Mat::Chrome,
                v(0.17, 0.3, 0.13),
                v(0.032, 0.045, 0.032),
                0.0,
                (1.0, 0.8),
            );
            m.ring(
                Mat::Brass,
                v(0.17, 0.3, 0.13),
                DVec3::X,
                DVec3::Z,
                0.033,
                0.006,
            );
        }
        Trophy::StormRod => {
            // The storm projector: a brass rod wound with copper, a glass
            // ball with lightning in it on top.
            let copper = rgb(204, 120, 70);
            let storm = rgb(150, 200, 255);
            m.lathe(
                Mat::Plain(rgb(40, 40, 48)),
                up(0.06),
                &[
                    (0.09, 0.0),
                    (0.085, 0.04),
                    (0.035, 0.08),
                    (0.03, 0.26),
                    (0.0, 0.26),
                ],
            );
            for y in [0.17, 0.2, 0.23, 0.26] {
                m.ring(
                    Mat::Plain(rgb(96, 60, 40)),
                    up(y),
                    DVec3::X,
                    DVec3::Z,
                    0.031,
                    0.009,
                );
            }
            m.lathe(
                Mat::Brass,
                up(0.3),
                &[
                    (0.04, 0.0),
                    (0.022, 0.03),
                    (0.02, 0.4),
                    (0.045, 0.44),
                    (0.0, 0.45),
                ],
            );
            let coil: Vec<DVec3> = (0..=72)
                .map(|i| {
                    let u = i as f64 / 72.0;
                    let a = TAU * 9.0 * u;
                    v(0.03 * a.sin(), 0.36 + 0.3 * u, 0.03 * a.cos())
                })
                .collect();
            m.tube(Mat::Plain(copper), &coil, 0.008);
            for (y, r) in [(0.4, 0.07), (0.52, 0.085), (0.64, 0.07)] {
                turn(
                    m,
                    (Surf::Metal, chrome()),
                    up(y),
                    DVec3::Y,
                    &[(0.0, 0.0), (r, 0.004), (r, 0.012), (0.0, 0.016)],
                );
            }
            ball(m, Mat::Glow(storm), up(0.83), 0.045);
            m.blob(
                Mat::Glass(rgb(200, 226, 255)),
                up(0.83),
                DVec3::splat(0.095),
                0.0,
                (1.0, 1.0),
            );
            for s in [-1.0, 1.0] {
                m.tube(
                    Mat::Chrome,
                    &[
                        v(s * 0.04, 0.73, 0.0),
                        v(s * 0.1, 0.78, 0.0),
                        v(s * 0.115, 0.86, 0.0),
                    ],
                    0.006,
                );
                ball(m, Mat::Chrome, v(s * 0.115, 0.87, 0.0), 0.014);
            }
        }
        Trophy::LeapBoots => {
            // A pair of leap boots: red, chrome-toed, a spring under each
            // heel and a little rocket behind.
            for s in [-1.0, 1.0] {
                let mut boot = m.sub(v(s * 0.105, 0.06, 0.0), s * 0.22);
                let x = boot.d(DVec3::X);
                // The spring and the sole.
                for k in 0..3 {
                    boot.ring(
                        Mat::Chrome,
                        v(0.0, 0.02 + 0.026 * k as f64, -0.05),
                        DVec3::X,
                        DVec3::Z,
                        0.03,
                        0.007,
                    );
                }
                boot.blob(
                    Mat::Chrome,
                    v(0.0, 0.03, 0.065),
                    v(0.05, 0.03, 0.05),
                    0.0,
                    (0.7, 0.6),
                );
                boot.blob(
                    Mat::Plain(rgb(30, 30, 34)),
                    v(0.0, 0.1, 0.01),
                    v(0.058, 0.018, 0.125),
                    0.0,
                    (0.6, 0.5),
                );
                // The foot and the shaft.
                boot.blob(
                    Mat::Plain(red),
                    v(0.0, 0.155, 0.025),
                    v(0.054, 0.05, 0.11),
                    0.0,
                    (0.7, 0.7),
                );
                boot.blob(
                    Mat::Chrome,
                    v(0.0, 0.14, 0.115),
                    v(0.045, 0.036, 0.035),
                    0.0,
                    (0.8, 0.8),
                );
                boot.lathe(
                    Mat::Plain(red),
                    v(0.0, 0.15, -0.045),
                    &[
                        (0.052, 0.0),
                        (0.05, 0.2),
                        (0.062, 0.3),
                        (0.066, 0.33),
                        (0.05, 0.335),
                    ],
                );
                boot.ring(
                    Mat::Brass,
                    v(0.0, 0.485, -0.045),
                    DVec3::X,
                    DVec3::Z,
                    0.064,
                    0.009,
                );
                boot.blob(
                    Mat::Plain(rgb(24, 22, 24)),
                    v(0.0, 0.47, -0.045),
                    v(0.046, 0.01, 0.046),
                    0.0,
                    (1.0, 1.0),
                );
                for y in [0.25, 0.33] {
                    boot.ring(
                        Mat::Brass,
                        v(0.0, y, -0.045),
                        DVec3::X,
                        DVec3::Z,
                        0.052,
                        0.006,
                    );
                }
                // The rocket on the heel.
                turn(
                    &mut boot,
                    (Surf::Metal, chrome()),
                    v(0.0, 0.2, -0.115),
                    DVec3::Y,
                    &[
                        (0.0, -0.0),
                        (0.02, -0.0),
                        (0.026, 0.05),
                        (0.024, 0.13),
                        (0.0, 0.17),
                    ],
                );
                turn(
                    &mut boot,
                    (Surf::Glow, rgb(255, 170, 60)),
                    v(0.0, 0.17, -0.115),
                    DVec3::Y,
                    &[(0.0, 0.0), (0.014, 0.012), (0.018, 0.035)],
                );
                for f in [-1.0, 1.0] {
                    boot.blob_axes(
                        Mat::Plain(red),
                        v(f * 0.03, 0.235, -0.115),
                        [DVec3::X, DVec3::Y, DVec3::Z],
                        v(0.016, 0.04, 0.004),
                        (0.6, 0.6),
                    );
                }
                let _ = x;
            }
        }
        Trophy::Mask => {
            // What is left of them: a plaster head in their domino mask
            // and their hat.
            let plaster = rgb(232, 226, 214);
            let felt = rgb(52, 50, 58);
            m.lathe(
                Mat::Plain(plaster),
                up(0.06),
                &[
                    (0.13, 0.0),
                    (0.12, 0.05),
                    (0.05, 0.1),
                    (0.042, 0.2),
                    (0.0, 0.2),
                ],
            );
            let c = up(0.4);
            m.blob(
                Mat::Plain(plaster),
                c,
                v(0.1, 0.135, 0.115),
                0.0,
                (0.9, 0.85),
            );
            m.blob(
                Mat::Plain(plaster),
                c + v(0.0, -0.01, 0.11),
                v(0.018, 0.035, 0.022),
                0.0,
                (0.9, 0.9),
            );
            // The mask: a black band with two slanted eyes.
            m.blob(
                Mat::Plain(rgb(18, 18, 22)),
                c + v(0.0, 0.035, 0.06),
                v(0.103, 0.034, 0.064),
                0.0,
                (0.75, 0.6),
            );
            for s in [-1.0, 1.0] {
                m.blob_axes(
                    Mat::Plain(plaster),
                    c + v(s * 0.045, 0.038, 0.118),
                    [v(0.95, s * 0.3, 0.0), v(-s * 0.3, 0.95, 0.0), DVec3::Z],
                    v(0.026, 0.011, 0.01),
                    (0.8, 0.8),
                );
            }
            // The hat, tilted: brim, pinched crown, a band in their gang's red.
            let tilt = v(0.12, 0.99, -0.06).normalize();
            let o = c + v(0.0, 0.085, 0.0);
            turn(
                m,
                (Surf::Plain, felt),
                o,
                tilt,
                &[
                    (0.0, 0.0),
                    (0.12, 0.0),
                    (0.2, -0.012),
                    (0.205, 0.0),
                    (0.12, 0.016),
                    (0.0, 0.016),
                ],
            );
            turn(
                m,
                (Surf::Plain, felt),
                o + tilt * 0.01,
                tilt,
                &[
                    (0.112, 0.0),
                    (0.104, 0.1),
                    (0.085, 0.125),
                    (0.05, 0.112),
                    (0.0, 0.105),
                ],
            );
            let (e1, e2) = {
                let e1 = tilt.cross(DVec3::Z).normalize();
                (e1, tilt.cross(e1))
            };
            m.ring(Mat::Plain(red), o + tilt * 0.033, e1, e2, 0.111, 0.012);
        }
    }
}

/// Every trophy in a row, half a metre apart, for the showroom.
pub fn all_trophies(seg: usize) -> Mesh {
    let mut out = Mesh::new();
    for (k, t) in Trophy::ALL.iter().enumerate() {
        let tier = [Tier::Bronze, Tier::Silver, Tier::Gold][k % 3];
        let x = (k % 8) as f32 * 0.62 - 2.17;
        let z = if k < 8 { 0.0 } else { -0.8 };
        let _ = out.append_translated(&trophy(*t, tier, seg), Vec3::new(x, 0.0, z));
    }
    out
}

/// The base with every bell filled, in one mesh, for the showroom and the
/// checks: the building's parts without their textures.
pub fn furnished() -> Mesh {
    let mut b = MeshBuilder::new();
    base(&mut b, true);
    for (k, t) in Trophy::ALL.iter().enumerate() {
        let p = slot(k);
        let face = if k < WALL_SLOTS { -p } else { p };
        let mut m = Maker::new(
            &mut b,
            DVec3::new(p.x, PLINTH_H + PAD, p.y),
            DVec3::new(face.x, 0.0, face.y),
            24,
            Wear::Fresh,
        );
        trophy_into(&mut m, *t, Tier::Gold);
    }
    b.finish()
}

/// Where trophy `slot` stands and the way it faces (degrees), in the
/// base's own frame.
pub fn trophy_place(slot_k: usize) -> (DVec3, f64) {
    let p: DVec2 = slot(slot_k);
    let face = if slot_k < WALL_SLOTS { -p } else { p };
    (
        DVec3::new(p.x, PLINTH_H + PAD, p.y),
        face.x.atan2(face.y).to_degrees(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_trophy_fits_under_its_bell() {
        let mut wrong = Vec::new();
        for t in Trophy::ALL {
            let mesh = trophy(t, Tier::Bronze, 24);
            let n = mesh.face_count();
            if !(250..20_000).contains(&n) {
                wrong.push(format!("{t:?} has {n} faces"));
            }
            let (lo, hi) = mesh.bounds().expect("a size");
            if lo.y < -1e-4 {
                wrong.push(format!("{t:?} sinks into the velvet: {}", lo.y));
            }
            if hi.y as f64 >= TROPHY_H {
                wrong.push(format!("{t:?} is {} tall: the bell is in the way", hi.y));
            }
            let r = lo.x.abs().max(hi.x.abs()).max(lo.z.abs()).max(hi.z.abs());
            if r as f64 > TROPHY_R + 0.001 {
                wrong.push(format!("{t:?} is {r} wide ({lo} to {hi})"));
            }
            // The far model is the same thing with fewer sides.
            assert!(trophy(t, Tier::Gold, 8).face_count() < n);
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// No two differently coloured faces fight: in the base near and far,
    /// in the base with every bell filled, and in each trophy.
    #[test]
    #[ignore = "on demand (looks): scripts/check.sh --on-demand"]
    fn the_base_and_its_trophies_have_no_z_fighting() {
        use crate::zfight::{city_options, ZFightCheck};
        let mut meshes = vec![("the base with its trophies".to_string(), furnished())];
        let mut far = MeshBuilder::new();
        base(&mut far, false);
        meshes.push(("the far base".to_string(), far.finish()));
        for t in Trophy::ALL {
            meshes.push((format!("{t:?}"), trophy(t, Tier::Silver, 24)));
        }
        let mut bad = Vec::new();
        for (name, mesh) in &meshes {
            let report = ZFightCheck::new()
                .options(city_options())
                .with(name.clone(), mesh)
                .run();
            if !report.is_clean() {
                bad.push(format!("{name}: {}", report.summary(6)));
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    #[test]
    fn the_base_has_a_near_and_a_far_model() {
        let mut near = MeshBuilder::new();
        base(&mut near, true);
        let mut far = MeshBuilder::new();
        base(&mut far, false);
        assert!(near.face_count() > 6000);
        assert!(far.face_count() > 200 && far.face_count() < near.face_count() / 8);
    }
}
