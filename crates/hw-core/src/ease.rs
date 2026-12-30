//! Easing curves: the one home of the smooth S and its relatives.
//!
//! Every crate takes them from here, for `f32` and `f64` alike; the build
//! refuses a curve written out anywhere else (`build.rs`, `hw_core::seams`).
//! The formulas are fixed: generation depends on their exact bits.

use std::ops::{Add, Div, Mul, Sub};

/// `f32` or `f64`.
pub trait Real:
    Copy
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
{
    /// Half a turn in radians.
    const PI: Self;
    /// A whole turn in radians.
    const TAU: Self;
    /// A small whole number as this type.
    fn of(x: f32) -> Self;
    /// The remainder that is never negative (`rem_euclid`).
    fn rem(self, by: Self) -> Self;
    /// Clamped to 0..=1.
    fn unit(self) -> Self;
}

impl Real for f32 {
    const PI: Self = std::f32::consts::PI;
    const TAU: Self = std::f32::consts::TAU;
    fn rem(self, by: Self) -> Self {
        self.rem_euclid(by)
    }
    fn of(x: f32) -> Self {
        x
    }
    fn unit(self) -> Self {
        self.clamp(0.0, 1.0)
    }
}

impl Real for f64 {
    const PI: Self = std::f64::consts::PI;
    const TAU: Self = std::f64::consts::TAU;
    fn rem(self, by: Self) -> Self {
        self.rem_euclid(by)
    }
    fn of(x: f32) -> Self {
        x as f64
    }
    fn unit(self) -> Self {
        self.clamp(0.0, 1.0)
    }
}

/// The smooth S through (0, 0) and (1, 1): `t² (3 - 2t)`. `t` is taken as it
/// is; outside 0..1 the curve runs on (use [`ease`] to stop at the ends).
pub fn s_curve<T: Real>(t: T) -> T {
    t * t * (T::of(3.0) - T::of(2.0) * t)
}

/// [`s_curve`] of `t` clamped to 0..1: a smooth start and stop.
pub fn ease<T: Real>(t: T) -> T {
    s_curve(t.unit())
}

/// 0 up to `a`, 1 from `b` on, the smooth S between.
pub fn smoothstep<T: Real>(a: T, b: T, x: T) -> T {
    ease((x - a) / (b - a))
}

/// The smoother S (no jerk at either end): `t³ (t (6t - 15) + 10)`, `t` as it is.
pub fn quintic<T: Real>(t: T) -> T {
    t * t * t * (t * (t * T::of(6.0) - T::of(15.0)) + T::of(10.0))
}

/// Shoots past 1 and settles back: for things that pop up.
pub fn out_back(x: f32) -> f32 {
    let c1 = 1.70158;
    let c3 = c1 + 1.0;
    1.0 + c3 * (x - 1.0).powi(3) + c1 * (x - 1.0).powi(2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_curves_keep_their_bits() {
        // Generation was written against these exact expressions.
        for i in 0..=1000 {
            let t = i as f64 / 1000.0 * 1.4 - 0.2;
            assert_eq!(s_curve(t).to_bits(), (t * t * (3.0 - 2.0 * t)).to_bits());
            let u = t.clamp(0.0, 1.0);
            assert_eq!(ease(t).to_bits(), (u * u * (3.0 - 2.0 * u)).to_bits());
            let q = t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
            assert_eq!(quintic(t).to_bits(), q.to_bits());
            let f = t as f32;
            assert_eq!(s_curve(f).to_bits(), (f * f * (3.0 - 2.0 * f)).to_bits());
        }
        assert_eq!(smoothstep(2.0, 4.0, 1.0), 0.0);
        assert_eq!(smoothstep(2.0, 4.0, 3.0), 0.5);
        assert_eq!(smoothstep(2.0_f32, 4.0, 9.0), 1.0);
        assert_eq!(out_back(1.0), 1.0);
    }
}
