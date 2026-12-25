//! Shapes made of light: see-through, glowing, their brightness in their
//! points' alpha.

use engine::prelude::*;

/// A round column of light about the y axis with a ring of light on the
/// ground: the invaders' tractor beam, the story's beacon.
pub struct LightColumn<'a> {
    pub colour: Color,
    pub sides: usize,
    /// The column from end to end: height, radius and light of each ring.
    pub rows: &'a [(f32, f32, f32)],
    /// Drawn from inside too (for those who stand in it).
    pub both_sides: bool,
    /// The ring on the ground: radius and light of its inner edge, its
    /// middle and its outer edge, and its height.
    pub band: [(f32, f32); 3],
    pub band_y: f32,
    pub emission: f32,
}

impl LightColumn<'_> {
    pub fn mesh(&self) -> Mesh {
        let sides = self.sides;
        let mut m = Mesh::new();
        let point = |m: &mut Mesh, p: Vec3, n: Vec3, alpha: f32| {
            let id = m.add_point(p).expect("finite point");
            let c = Color {
                a: alpha.clamp(0.0, 1.0),
                ..self.colour
            };
            m.set_point_color(id, c).expect("point exists");
            m.set_point_normal(id, n).expect("point exists");
            id
        };
        let rings: Vec<Vec<PointId>> = self
            .rows
            .iter()
            .map(|&(y, r, alpha)| {
                (0..sides)
                    .map(|i| {
                        let a = std::f32::consts::TAU * i as f32 / sides as f32;
                        let out = Vec3::new(a.cos(), 0.0, a.sin());
                        point(&mut m, out * r + Vec3::Y * y, out, alpha)
                    })
                    .collect()
            })
            .collect();
        for w in rings.windows(2) {
            // Rows may run up or down: counter-clockwise seen from outside.
            let (lo, hi) = if self.rows[0].0 <= self.rows[self.rows.len() - 1].0 {
                (&w[0], &w[1])
            } else {
                (&w[1], &w[0])
            };
            for i in 0..sides {
                let j = (i + 1) % sides;
                m.add_triangle(lo[i], hi[j], lo[j]).expect("tri");
                m.add_triangle(lo[i], hi[i], hi[j]).expect("tri");
                if self.both_sides {
                    m.add_triangle(lo[i], lo[j], hi[j]).expect("tri");
                    m.add_triangle(lo[i], hi[j], hi[i]).expect("tri");
                }
            }
        }
        // The ring on the ground: bright at its middle, soft at both
        // edges, facing up.
        let n = sides * 2;
        let circles: Vec<Vec<PointId>> = self
            .band
            .iter()
            .map(|&(r, alpha)| {
                (0..n)
                    .map(|i| {
                        let a = std::f32::consts::TAU * i as f32 / n as f32;
                        let p = Vec3::new(a.cos() * r, self.band_y, a.sin() * r);
                        point(&mut m, p, Vec3::Y, alpha)
                    })
                    .collect()
            })
            .collect();
        for w in circles.windows(2) {
            for i in 0..n {
                let j = (i + 1) % n;
                m.add_triangle(w[0][i], w[0][j], w[1][j]).expect("tri");
                m.add_triangle(w[0][i], w[1][j], w[1][i]).expect("tri");
            }
        }
        m.set_surface_material(SurfaceMaterial {
            roughness: 0.4,
            emission: self.emission,
            ..SurfaceMaterial::DEFAULT
        });
        m
    }
}
