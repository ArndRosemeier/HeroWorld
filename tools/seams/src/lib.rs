//! HeroWorld's seams: small things that have one home, which no type can
//! guard. Every crate's `build.rs` calls [`guard`]; code that writes one of
//! them out anywhere but in its home stops the build with the file, the line
//! and what to use instead (Engine's `engine_seams` does the looking).
//!
//! `code` is Rust compared token by token (`_` stands for any one token;
//! comments and strings are not looked at). Where a second place is right,
//! say why on the line or just above it: `// seam-ok: <why>`.
//!
//! To centralize something new: give it its home, add a [`Seam`] to
//! [`SEAMS`] with the home's crate and file, and run a build.

pub use engine_seams::Seam;

/// A seam and the crate its home files are in.
struct Homed {
    krate: &'static str,
    seam: Seam<'static>,
}

/// Everything with one home. A home file counts only in its own crate.
const SEAMS: &[Homed] = &[Homed {
    krate: "hw-core",
    seam: Seam {
        what: "an easing curve",
        instead: "hw_core::ease::{s_curve, ease, smoothstep, quintic, out_back}",
        code: &["(3.0 - 2.0 * _)", "* 6.0 - 15.0", "1.70158"],
        home: &["ease.rs"],
    },
}];

/// The seams as `krate` must keep them: at home only in their own crate.
pub fn seams_for(krate: &str) -> Vec<Seam<'static>> {
    SEAMS
        .iter()
        .map(|h| {
            if h.krate == krate {
                h.seam
            } else {
                h.seam.at(&[])
            }
        })
        .collect()
}

/// For a `build.rs`: stops the build when the crate's `src/` holds a copy of
/// something that has its home elsewhere.
pub fn guard() {
    let krate = std::env::var("CARGO_PKG_NAME").unwrap_or_default();
    engine_seams::guard(&seams_for(&krate));
}
