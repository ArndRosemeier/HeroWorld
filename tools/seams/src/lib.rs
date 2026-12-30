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
}, Homed {
    krate: "hw-core",
    seam: Seam {
        what: "a random number generator or a small hash",
        instead: "hw_core::seed::{splitmix64, xorshift64, Xorshift, pair32, unit_f32, unit_f64, unit32, fnv1a, fnv1a_32, hash_bytes} (seeded choices: Seed::child and Rng)",
        code: &[
            "<< 13;",
            "^ (_ >> 27)).wrapping_mul(",
            "0x2C1B_3C6D",
            "0x0100_0000_01b3",
            "0x0000_0100_0000_01b3",
            "0x0100_0193",
            "0xcbf2_9ce4_8422_2325",
            "0x811c_9dc5",
        ],
        home: &["seed.rs"],
    },
}, Homed {
    krate: "hw-core",
    seam: Seam {
        what: "a switch read from the environment",
        instead: "hw_core::switch::{set, text, is, number, path} (and its name in hw_core::switch::KNOWN)",
        code: &["env::var(", "env::var_os("],
        home: &["switch.rs"],
    },
}, Homed {
    krate: "hw-core",
    seam: Seam {
        what: "a thread started by hand",
        instead: "engine::parallel::{spawn_background, Job} for a thread that builds or loads (it gives way to the frame), hw_core::worker::service for one that must keep its priority (a server, the network, sound, saving)",
        code: &["thread::spawn", "thread::Builder"],
        home: &["worker.rs"],
    },
}, Homed {
    krate: "hw-core",
    seam: Seam {
        what: "an angle wrapped the short way round",
        instead: "hw_core::angle::{wrap_rad, wrap_deg, turn_deg}",
        code: &[
            "rem_euclid(TAU) - PI",
            "rem_euclid(360.0) - 180.0",
            "rem_euclid(360.0)) - 180.0",
            "rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI",
            "rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI",
            "+ 540.0) % 360.0",
        ],
        home: &["angle.rs"],
    },
}, Homed {
    krate: "hw-core",
    seam: Seam {
        what: "the grid cell of a point",
        instead: "hw_core::grid::{cell, cell_box, cells, around}",
        code: &[
            "(_.x / _).floor() as i64, (_.y / _).floor() as i64",
            "DVec2::new(_.0 as f64 + 1.0, _.1 as f64 + 1.0) *",
        ],
        home: &["grid.rs"],
    },
}];

/// What the client takes from Engine (`engine::flat`): the heading along a
/// direction, the direction of a heading, points turned by one. The other
/// crates do this with `hw_core::det`, the same on every machine.
const CLIENT: &[Seam] = &[
    engine_seams::HEADING,
    Seam {
        what: "the heading along a direction on the plan",
        instead: "engine::flat::{yaw_of, yaw_to} (a DVec2 or Vec2 is x and z)",
        code: &[".x.atan2(_.y).to_degrees()"],
        home: &[],
    },
    engine_seams::TOWARD,
    engine_seams::TURNED,
];

/// The seams as `krate` must keep them: at home only in their own crate.
pub fn seams_for(krate: &str) -> Vec<Seam<'static>> {
    let own = SEAMS.iter().map(|h| {
        if h.krate == krate {
            h.seam
        } else {
            h.seam.at(&[])
        }
    });
    let client = CLIENT.iter().copied().filter(|_| krate == "hw-client");
    own.chain(client).collect()
}

/// For a `build.rs`: stops the build when the crate's `src/` holds a copy of
/// something that has its home elsewhere.
pub fn guard() {
    let krate = std::env::var("CARGO_PKG_NAME").unwrap_or_default();
    engine_seams::guard(&seams_for(&krate));
}
