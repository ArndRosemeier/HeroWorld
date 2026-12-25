//! Power combos on the screen (the rules are `hw_sim::combos`): an icon
//! for each element, the mark over a villain an element clings to (bigger
//! and ringed in gold when our hero's blow would set a combo off), the
//! chain of powers by the tray, the comic burst that names a combo when it
//! goes off, and the list of combos in the powers window.

use crate::fightview::{element_bytes, element_ui_colour};
use crate::uikit;
use engine::ui::egui::{self, pos2, vec2, Align2, Color32, Pos2, Rect, Shape, Stroke};
use hw_sim::combos::{Combo, CHAIN_POWERS};
use hw_sim::powers::Element;

/// An element's darker colour (the edge of its effects).
fn edge(e: Element) -> Color32 {
    let (_, b) = element_bytes(e);
    Color32::from_rgb(b[0], b[1], b[2])
}

/// An element as an icon: its sign in cream on a disc of its colour
/// (a flame, a snowflake, a pulse, a crescent, a bolt, a spiral).
pub fn element_icon(painter: &egui::Painter, c: Pos2, r: f32, e: Element) {
    let disc = uikit::mix(edge(e), uikit::DEEP, 0.25);
    painter.circle_filled(c + vec2(1.0, 1.5), r, Color32::from_black_alpha(130));
    painter.circle_filled(c, r, disc);
    painter.circle_stroke(c, r, Stroke::new((r * 0.16).max(1.0), element_ui_colour(e)));
    let ink = uikit::CREAM;
    let s = r * 0.62;
    let line = Stroke::new((r * 0.2).max(1.2), ink);
    match e {
        Element::None => {}
        Element::Fire => {
            // A flame: a drop with its tip up and a little to one side.
            painter.circle_filled(c + vec2(0.0, s * 0.3), s * 0.62, ink);
            painter.add(Shape::convex_polygon(
                vec![
                    c + vec2(-s * 0.6, s * 0.2),
                    c + vec2(s * 0.15, -s * 1.05),
                    c + vec2(s * 0.6, s * 0.2),
                ],
                ink,
                Stroke::NONE,
            ));
            painter.circle_filled(c + vec2(0.0, s * 0.45), s * 0.26, disc);
        }
        Element::Frost => {
            // A snowflake: three bars through the middle.
            for k in 0..3 {
                let a = k as f32 * std::f32::consts::FRAC_PI_3 + std::f32::consts::FRAC_PI_2;
                let d = vec2(a.cos(), a.sin()) * s;
                painter.line_segment([c - d, c + d], line);
            }
        }
        Element::Energy => {
            // A pulse: a core in a ring.
            painter.circle_filled(c, s * 0.36, ink);
            painter.circle_stroke(c, s * 0.82, line);
        }
        Element::Necrotic => {
            // A waning moon.
            painter.circle_filled(c, s * 0.85, ink);
            painter.circle_filled(c + vec2(s * 0.42, -s * 0.2), s * 0.72, disc);
        }
        Element::Lightning => crate::googie::bolt_sign(painter, c, s, ink),
        Element::Psychic => {
            // A spiral, one and three quarter turns out from the middle.
            let pts: Vec<Pos2> = (0..=22)
                .map(|k| {
                    let t = k as f32 / 22.0;
                    let a = t * std::f32::consts::TAU * 1.75;
                    c + vec2(a.cos(), a.sin()) * (s * (0.12 + 0.88 * t))
                })
                .collect();
            painter.add(Shape::line(pts, line));
        }
    }
}

/// The mark over a villain `clings` clings to, its foot at `at`: the
/// element's icon, and for a hero of another element (`mine`) a gold ring
/// beating round it, for their blow sets the combo off.
pub fn mark(painter: &egui::Painter, at: Pos2, clings: Element, mine: Element, now: f32) {
    if clings == Element::None {
        return;
    }
    let ready = Combo::of(clings, mine).is_some();
    let r = if ready { 9.0 } else { 6.5 };
    let c = at - vec2(0.0, r + 3.0);
    if ready {
        let beat = 0.5 + 0.5 * (now * 7.0).sin();
        painter.circle_stroke(
            c,
            r + 2.5 + beat * 2.5,
            Stroke::new(2.0_f32, uikit::GOLD.gamma_multiply(0.55 + 0.45 * beat)),
        );
    }
    element_icon(painter, c, r, clings);
}

/// Under the target frame `frame`: what clings to the target, and the
/// combo our hero's blow would set off there.
pub fn target_line(
    painter: &egui::Painter,
    ctx: &egui::Context,
    frame: Rect,
    clings: Element,
    mine: Element,
) {
    if clings == Element::None {
        return;
    }
    let c = pos2(frame.left() + 26.0, frame.bottom() + 24.0);
    element_icon(painter, c, 9.0, clings);
    let (text, col) = match Combo::of(clings, mine) {
        Some(combo) => (
            format!("{} clings: hit for {}!", clings.name(), combo.name()),
            uikit::GOLD_LIGHT,
        ),
        None => (format!("{} clings", clings.name()), uikit::DIM),
    };
    uikit::shadow_text(
        painter,
        c + vec2(15.0, 0.0),
        Align2::LEFT_CENTER,
        &text,
        uikit::ui_font(ctx, 14.0),
        col,
    );
}

/// A hero's chain by the tray, its left end at `at`: a link for each
/// different power landed (`links` of them) and the hero's element at the
/// end, beating once the next different power surges.
pub fn chain(painter: &egui::Painter, at: Pos2, links: u8, mine: Element, now: f32) {
    if Combo::surge(mine).is_none() {
        return;
    }
    let need = CHAIN_POWERS as u8 - 1;
    let col = element_ui_colour(mine);
    let step = 15.0;
    for k in 0..need {
        let c = at + vec2(step * k as f32, 0.0);
        let lit = k < links;
        let r = 5.0;
        let diamond = vec![
            c + vec2(0.0, -r),
            c + vec2(r, 0.0),
            c + vec2(0.0, r),
            c + vec2(-r, 0.0),
        ];
        painter.add(Shape::convex_polygon(
            diamond,
            if lit {
                col
            } else {
                Color32::from_black_alpha(150)
            },
            Stroke::new(1.2_f32, if lit { uikit::CREAM } else { uikit::DIM }),
        ));
    }
    let c = at + vec2(step * need as f32 + 4.0, 0.0);
    let full = links >= need;
    if full {
        let beat = 0.5 + 0.5 * (now * 7.0).sin();
        painter.circle_stroke(
            c,
            10.5 + beat * 2.0,
            Stroke::new(2.0_f32, uikit::GOLD.gamma_multiply(0.5 + 0.5 * beat)),
        );
        element_icon(painter, c, 8.5, mine);
    } else {
        painter.circle_filled(c, 7.0, Color32::from_black_alpha(150));
        painter.circle_stroke(c, 7.0, Stroke::new(1.2_f32, uikit::DIM));
    }
}

/// Seconds a combo's name stays on the screen.
pub const CALL_SECONDS: f32 = 1.7;

/// A combo's name as a comic burst at `at`, `age` seconds after it went
/// off: a spiky star in its two elements' colours that pops out, holds
/// and fades.
pub fn call(painter: &egui::Painter, ctx: &egui::Context, at: Pos2, combo: Combo, age: f32) {
    let (a, b) = combo.elements();
    let fade = (1.0 - ((age - (CALL_SECONDS - 0.4)) / 0.4).clamp(0.0, 1.0)).powi(2);
    // Out past its size and back, like every comic word.
    let x = (age / 0.18).clamp(0.0, 1.0);
    let pop = 1.0 + 0.35 * (1.0 - x) - 0.6 * (1.0 - x).powi(3);
    let name = format!("{}!", combo.name().to_uppercase());
    let size = 30.0 * pop;
    let w = (name.len() as f32 * size * 0.36).max(90.0);
    let h = size * 1.25;
    let spikes = 14;
    let ring = |grow: f32| -> Vec<Pos2> {
        (0..spikes * 2)
            .map(|k| {
                let ang = k as f32 / (spikes * 2) as f32 * std::f32::consts::TAU + 0.2;
                // Every other point is a spike; their lengths differ a
                // little, the same for the same combo.
                let jag = 1.0 + 0.18 * ((k * 7 + combo.code() as usize * 3) % 5) as f32 / 4.0;
                let out = if k % 2 == 0 { 1.42 * jag } else { 1.0 };
                at + vec2(ang.cos() * w * 0.62, ang.sin() * h * 0.82) * out * grow
            })
            .collect()
    };
    let star = |pts: Vec<Pos2>, col: Color32| {
        let mut mesh = egui::Mesh::default();
        mesh.colored_vertex(at, col);
        for p in &pts {
            mesh.colored_vertex(*p, col);
        }
        let n = pts.len() as u32;
        for k in 0..n {
            mesh.add_triangle(0, 1 + k, 1 + (k + 1) % n);
        }
        painter.add(Shape::mesh(mesh));
    };
    star(
        ring(1.12).into_iter().map(|p| p + vec2(3.0, 4.0)).collect(),
        Color32::from_black_alpha((150.0 * fade) as u8),
    );
    star(ring(1.12), uikit::DEEP.gamma_multiply(fade));
    star(ring(1.0), edge(b).gamma_multiply(fade));
    star(
        ring(0.8),
        uikit::mix(edge(a), element_ui_colour(a), 0.5).gamma_multiply(fade),
    );
    uikit::shout(
        painter,
        ctx,
        at,
        &name,
        size,
        uikit::CREAM.gamma_multiply(fade),
    );
}

/// The combos of a hero of element `mine`, for the powers window: their
/// surge, and the reaction with each other element.
pub fn list(ui: &mut egui::Ui, mine: Element) {
    let Some(surge) = Combo::surge(mine) else {
        return;
    };
    let row = |ui: &mut egui::Ui, with: Option<Element>, combo: Combo| {
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(44.0, 20.0), egui::Sense::hover());
            let p = ui.painter();
            element_icon(p, r.left_center() + vec2(10.0, 0.0), 9.0, mine);
            if let Some(w) = with {
                element_icon(p, r.left_center() + vec2(32.0, 0.0), 9.0, w);
            }
            ui.label(
                egui::RichText::new(combo.name())
                    .strong()
                    .color(element_ui_colour(with.unwrap_or(mine))),
            );
            ui.label(
                egui::RichText::new(match with {
                    Some(w) => format!("with a hero of {}: {}", w.name(), combo.blurb()),
                    None => format!("your third different power in a row: {}", combo.blurb()),
                })
                .color(Color32::from_gray(200)),
            );
        });
    };
    ui.label(
        egui::RichText::new(
            "Alone: land three different powers without a pause and the third surges. \
             In a team: your element clings to every villain you hit, and a hero of another \
             element sets it off (as you do theirs).",
        )
        .size(13.0)
        .color(Color32::from_gray(200)),
    );
    row(ui, None, surge);
    for other in Element::ALL {
        if let Some(c) = Combo::of(mine, other) {
            row(ui, Some(other), c);
        }
    }
}
