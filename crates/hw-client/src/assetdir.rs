//! Where the game's loose asset folders are: beside the working directory,
//! in the workspace (a build run from anywhere in it) or up to four folders
//! above the program (an installed game, `target/release`).

use std::path::{Path, PathBuf};

/// The folders an `assets` folder may stand in, nearest first.
pub fn roots() -> Vec<PathBuf> {
    let mut roots = vec![PathBuf::from(".")];
    roots.push(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
    if let Ok(exe) = std::env::current_exe() {
        for up in exe.ancestors().skip(1).take(4) {
            roots.push(up.to_path_buf());
        }
    }
    roots
}

/// The first `assets/<sub>` folder that holds the file `marker`. The
/// environment variable `var`, if set, names the folder instead (and it
/// must hold the marker too).
pub fn find(sub: &str, marker: &str, var: Option<&str>) -> Option<PathBuf> {
    let has = |p: &Path| p.join(marker).is_file();
    if let Some(p) = var.and_then(|v| std::env::var(v).ok()) {
        let p = PathBuf::from(p);
        return has(&p).then_some(p);
    }
    roots()
        .into_iter()
        .map(|r| r.join("assets").join(sub))
        .find(|p| has(p))
}
