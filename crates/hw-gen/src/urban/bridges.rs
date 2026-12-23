//! What makes a road over the water a bridge: a parapet along each open
//! edge and piers under the deck. Pure numbers, worked out from the roads:
//! the client draws them and collision makes them solid from the same
//! lists, so nobody walks through a railing or drives off the side.

use super::footprint::Footprint;
use super::surface::within_strip;
use super::world::{TownWorld, WorldRoad, DECK, ROAD_LIFT, WATER_LEVEL};
use glam::DVec2;

/// Height of the parapet over the deck (m).
pub const PARAPET_HIGH: f64 = 1.1;
/// Half its thickness (m).
pub const PARAPET_HALF: f64 = 0.16;
/// Its middle stands this far outside the pavement's edge (m), so people
/// on the pavement keep the room they had.
pub const PARAPET_OUT: f64 = 0.22;
/// The deck's edge reaches this far past the pavement (m).
pub const DECK_OUT: f64 = 0.46;
/// The deck is this thick (m).
pub const DECK_THICK: f64 = 0.6;
/// How many steps on a bridge's shore end looks for its water.
const REACH_STEPS: usize = 12;
/// Every so many steps of the road a pier stands under the deck.
const PIER_STEPS: usize = 5;
/// Half the thickness of a pier along the road (m).
pub const PIER_HALF: f64 = 0.55;

/// One bay of a parapet, post to post.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bay {
    /// The middle of the parapet at both ends.
    pub a: DVec2,
    pub b: DVec2,
    /// Away from the road.
    pub out: DVec2,
    /// Height of the deck under it.
    pub deck: f64,
}

impl Bay {
    pub fn footprint(&self) -> Footprint {
        let d = (self.b - self.a).normalize_or_zero();
        Footprint::Box {
            at: (self.a + self.b) * 0.5,
            dir: d,
            half: DVec2::new(PARAPET_HALF, self.a.distance(self.b) * 0.5 + PARAPET_HALF),
            y0: self.deck - DECK_THICK,
            y1: self.deck + PARAPET_HIGH,
        }
    }
}

/// A stretch of deck, one step of the road, with the piece of slab under it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slab {
    /// Centre line ends and their sideways directions (as
    /// [`WorldRoad::strip_points`] gives them).
    pub a: (DVec2, DVec2),
    pub b: (DVec2, DVec2),
    /// Half the deck's width, pavements and edges included.
    pub half: f64,
    pub deck: f64,
    /// Whether a pier stands under its first end, down to this height.
    pub pier: Option<f64>,
}

impl Slab {
    /// The pier's footprint, a wall across under the deck.
    pub fn pier_footprint(&self) -> Option<Footprint> {
        let foot = self.pier?;
        Some(Footprint::Box {
            at: self.a.0,
            dir: self.a.1.perp().normalize_or_zero(),
            half: DVec2::new(self.half - 0.5, PIER_HALF),
            y0: foot,
            y1: self.deck - DECK_THICK,
        })
    }
}

/// The parapets and decks of one stretch of land.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BridgeParts {
    pub bays: Vec<Bay>,
    pub slabs: Vec<Slab>,
}

impl BridgeParts {
    /// Everything solid that the bridges' decks do not cover already.
    pub fn footprints(&self) -> Vec<Footprint> {
        let mut out: Vec<Footprint> = self.bays.iter().map(Bay::footprint).collect();
        out.extend(self.slabs.iter().filter_map(Slab::pier_footprint));
        out
    }
}

/// The longest stretch of `a`..`b` on which `clear` holds, to a few
/// centimetres; all of it, unchanged, where nothing is in the way.
fn clear_part(a: DVec2, b: DVec2, clear: &impl Fn(DVec2) -> bool) -> Option<(DVec2, DVec2)> {
    const PARTS: usize = 8;
    let at = |t: f64| a.lerp(b, t);
    let ok: Vec<bool> = (0..=PARTS)
        .map(|i| clear(at(i as f64 / PARTS as f64)))
        .collect();
    if ok.iter().all(|&c| c) {
        return Some((a, b));
    }
    // The longest run of clear points.
    let mut best: Option<(usize, usize)> = None;
    let mut from = None;
    for (i, &c) in ok.iter().enumerate() {
        if !c {
            from = None;
            continue;
        }
        let f = *from.get_or_insert(i);
        if best.is_none_or(|(p, q)| i - f > q - p) {
            best = Some((f, i));
        }
    }
    let (p, q) = best?;
    // From the last clear point towards the first one that is not.
    let edge = |good: usize, bad: usize| {
        let (mut g, mut x) = (good as f64 / PARTS as f64, bad as f64 / PARTS as f64);
        for _ in 0..6 {
            let m = (g + x) * 0.5;
            if clear(at(m)) {
                g = m;
            } else {
                x = m;
            }
        }
        at(g)
    };
    let start = if p == 0 { a } else { edge(p, p - 1) };
    let end = if q == PARTS { b } else { edge(q, q + 1) };
    Some((start, end))
}

impl TownWorld {
    /// The bridge parts whose road step has its middle in the box.
    pub fn bridge_parts_in(&self, lo: DVec2, hi: DVec2) -> BridgeParts {
        // Roads that reach in from outside keep a parapet out of their way.
        let m = DVec2::splat(24.0);
        self.bridge_parts(&self.roads_in(lo - m, hi + m), lo, hi)
    }

    /// [`Self::bridge_parts_in`] with every road near the box at hand.
    pub fn bridge_parts(&self, roads: &[WorldRoad], lo: DVec2, hi: DVec2) -> BridgeParts {
        let mut out = BridgeParts::default();
        let wet = |p: DVec2| self.ground(p) < DECK;
        // Clear of every carriageway and pavement, bends of its own road
        // included.
        let clear = |p: DVec2| {
            !roads
                .iter()
                .any(|r| within_strip(r, p, r.half + r.pavement + PARAPET_HALF, 0.0))
        };
        let deck = DECK + ROAD_LIFT;
        for r in roads {
            let total = r.half + r.pavement;
            let pts = r.strip_points();
            let mid = |k: usize| pts[k].0.lerp(pts[k + 1].0, 0.5);
            let steps = pts.len().saturating_sub(1);
            // A bridge stands in the water somewhere near and is a few
            // steps long: a road that only dips low on the shore is none.
            let bridge = |k: usize| {
                let ground = |j: usize| self.ground(mid(j));
                let ahead = (k + 1..steps).take(REACH_STEPS).map(ground);
                let behind = (0..k).rev().take(REACH_STEPS).map(ground);
                let run: Vec<f64> = std::iter::once(ground(k))
                    .chain(ahead.take_while(|g| *g < DECK))
                    .chain(behind.take_while(|g| *g < DECK))
                    .collect();
                run.len() >= 3 && run.iter().any(|g| *g < WATER_LEVEL)
            };
            for (k, w) in pts.windows(2).enumerate() {
                let at = mid(k);
                if at.cmplt(lo).any() || at.cmpge(hi).any() || !wet(at) || !bridge(k) {
                    continue;
                }
                let ground = self.ground(w[0].0);
                out.slabs.push(Slab {
                    a: w[0],
                    b: w[1],
                    half: total + DECK_OUT,
                    deck,
                    pier: (k % PIER_STEPS == 0 && ground < -0.5).then_some(ground - 0.5),
                });
                for side in [-1.0, 1.0] {
                    let o = side * (total + PARAPET_OUT);
                    let (a, b) = (w[0].0 + w[0].1 * o, w[1].0 + w[1].1 * o);
                    if !wet((a + b) * 0.5) {
                        continue;
                    }
                    // Where another road comes in, the bay ends at it.
                    let Some((a, b)) = clear_part(a, b, &clear) else {
                        continue;
                    };
                    if a.distance(b) < 0.3 {
                        continue;
                    }
                    let out_dir = ((w[0].1 + w[1].1) * side).normalize_or_zero();
                    out.bays.push(Bay {
                        a,
                        b,
                        out: out_dir,
                        deck: deck + r.pavement_lift(),
                    });
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::super::params::TownParams;
    use super::*;
    use hw_core::Seed;

    /// Bridges have parapets, and no parapet stands on a road or against a
    /// building.
    #[test]
    #[ignore = "daily (gameplay): plans a town's streets"]
    fn parapets_line_the_bridges_and_keep_off_the_roads() {
        let w = TownWorld::generate(Seed(3), TownParams::sample(Seed(3), 20_000.0));
        let h = DVec2::splat(w.half());
        let all = w.everything();
        let parts = w.bridge_parts(&all.roads, -h, h);
        let long: f64 = parts.bays.iter().map(|b| b.a.distance(b.b)).sum();
        println!(
            "{} bridges, {} slabs, {} bays, {long:.0} m",
            all.bridges.len(),
            parts.slabs.len(),
            parts.bays.len()
        );
        assert!(long > 100.0, "only {long} m of parapet");
        for b in &parts.bays {
            for t in [0.0, 0.25, 0.5, 0.75, 1.0] {
                let p = b.a.lerp(b.b, t);
                let on = all
                    .roads
                    .iter()
                    .find(|r| within_strip(r, p, r.half + r.pavement, 0.0));
                assert!(on.is_none(), "a parapet stands on road {on:?} at {p}");
            }
        }
        // A box asked for on its own gives the same parts.
        let c = parts.bays[parts.bays.len() / 2].a;
        let (lo, hi) = (c - DVec2::splat(60.0), c + DVec2::splat(60.0));
        let near = w.bridge_parts_in(lo, hi);
        assert!(!near.bays.is_empty());
        assert!(near.bays.iter().all(|b| parts.bays.contains(b)));
    }
}
