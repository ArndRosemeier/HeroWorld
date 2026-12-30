//! Square grids over the plan: the one home of "which cell is this point in".
//!
//! Tiles, chunks, patches and lookup cells all cut the plan into squares of
//! some size, with cell (0, 0) from the origin to (size, size). The build
//! refuses the same sum written out elsewhere.

use glam::DVec2;

/// The cell of side `size` that holds `p`.
pub fn cell(p: DVec2, size: f64) -> (i64, i64) {
    ((p.x / size).floor() as i64, (p.y / size).floor() as i64)
}

/// The corners of cell `k` of side `size`: its low and its high one.
pub fn cell_box(k: (i64, i64), size: f64) -> (DVec2, DVec2) {
    (
        DVec2::new(k.0 as f64, k.1 as f64) * size,
        DVec2::new(k.0 as f64 + 1.0, k.1 as f64 + 1.0) * size,
    )
}

/// Every cell of side `size` that the box from `lo` to `hi` touches.
pub fn cells(lo: DVec2, hi: DVec2, size: f64) -> impl Iterator<Item = (i64, i64)> {
    let (a, b) = (cell(lo, size), cell(hi, size));
    (a.0..=b.0).flat_map(move |x| (a.1..=b.1).map(move |z| (x, z)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_point_is_in_its_cells_box_on_both_sides_of_zero() {
        for p in [
            DVec2::new(3.0, 7.9),
            DVec2::new(-0.1, -8.0),
            DVec2::new(-16.0, 15.99),
        ] {
            let k = cell(p, 8.0);
            let (lo, hi) = cell_box(k, 8.0);
            assert!(
                lo.x <= p.x && p.x < hi.x && lo.y <= p.y && p.y < hi.y,
                "{p} {k:?}"
            );
        }
        assert_eq!(cell(DVec2::new(-0.1, 0.0), 8.0), (-1, 0));
        let all: Vec<_> = cells(DVec2::new(-1.0, 1.0), DVec2::new(9.0, 2.0), 8.0).collect();
        assert_eq!(all, [(-1, 0), (0, 0), (1, 0)]);
    }
}
