//! Reading a switch from the environment (`HW_VIEW=street`, `HW_HOST=1`):
//! the one place that asks the environment, with one meaning for every
//! switch. The functions and their meanings are those of Engine's
//! `engine::env`; they live here because generation, the network and the
//! server's rules do not link Engine.
//!
//! - [`set`]: whether the switch is there at all.
//! - [`text`]: its value, `None` when unset or empty.
//! - [`is`]: whether it has exactly this value (`HW_HUD=0`).
//! - [`number`]: its value parsed; a value that does not parse stops the
//!   program with a message that names the switch, so a typo never quietly
//!   does nothing.
//! - [`path`]: its value as a path.
//!
//! Every `HW_*` name the code reads is listed in [`KNOWN`] (a test keeps
//! the list and the code in step), so a start can say which switches that
//! are set mean nothing ([`unknown`]): `HW_VEIW=street` gets a line in the
//! log instead of silence.

use std::path::PathBuf;

/// Whether `name` is set to anything at all (even empty).
pub fn set(name: &str) -> bool {
    std::env::var_os(name).is_some()
}

/// The value of `name`, `None` when unset or empty (spaces trimmed).
pub fn text(name: &str) -> Option<String> {
    let v = std::env::var(name).ok()?;
    let v = v.trim();
    (!v.is_empty()).then(|| v.to_string())
}

/// Whether `name` is set to exactly `value`.
pub fn is(name: &str, value: &str) -> bool {
    text(name).as_deref() == Some(value)
}

/// The value of `name` as a path, `None` when unset or empty.
pub fn path(name: &str) -> Option<PathBuf> {
    std::env::var_os(name)
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
}

/// The value of `name` parsed as `T`, `None` when unset or empty.
///
/// # Panics
/// On a value that does not parse: the message names the switch.
pub fn number<T: std::str::FromStr>(name: &str) -> Option<T> {
    let raw = text(name)?;
    match raw.parse::<T>() {
        Ok(v) => Some(v),
        Err(_) => panic!(
            "{name} has invalid value {raw:?}: give a number ({})",
            std::any::type_name::<T>()
        ),
    }
}

/// The `HW_*` switches that are set and that nothing reads, each with the
/// known name nearest to it: mistyped ones, and ones that have gone.
pub fn unknown() -> Vec<(String, &'static str)> {
    unknown_among(std::env::vars_os().filter_map(|(k, _)| k.into_string().ok()))
}

fn unknown_among(names: impl Iterator<Item = String>) -> Vec<(String, &'static str)> {
    let mut out: Vec<_> = names
        .filter(|n| n.starts_with("HW_") && !KNOWN.contains(&n.as_str()))
        .map(|n| {
            let nearest = KNOWN
                .iter()
                .min_by_key(|k| distance(k, &n))
                .copied()
                .unwrap_or("");
            (n, nearest)
        })
        .collect();
    out.sort();
    out
}

/// How many letters to change, add or drop to turn `a` into `b`.
fn distance(a: &str, b: &str) -> usize {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.iter().enumerate() {
        let mut left_up = row[0];
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let up = row[j + 1];
            row[j + 1] = (left_up + usize::from(x != y)).min(up + 1).min(row[j] + 1);
            left_up = up;
        }
    }
    row[b.len()]
}

/// Every `HW_*` switch the code, its tests and its scripts read, in
/// alphabetical order. What each does is said where it is read and in
/// docs/GAME_GUIDE.md.
pub const KNOWN: &[&str] = &[
    "HW_ACT",
    "HW_ACT_FAR",
    "HW_ACT_FORCE",
    "HW_ACT_SKIP",
    "HW_ARRANGE",
    "HW_AT",
    "HW_AUGMENTS",
    "HW_AUTOFIGHT",
    "HW_BENCH",
    "HW_BENCH_LAPS",
    "HW_BENCH_SECS",
    "HW_BENCH_WARMUP",
    "HW_BESIDE",
    "HW_BOT_MINUTES",
    "HW_BRIEFED",
    "HW_CAM_DIST",
    "HW_CAM_PITCH",
    "HW_CAM_TURN",
    "HW_CAM_YAW",
    "HW_CAP",
    "HW_CARRY",
    "HW_CASE",
    "HW_CASEFILE",
    "HW_CHECK_BASE",
    "HW_CLING",
    "HW_CLIP",
    "HW_CLIPPING_ALL",
    "HW_COLOSSUS_BREAK",
    "HW_COLOSSUS_RAMPAGE",
    "HW_COMBO_SHOW",
    "HW_COMET",
    "HW_CRASH_DIR",
    "HW_CRASH_TEST",
    "HW_CREATOR_CLIP",
    "HW_CREATOR_DETAILED",
    "HW_CREATOR_FILL",
    "HW_CREATOR_KIT",
    "HW_CREATOR_LOWER",
    "HW_CREATOR_SECTION",
    "HW_CREATOR_SPIN",
    "HW_CRIME",
    "HW_CRIME_AT",
    "HW_CRITTERS",
    "HW_CUT_LEVEL",
    "HW_DEBUG",
    "HW_DIST",
    "HW_DOOR",
    "HW_DOOR_OPEN",
    "HW_DOOR_SKIP",
    "HW_DRILL_AT",
    "HW_ELEMENT",
    "HW_EVENT",
    "HW_FAME_AHEAD",
    "HW_FAME_DEMO",
    "HW_FAME_TURN",
    "HW_FELL",
    "HW_FIRE",
    "HW_FLIGHT_SHOTS",
    "HW_FLY",
    "HW_GAMEHUB_URL",
    "HW_GETAWAY_CAM",
    "HW_GRAVE_BACK",
    "HW_GRAVE_N",
    "HW_GRAVE_UP",
    "HW_HALLS",
    "HW_HALLS_CLUB",
    "HW_HALLS_EYE",
    "HW_HALLS_HIDEOUT",
    "HW_HALLS_SCHEME",
    "HW_HALLS_USE",
    "HW_HARBOUR_T",
    "HW_HEADLINE",
    "HW_HEAP_AT",
    "HW_HEAVE",
    "HW_HEAVE_THROW",
    "HW_HEAVE_WHAT",
    "HW_HITCH_LOG",
    "HW_HITCH_MS",
    "HW_HOLD",
    "HW_HOST",
    "HW_HOUR",
    "HW_HUD",
    "HW_INCIDENT",
    "HW_INDOORS_FULL",
    "HW_JOIN",
    "HW_KARMA",
    "HW_KEEP_MESHES",
    "HW_LAUNCHER_RELEASE",
    "HW_LAWN",
    "HW_LEVEL",
    "HW_LIFT",
    "HW_LOD",
    "HW_LOOK",
    "HW_LOOK_Y",
    "HW_MAP_MPP",
    "HW_MAST_T",
    "HW_MENACE_D",
    "HW_MENU",
    "HW_METAHUMANS",
    "HW_MINIMAP",
    "HW_MUSIC",
    "HW_MUSIC_DIR",
    "HW_NAME",
    "HW_NEMESIS",
    "HW_NEMESIS_UI",
    "HW_NO_UPNP",
    "HW_ONLINE",
    "HW_OPEN",
    "HW_ORIGIN",
    "HW_PACKS",
    "HW_PACK_KEY",
    "HW_PAINT",
    "HW_PITCH",
    "HW_PLACE",
    "HW_PLACE_N",
    "HW_PLACE_SIDE",
    "HW_PLINTH",
    "HW_POD",
    "HW_POLICE",
    "HW_POLICE_AT",
    "HW_POLICE_CAM",
    "HW_POP",
    "HW_PORT",
    "HW_PORTAL",
    "HW_PORTAL_ORBIT",
    "HW_PORTAL_SHOT",
    "HW_PORTAL_WALK",
    "HW_POWERS",
    "HW_POWERS_WINDOW",
    "HW_PROFILE_DIR",
    "HW_PROP",
    "HW_PROP_DIST",
    "HW_PROP_PITCH",
    "HW_RAT",
    "HW_RIDER",
    "HW_RIDER_CAM",
    "HW_ROCKET_T",
    "HW_ROOM",
    "HW_ROOM_HIGH",
    "HW_ROOM_SKIP",
    "HW_ROOM_UP",
    "HW_ROOM_YAW",
    "HW_RUN",
    "HW_SAVE",
    "HW_SCRAPBOOK",
    "HW_SEED",
    "HW_SHADING",
    "HW_SHIP",
    "HW_SHOW",
    "HW_SIGHT",
    "HW_SKYLINE",
    "HW_SMASH",
    "HW_SMASH_AT",
    "HW_SOAK_EVENTS",
    "HW_SOAK_MINUTES",
    "HW_SOAK_PEOPLE",
    "HW_SPEECH",
    "HW_STORY",
    "HW_STREETLIFE",
    "HW_SWAP",
    "HW_TAXI",
    "HW_TAXI_SECS",
    "HW_TEST_TRACE",
    "HW_TICKS",
    "HW_TILT",
    "HW_TIMEOUT",
    "HW_TITLE",
    "HW_TITLE_AUTOSTART",
    "HW_TITLE_PANEL",
    "HW_TITLE_TIME",
    "HW_TITLE_VISIT",
    "HW_TRICK",
    "HW_TROPHIES",
    "HW_TURN",
    "HW_VIEW",
    "HW_VIEW_D",
    "HW_VILLAIN",
    "HW_VISOR",
    "HW_WAIT_PEOPLE",
    "HW_WALK",
    "HW_WEATHER",
    "HW_WHATS_NEW",
    "HW_WIBBET",
    "HW_WRECK",
    "HW_YAW",
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;
    use std::path::Path;

    /// Every `"HW_..."` in the Rust files under `dir`, and every `HW_...` in
    /// other files there.
    fn named(dir: &Path, out: &mut BTreeSet<String>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for e in entries.flatten() {
            let p = e.path();
            let name = e.file_name();
            let name = name.to_string_lossy();
            if p.is_dir() {
                if name != "target" && !name.starts_with('.') {
                    named(&p, out);
                }
                continue;
            }
            // (This file names switches only to list and to test them.)
            if p.ends_with("hw-core/src/switch.rs") {
                continue;
            }
            let rust = name.ends_with(".rs");
            if !(rust || name.ends_with(".sh") || name.ends_with(".bat") || name.ends_with(".yml"))
            {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&p) else {
                continue;
            };
            for (at, _) in text.match_indices("HW_") {
                if rust && !text[..at].ends_with('"') {
                    continue;
                }
                let end = text[at..]
                    .find(|c: char| !(c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_'))
                    .map_or(text.len(), |n| at + n);
                if rust && !text[end..].starts_with('"') {
                    continue;
                }
                out.insert(text[at..end].to_string());
            }
        }
    }

    #[test]
    fn the_list_of_switches_is_what_the_code_reads() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut read = BTreeSet::new();
        for part in ["crates", "scripts", ".github"] {
            named(&root.join(part), &mut read);
        }
        let known: BTreeSet<String> = KNOWN.iter().map(|k| k.to_string()).collect();
        let new: Vec<_> = read.difference(&known).collect();
        let gone: Vec<_> = known.difference(&read).collect();
        assert!(
            new.is_empty() && gone.is_empty(),
            "hw_core::switch::KNOWN is out of step: add {new:?}, take out {gone:?}"
        );
        assert!(KNOWN.windows(2).all(|w| w[0] < w[1]), "KNOWN is not sorted");
    }

    #[test]
    fn a_mistyped_switch_is_named_with_the_one_meant() {
        let set = ["HW_VEIW", "HW_VIEW", "PATH"].map(String::from);
        assert_eq!(
            unknown_among(set.into_iter()),
            [("HW_VEIW".to_string(), "HW_VIEW")]
        );
    }
}
