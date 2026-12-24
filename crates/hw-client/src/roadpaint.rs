//! What is painted on the main roads: a centre line (dashed, double and
//! solid on boulevards), and at every junction of main roads a zebra
//! crossing with a stop line before it. The paint is not laid over the
//! asphalt but takes its place, so the two can never flicker.

use engine::color::{rgb, Color};
use glam::DVec2;
use hw_gen::urban::roads::RoadClass;
use hw_gen::urban::streets::StreetStyle;
use hw_gen::urban::surface::{roads_box, within_strip};
use hw_gen::urban::world::WorldRoad;

pub fn white() -> Color {
    rgb(206, 204, 194)
}
pub fn yellow() -> Color {
    rgb(214, 168, 62)
}

/// Half the width of a line (m).
const LINE: f64 = 0.07;

/// A band of one step across the road: from, to (m from the centre line)
/// and its paint (none: bare asphalt).
pub type Band = (f64, f64, Option<Color>);

/// A stretch of one step along the road (0..1 of it) and its bands, from
/// kerb to kerb.
pub type Stretch = (f64, f64, Vec<Band>);

/// The paint on one road, step by step.
pub struct RoadPaint<'a> {
    road: &'a WorldRoad,
    /// Main roads with traffic near by, this one left out.
    others: Vec<&'a WorldRoad>,
    /// Country roads that meet this town road, or the main town roads that
    /// meet this country road: no line runs on across them.
    crossing: Vec<&'a WorldRoad>,
    pts: &'a [(DVec2, DVec2)],
    painted: bool,
    /// Whether a step is inside a junction, once looked up.
    known: std::cell::RefCell<Vec<Option<bool>>>,
}

impl<'a> RoadPaint<'a> {
    pub fn new(road: &'a WorldRoad, pts: &'a [(DVec2, DVec2)], cover: &'a [WorldRoad]) -> Self {
        let big = |r: &WorldRoad| {
            r.main
                && r.has_traffic()
                && r.style != Some(StreetStyle::Lanes)
                && r.class != Some(RoadClass::Country)
        };
        // A country road has its centre line, but no zebras: `junction`
        // knows only the roads of `others`.
        let country = road.class == Some(RoadClass::Country) && road.has_traffic();
        let painted = big(road) || country;
        let (lo, hi) = roads_box(std::slice::from_ref(road));
        let meets = |o: &WorldRoad| {
            let (a, b) = roads_box(std::slice::from_ref(o));
            a.cmple(hi).all() && b.cmpge(lo).all()
        };
        let crossing = |o: &WorldRoad| {
            let c = o.class == Some(RoadClass::Country);
            c != country && o.has_traffic() && (c || big(o))
        };
        Self {
            road,
            crossing: cover
                .iter()
                .filter(|o| painted && o.id != road.id && crossing(o) && meets(o))
                .collect(),
            others: cover
                .iter()
                .filter(|o| big(road) && o.id != road.id && big(o) && meets(o))
                .collect(),
            pts,
            painted,
            known: std::cell::RefCell::new(vec![None; pts.len()]),
        }
    }

    fn mid(&self, k: usize) -> DVec2 {
        self.pts[k].0.lerp(self.pts[k + 1].0, 0.5)
    }

    /// Is step `k` inside a junction of three or more ways?
    fn junction(&self, k: usize) -> bool {
        if let Some(j) = self.known.borrow()[k] {
            return j;
        }
        let j = self.find_junction(k);
        self.known.borrow_mut()[k] = Some(j);
        j
    }

    fn find_junction(&self, k: usize) -> bool {
        let p = self.mid(k);
        let on = |o: &&&WorldRoad| within_strip(o, p, o.half + o.pavement, 0.3);
        if !self.others.iter().any(|o| on(&o)) {
            return false;
        }
        let mut ways = ways_at(self.road, p);
        for o in &self.others {
            let reach = o.half + o.pavement;
            if near(o, p) < reach + self.road.half {
                ways += ways_at(o, p);
            }
        }
        ways >= 3
    }

    /// The paint of step `k`.
    pub fn step(&self, k: usize) -> Vec<Stretch> {
        let half = self.road.half;
        let bare = |v: Vec<Band>| -> Vec<Band> { fill(half, v) };
        let steps = self.pts.len() - 1;
        let over = |o: &&WorldRoad| {
            [self.pts[k].0, self.mid(k), self.pts[k + 1].0]
                .into_iter()
                .any(|p| within_strip(o, p, o.half + 0.2, 0.3))
        };
        if !self.painted || self.crossing.iter().any(over) {
            return vec![(0.0, 1.0, bare(Vec::new()))];
        }
        let at = |j: Option<usize>| j.is_some_and(|j| j < steps && self.junction(j));
        if at(Some(k)) {
            return vec![(0.0, 1.0, bare(Vec::new()))];
        }
        let (before, after) = (at(k.checked_sub(1)), at(Some(k + 1)));
        if before || after {
            // Bars along the road, half a metre each, half a metre apart.
            let n = ((half - 0.4) * 2.0).floor().max(1.0) as i64;
            let bars = (0..n)
                .map(|j| {
                    let o = (j as f64 - (n - 1) as f64 * 0.5) * 1.0;
                    (o - 0.25, o + 0.25, Some(white()))
                })
                .filter(|(a, b, _)| *a > -half + 0.2 && *b < half - 0.2)
                .collect();
            return vec![
                (0.0, 0.06, bare(Vec::new())),
                (0.06, 0.94, bare(bars)),
                (0.94, 1.0, bare(Vec::new())),
            ];
        }
        // Cars keep right: up to the junction on the right of the line.
        let stop_ahead = at(Some(k + 2));
        let stop_behind = at(k.checked_sub(2));
        let line = |from: f64, to: f64, c| (from, to, Some(c));
        let centre = if self.road.class == Some(RoadClass::Boulevard) {
            vec![
                line(-0.1 - 2.0 * LINE, -0.1, yellow()),
                line(0.1, 0.1 + 2.0 * LINE, yellow()),
            ]
        } else if k.is_multiple_of(3) || stop_ahead || stop_behind {
            vec![line(-LINE, LINE, white())]
        } else {
            // Bare between the dashes, but in the same pieces: neighbours
            // split elsewhere overlap by a rounding error far from the
            // town's middle.
            vec![(-LINE, LINE, None)]
        };
        let stop = |ahead: bool| {
            let side = (0.35, half - 0.25, Some(white()));
            let mut v = centre.clone();
            v.push(if ahead {
                side
            } else {
                (-side.1, -side.0, side.2)
            });
            bare(v)
        };
        let mut out = Vec::new();
        let (mut from, mut to) = (0.0, 1.0);
        if stop_behind {
            from = 0.15;
            out.push((0.0, from, stop(false)));
        }
        if stop_ahead {
            to = 0.85;
        }
        out.push((from, to, bare(centre.clone())));
        if stop_ahead {
            out.push((to, 1.0, stop(true)));
        }
        out
    }
}

/// How far `p` is from the road's centre line.
fn near(r: &WorldRoad, p: DVec2) -> f64 {
    r.pts
        .windows(2)
        .map(|s| hw_gen::water::segment_distance(p, s[0], s[1]))
        .fold(f64::MAX, f64::min)
}

/// The ways a road gives a junction at `p`: one where it ends there, two
/// where it runs through.
fn ways_at(r: &WorldRoad, p: DVec2) -> usize {
    let reach = r.half + r.pavement + 8.0;
    let ends = [r.pts.first(), r.pts.last()];
    let ends_here = ends.into_iter().flatten().any(|e| e.distance(p) < reach);
    if ends_here {
        1
    } else {
        2
    }
}

/// The bands from kerb to kerb: the paint asked for (in any order, kept
/// inside the carriageway) and bare asphalt between.
fn fill(half: f64, mut paint: Vec<Band>) -> Vec<Band> {
    paint.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out = Vec::new();
    let mut at = -half;
    for (a, b, c) in paint {
        let (a, b) = (a.max(at), b.min(half));
        if b - a < 0.02 {
            continue;
        }
        if a - at > 1e-6 {
            out.push((at, a, None));
        }
        out.push((a, b, c));
        at = b;
    }
    if half - at > 1e-6 {
        out.push((at, half, None));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every step is covered from kerb to kerb and end to end, once.
    fn covers(step: &[Stretch], half: f64) {
        let mut t = 0.0;
        for (a, b, bands) in step {
            assert_eq!(*a, t);
            t = *b;
            let mut o = -half;
            for (p, q, _) in bands {
                assert!((p - o).abs() < 1e-6 && q > p, "{bands:?}");
                o = *q;
            }
            assert!((o - half).abs() < 1e-6);
        }
        assert_eq!(t, 1.0);
    }

    fn main_road(id: u64, a: DVec2, b: DVec2) -> WorldRoad {
        WorldRoad {
            id: hw_gen::urban::quarter::DetailId(id),
            pts: vec![a, b],
            half: 5.0,
            pavement: 2.0,
            main: true,
            class: Some(RoadClass::Avenue),
            style: None,
            layer: id as u8,
        }
    }

    #[test]
    fn main_roads_get_lines_and_junctions_a_crossing() {
        let v = DVec2::new;
        let roads = [
            main_road(1, v(-90.0, 0.0), v(90.0, 0.0)),
            main_road(2, v(0.0, -90.0), v(0.0, 90.0)),
        ];
        let pts = roads[0].strip_points();
        let paint = RoadPaint::new(&roads[0], &pts, &roads);
        let whites = |s: &[Stretch]| -> usize {
            s.iter()
                .map(|(_, _, b)| b.iter().filter(|b| b.2.is_some()).count())
                .max()
                .unwrap_or(0)
        };
        let n: Vec<usize> = (0..pts.len() - 1)
            .map(|k| {
                let s = paint.step(k);
                covers(&s, 5.0);
                whites(&s)
            })
            .collect();
        // Two zebras, a stop line beside each, dashes elsewhere, and
        // nothing on the junction itself.
        assert_eq!(n.iter().filter(|n| **n > 6).count(), 2, "{n:?}");
        assert_eq!(n.iter().filter(|n| **n == 2).count(), 2, "{n:?}");
        assert_eq!(n[n.len() / 2], 0, "{n:?}");
        assert!(n.iter().filter(|n| **n == 1).count() > 10, "{n:?}");
        // A road on its own has no crossing.
        let alone = RoadPaint::new(&roads[0], &pts, &roads[..1]);
        assert!((0..pts.len() - 1).all(|k| whites(&alone.step(k)) <= 1));
    }
}
