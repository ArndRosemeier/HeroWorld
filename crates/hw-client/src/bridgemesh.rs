//! The town's bridges over the water: the slab's edge and underside, the
//! piers, and a streamlined parapet (concrete posts with stepped caps, a
//! low concrete wall, three painted rails and a broad handrail). Where
//! everything stands comes from [`hw_gen::urban::bridges`], which collision
//! reads too.

use crate::buildingmesh::Detail;
use crate::citymesh::{MeshBuilder, Surf};
use engine::color::{rgb, Color};
use engine::texgen::FacadeLayer;
use glam::{DVec2, DVec3};
use hw_gen::urban::bridges::{
    Bay, BridgeParts, Slab, DECK_OUT, DECK_THICK, PARAPET_HALF, PARAPET_HIGH, PARAPET_OUT,
    PIER_HALF,
};

fn concrete() -> Color {
    rgb(206, 198, 182)
}
fn dark() -> Color {
    rgb(150, 144, 134)
}
fn paint() -> Color {
    rgb(58, 138, 136)
}

/// Draws the bridge parts of one cell.
pub fn draw(b: &mut MeshBuilder, parts: &BridgeParts, detail: Detail) {
    let (tex, surf) = (b.tex, b.surf);
    b.surf = Surf::Plain;
    b.tex = Some(FacadeLayer::Concrete.into());
    for s in &parts.slabs {
        slab(b, s, &parts.bays);
    }
    for (k, bay) in parts.bays.iter().enumerate() {
        // The next bay's own first post closes this one.
        let last = !parts
            .bays
            .iter()
            .skip(k + 1)
            .take(4)
            .any(|o| o.a.distance(bay.b) < 0.05);
        draw_bay(b, bay, detail, last);
    }
    (b.tex, b.surf) = (tex, surf);
}

fn up(p: DVec2, y: f64) -> DVec3 {
    DVec3::new(p.x, y, p.y)
}

fn slab(b: &mut MeshBuilder, s: &Slab, bays: &[Bay]) {
    let under = s.deck - DECK_THICK;
    let at = |e: (DVec2, DVec2), o: f64, y: f64| up(e.0 + e.1 * o, y);
    let edge = s.half - DECK_OUT;
    b.quad(
        [
            at(s.a, -s.half, under),
            at(s.b, -s.half, under),
            at(s.b, s.half, under),
            at(s.a, s.half, under),
        ],
        -DVec3::Y,
        dark(),
    );
    for side in [-1.0, 1.0] {
        let foot = s.a.0 + s.a.1 * side * (edge + PARAPET_OUT);
        let bay = bays.iter().find(|y| y.a.distance(foot) < 0.01);
        let out = up((s.a.1 + s.b.1) * side, 0.0);
        // The edge carries the parapet on a lip beside the pavement; with
        // another road there the slab ends under the pavement.
        let (o, top) = match bay {
            Some(y) => (side * s.half, y.deck),
            None => (side * edge, s.deck),
        };
        b.quad(
            [
                at(s.a, o, under),
                at(s.b, o, under),
                at(s.b, o, top),
                at(s.a, o, top),
            ],
            out,
            concrete(),
        );
        if bay.is_some() {
            let i = side * edge;
            b.quad(
                [
                    at(s.a, i, top),
                    at(s.b, i, top),
                    at(s.b, o, top),
                    at(s.a, o, top),
                ],
                DVec3::Y,
                concrete(),
            );
        }
    }
    if let Some(foot) = s.pier {
        let across = up(s.a.1.normalize_or_zero(), 0.0);
        let top = under;
        let half = s.half - 0.5;
        b.oriented_box(
            up(s.a.0, (foot + top) * 0.5),
            across,
            DVec3::new(half, (top - foot) * 0.5, PIER_HALF),
            concrete(),
        );
    }
}

fn draw_bay(b: &mut MeshBuilder, bay: &Bay, detail: Detail, last: bool) {
    let d = (bay.b - bay.a).normalize_or_zero();
    let len = bay.a.distance(bay.b);
    let u = up(d, 0.0);
    let mid = (bay.a + bay.b) * 0.5;
    let y = bay.deck;
    // The low wall, from inside the slab's lip up.
    b.oriented_box(
        up(mid, y + 0.1),
        u,
        DVec3::new(len * 0.5, 0.14, PARAPET_HALF * 0.75),
        concrete(),
    );
    let ends = if last { 2 } else { 1 };
    for p in [bay.a, bay.b].into_iter().take(ends) {
        let mut block = |half: f64, y0: f64, y1: f64| {
            b.oriented_box(
                up(p, (y0 + y1) * 0.5),
                u,
                DVec3::new(half, (y1 - y0) * 0.5, half + 0.02),
                concrete(),
            );
        };
        block(0.17, y - 0.3, y + PARAPET_HIGH - 0.02);
        if detail == Detail::Near {
            block(0.215, y - 0.28, y + 0.3);
            block(0.215, y + PARAPET_HIGH - 0.06, y + PARAPET_HIGH + 0.03);
            block(0.12, y + PARAPET_HIGH, y + PARAPET_HIGH + 0.09);
        }
    }
    if detail == Detail::Near {
        let surf = b.surf;
        b.surf = Surf::Metal;
        for h in [0.42, 0.6, 0.78] {
            crate::undergroundview::tube(b, up(bay.a, y + h), up(bay.b, y + h), 0.03, paint());
        }
        b.surf = surf;
        rounded(b, bay, y + 0.94);
    } else {
        // From afar the rails merge into one band and the handrail.
        b.tex = None;
        for (h, half) in [(0.6, 0.12), (0.97, 0.07)] {
            b.oriented_box(
                up(mid, y + h),
                u,
                DVec3::new(len * 0.5, half, PARAPET_HALF * 0.5),
                paint(),
            );
        }
        b.tex = Some(FacadeLayer::Concrete.into());
    }
}

/// The handrail: broad and rounded, running into the posts.
fn rounded(b: &mut MeshBuilder, bay: &Bay, y: f64) {
    const SIDES: usize = 16;
    let side = (bay.b - bay.a).normalize_or_zero().perp();
    let ring = |p: DVec2| -> Vec<DVec3> {
        (0..SIDES)
            .map(|k| {
                let a = std::f64::consts::TAU * k as f64 / SIDES as f64;
                let c = up(p + side * (a.cos() * 0.12), y);
                c + DVec3::Y * a.sin() * 0.06
            })
            .collect()
    };
    let rows = [ring(bay.a), ring(bay.b)];
    // Outward normals whichever way round the ring runs.
    let n = (rows[1][0] - rows[0][0]).cross(rows[0][1] - rows[0][0]);
    let out = n.dot(rows[0][0] - up(bay.a, y)) > 0.0;
    b.grid(&rows, true, out, |_, _| Some((Surf::Metal, paint())));
}
