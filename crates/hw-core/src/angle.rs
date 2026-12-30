//! Angles the short way round: the one home of wrapping.
//!
//! The difference of two headings goes wrong at the seam (359° to 1° is 2°,
//! not -358°). The build refuses a `rem_euclid(TAU) - PI` or
//! `rem_euclid(360.0) - 180.0` written out anywhere else.

use crate::ease::Real;

/// `rad` as the same angle in -π..π.
pub fn wrap_rad<T: Real>(rad: T) -> T {
    (rad + T::PI).rem(T::TAU) - T::PI
}

/// `deg` as the same heading in -180..180.
pub fn wrap_deg<T: Real>(deg: T) -> T {
    (deg + T::of(180.0)).rem(T::of(360.0)) - T::of(180.0)
}

/// How far to turn from the heading `from` to `to` the short way, in
/// degrees, -180..180.
pub fn turn_deg<T: Real>(from: T, to: T) -> T {
    wrap_deg(to - from)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::{PI, TAU};

    #[test]
    fn a_turn_takes_the_short_way_and_wrapping_keeps_its_bits() {
        assert_eq!(turn_deg(359.0, 1.0), 2.0);
        assert_eq!(turn_deg(1.0_f32, 359.0), -2.0);
        assert_eq!(turn_deg(-90.0, 630.0), 0.0);
        assert_eq!(wrap_deg(180.0), -180.0);
        // Generation was written against this exact expression.
        for i in -500..500 {
            let a = i as f64 * 0.0371;
            assert_eq!(
                wrap_rad(a).to_bits(),
                ((a + PI).rem_euclid(TAU) - PI).to_bits()
            );
        }
    }
}
