//! Who holds the game's memory: a sampling heap profile built into the game
//! itself, for machines where an outside profiler is too slow (a heap
//! profiler under a software GPU makes a frame take minutes).
//!
//! Build the game with the feature and it becomes the allocator:
//!
//! ```text
//! cargo run --release -p hw-client --features heapwatch
//! ```
//!
//! Every [`INTERVAL`] bytes a thread asks for, the allocation that crosses
//! the line is remembered with the call path that made it, and forgotten
//! when it is freed; a block of [`INTERVAL`] or more is always remembered.
//! What is remembered at any moment is a fair sample of what the game holds
//! (each sample stands for [`INTERVAL`] bytes, a big block for its size).
//!
//! [`report`] writes the holders, largest first, to `logs/heap-<name>.txt`:
//! once by the deepest function of our own on the path, once by the whole
//! path. A benchmark with laps (`HW_BENCH_LAPS`, see `bench.rs`) writes one
//! after each lap, so what a lap leaves behind can be read off by comparing
//! two of them ([`grown`]); `HW_HEAP_AT=<seconds>,...` writes one at those
//! game times in any run.
//!
//! Without the feature nothing here runs: the game uses the system
//! allocator as always and [`on`] is false.

use std::alloc::{GlobalAlloc, Layout, System};
use std::backtrace::Backtrace;
use std::cell::Cell;
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Mutex;

/// Bytes between two samples of a thread.
pub const INTERVAL: usize = 256 * 1024;
/// The samples are kept in this many maps, by address, so threads seldom
/// wait for one another.
const SHARDS: usize = 64;

/// The allocator: the system's, with a count and the samples beside it.
pub struct Watch;

struct Sample {
    /// Bytes this sample stands for.
    weight: usize,
    path: Backtrace,
}

static LIVE: AtomicUsize = AtomicUsize::new(0);
static ON: AtomicBool = AtomicBool::new(false);
static SAMPLES: [Mutex<Option<HashMap<usize, Sample>>>; SHARDS] =
    [const { Mutex::new(None) }; SHARDS];

thread_local! {
    /// Bytes this thread may still ask for before its next sample.
    static LEFT: Cell<usize> = const { Cell::new(INTERVAL) };
    /// True while this thread is inside the watch's own bookkeeping, whose
    /// allocations are not looked at (they would call it again).
    static INSIDE: Cell<bool> = const { Cell::new(false) };
}

/// The map that holds the sample of the block at `at`.
fn shard(at: usize) -> &'static Mutex<Option<HashMap<usize, Sample>>> {
    // Blocks are at least 16 bytes apart; big ones lie on pages.
    &SAMPLES[(at >> 4 ^ at >> 14) % SHARDS]
}

/// Runs `f` with this thread's own allocations left out of the watch.
/// `None` when it already is inside (or the thread is ending).
fn inside<R>(f: impl FnOnce() -> R) -> Option<R> {
    let entered = INSIDE.try_with(|i| !i.replace(true)).unwrap_or(false);
    if !entered {
        return None;
    }
    let r = f();
    let _ = INSIDE.try_with(|i| i.set(false));
    Some(r)
}

impl Watch {
    /// A block of `size` bytes was handed out at `at`.
    fn took(at: *mut u8, size: usize) {
        if at.is_null() {
            return;
        }
        LIVE.fetch_add(size, Ordering::Relaxed);
        ON.store(true, Ordering::Relaxed);
        let due = LEFT
            .try_with(|left| {
                let l = left.get();
                if size >= l {
                    left.set(INTERVAL);
                    true
                } else {
                    left.set(l - size);
                    false
                }
            })
            .unwrap_or(false);
        if due {
            inside(|| {
                let sample = Sample {
                    weight: size.max(INTERVAL),
                    path: Backtrace::force_capture(),
                };
                let mut map = shard(at as usize).lock().unwrap_or_else(|e| e.into_inner());
                map.get_or_insert_with(HashMap::new)
                    .insert(at as usize, sample);
            });
        }
    }

    /// The block of `size` bytes at `at` goes back.
    fn gave(at: *mut u8, size: usize) {
        LIVE.fetch_sub(size, Ordering::Relaxed);
        inside(|| {
            let gone = shard(at as usize)
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .as_mut()
                .and_then(|m| m.remove(&(at as usize)));
            // Dropped here, outside the lock: a path frees memory of its own.
            drop(gone);
        });
    }
}

// SAFETY: every call goes on to the system allocator unchanged; what is
// kept beside it lives in atomics, thread-locals without destructors and
// maps behind locks, and the watch's own allocations are not watched.
unsafe impl GlobalAlloc for Watch {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let p = unsafe { System.alloc(l) };
        Self::took(p, l.size());
        p
    }
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        let p = unsafe { System.alloc_zeroed(l) };
        Self::took(p, l.size());
        p
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        Self::gave(p, l.size());
        unsafe { System.dealloc(p, l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, new: usize) -> *mut u8 {
        let q = unsafe { System.realloc(p, l, new) };
        if !q.is_null() {
            Self::gave(p, l.size());
            Self::took(q, new);
        }
        q
    }
}

/// True when the game was built with the watch as its allocator.
pub fn on() -> bool {
    ON.load(Ordering::Relaxed)
}

/// Bytes the game holds on its own heap now (the GPU driver's memory is not
/// in it). 0 without the watch.
pub fn live() -> usize {
    LIVE.load(Ordering::Relaxed)
}

/// What a profile found: megabytes by holder.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Holders {
    /// By the deepest function of ours on the path (`file.rs: function`).
    pub by_ours: BTreeMap<String, f64>,
    /// By the whole path, innermost first, the allocator's own steps left out.
    pub by_path: BTreeMap<String, f64>,
    /// All samples together.
    pub sampled_mb: f64,
}

/// The frames of a printed backtrace, innermost first: `(function, file)`.
fn frames(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if let Some(at) = line.strip_prefix("at ") {
            if let Some(last) = out.last_mut() {
                if last.1.is_empty() {
                    // "path/file.rs:12:5": the file and line, no column.
                    let mut parts = at.rsplitn(2, ':');
                    parts.next();
                    last.1 = parts.next().unwrap_or(at).to_string();
                }
            }
        } else if let Some((n, name)) = line.split_once(": ") {
            if n.chars().all(|c| c.is_ascii_digit()) {
                out.push((name.to_string(), String::new()));
            }
        }
    }
    out
}

/// True for a step that only hands memory on: the allocator, containers,
/// iterators and the plumbing of threads and closures.
fn plumbing(function: &str, file: &str) -> bool {
    file.contains("/rustc/")
        || file.contains("/library/")
        || file.is_empty()
        || file.contains("heapwatch.rs")
        || function.contains("__rust")
        || function.starts_with("std::")
        || function.starts_with("core::")
        || function.starts_with("alloc::")
        || function.starts_with('<')
            && (function.contains(" as core::") || function.contains(" as alloc::"))
}

/// True for a file of this repository.
fn ours(file: &str) -> bool {
    file.contains("crates/hw-") || file.starts_with("./crates/")
}

/// The file's name and line without the folders before `src`.
fn short(file: &str) -> &str {
    file.rsplit_once("/src/").map_or(file, |(_, f)| f)
}

/// A function's name without its hash and its generics' noise.
fn plain(function: &str) -> String {
    let f = function
        .rsplit_once("::h")
        .filter(|(_, h)| h.len() == 16 && h.chars().all(|c| c.is_ascii_hexdigit()))
        .map_or(function, |(f, _)| f);
    f.replace("::{{closure}}", "{}")
}

/// The samples held now, by holder. Slow (it names every path): for
/// reports, never in a frame that counts.
pub fn holders() -> Holders {
    let mut h = Holders::default();
    inside(|| {
        // Paths are named with the locks released (naming allocates and
        // may wait for the loader's lock), so: weight and text first.
        let mut texts: HashMap<String, usize> = HashMap::new();
        for s in &SAMPLES {
            let map = s.lock().unwrap_or_else(|e| e.into_inner());
            for sample in map.iter().flat_map(|m| m.values()) {
                *texts.entry(sample.path.to_string()).or_default() += sample.weight;
            }
        }
        for (text, weight) in texts {
            let mb = weight as f64 / 1048576.0;
            h.sampled_mb += mb;
            let all = frames(&text);
            let kept: Vec<&(String, String)> =
                all.iter().filter(|(f, at)| !plumbing(f, at)).collect();
            let own =
                kept.iter()
                    .find(|(_, at)| ours(at))
                    .map_or("(not ours)".to_string(), |(f, at)| {
                        let file = short(at);
                        let file = file.rsplit_once(':').map_or(file, |(f, _)| f);
                        format!("{file}: {}", plain(f))
                    });
            *h.by_ours.entry(own).or_default() += mb;
            let path: Vec<String> = kept
                .iter()
                .take(10)
                .map(|(f, at)| format!("{} ({})", plain(f), short(at)))
                .collect();
            *h.by_path.entry(path.join(" < ")).or_default() += mb;
        }
    });
    h
}

/// What `after` holds more of than `before`, by our own functions, largest
/// growth first: `(holder, MB before, MB after)`, growths of `least` MB up.
pub fn grown(before: &Holders, after: &Holders, least: f64) -> Vec<(String, f64, f64)> {
    let mut out: Vec<(String, f64, f64)> = after
        .by_ours
        .iter()
        .map(|(k, &b)| (k.clone(), before.by_ours.get(k).copied().unwrap_or(0.0), b))
        .filter(|(_, a, b)| b - a >= least)
        .collect();
    out.sort_by(|x, y| (y.2 - y.1).total_cmp(&(x.2 - x.1)));
    out
}

/// The report as text.
pub fn text(h: &Holders, title: &str) -> String {
    let mut s = String::new();
    let _ = writeln!(
        s,
        "{title}: {:.0} MB on the game's own heap, {:.0} MB of it in the samples below",
        live() as f64 / 1048576.0,
        h.sampled_mb
    );
    let _ = writeln!(
        s,
        "\nby our own function (the deepest of ours on the path), MB:"
    );
    let mut own: Vec<(&String, &f64)> = h.by_ours.iter().collect();
    own.sort_by(|a, b| b.1.total_cmp(a.1));
    for (k, v) in own.iter().take(80) {
        let _ = writeln!(s, "{v:9.1}  {k}");
    }
    let _ = writeln!(s, "\nby path (innermost first), MB:");
    let mut paths: Vec<(&String, &f64)> = h.by_path.iter().collect();
    paths.sort_by(|a, b| b.1.total_cmp(a.1));
    for (k, v) in paths.iter().take(120) {
        let _ = writeln!(s, "{v:9.1}  {k}");
    }
    s
}

/// Writes the holders to `logs/heap-<name>.txt` and gives them back; `None`
/// (and nothing written) without the watch.
pub fn report(name: &str) -> Option<Holders> {
    if !on() {
        return None;
    }
    let h = holders();
    let _ = std::fs::create_dir_all("logs");
    if let Err(e) = std::fs::write(format!("logs/heap-{name}.txt"), text(&h, name)) {
        eprintln!("heap report {name}: {e}");
    }
    Some(h)
}

/// The game times (seconds) `HW_HEAP_AT` asks for reports at.
pub fn asked_times() -> Vec<f32> {
    hw_core::switch::text("HW_HEAP_AT")
        .map(|v| v.split(',').filter_map(|t| t.trim().parse().ok()).collect())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_printed_path_gives_functions_with_their_files() {
        let text = "   0: std::backtrace::Backtrace::force_capture\n             at /rustc/abc/library/std/src/backtrace.rs:332:18\n   1: hw_client::heapwatch::Watch::took\n             at ./crates/hw-client/src/heapwatch.rs:90:27\n   2: alloc::vec::Vec<T>::with_capacity\n             at /rustc/abc/library/alloc/src/vec/mod.rs:500:9\n   3: hw_client::townmesh::make_cell::h0123456789abcdef\n             at ./crates/hw-client/src/townmesh.rs:77:5\n   4: engine::mesh::Mesh::prepare\n             at /root/.cargo/git/checkouts/engine-1/abc/engine/src/mesh.rs:9:1\n";
        let f = frames(text);
        assert_eq!(f.len(), 5);
        assert_eq!(f[3].1, "./crates/hw-client/src/townmesh.rs:77");
        let kept: Vec<_> = f.iter().filter(|(f, at)| !plumbing(f, at)).collect();
        assert_eq!(kept.len(), 2, "{kept:?}");
        assert!(ours(&kept[0].1) && !ours(&kept[1].1));
        assert_eq!(plain(&kept[0].0), "hw_client::townmesh::make_cell");
        assert_eq!(short(&kept[1].1), "mesh.rs:9");
    }

    #[test]
    fn growth_names_what_holds_more_than_before() {
        let mut a = Holders::default();
        let mut b = Holders::default();
        a.by_ours.insert("x.rs: keep".into(), 10.0);
        b.by_ours.insert("x.rs: keep".into(), 10.5);
        a.by_ours.insert("y.rs: leak".into(), 4.0);
        b.by_ours.insert("y.rs: leak".into(), 40.0);
        b.by_ours.insert("z.rs: new".into(), 3.0);
        let g = grown(&a, &b, 2.0);
        assert_eq!(g.len(), 2);
        assert_eq!(g[0].0, "y.rs: leak");
        assert_eq!(g[1], ("z.rs: new".to_string(), 0.0, 3.0));
    }

    #[test]
    fn a_sampled_block_is_held_until_it_is_freed() {
        // The watch used by hand (the test program's allocator is the
        // system's): a block over the interval is always a sample.
        let l = Layout::from_size_align(INTERVAL * 2, 16).unwrap();
        let w = Watch;
        // SAFETY: the block is freed below with the layout it was made with.
        let p = unsafe { w.alloc(l) };
        let held = |at: usize| {
            shard(at)
                .lock()
                .unwrap()
                .as_ref()
                .is_some_and(|m| m.contains_key(&at))
        };
        assert!(held(p as usize));
        assert!(live() >= INTERVAL * 2);
        // SAFETY: `p` came from `w.alloc(l)` and is not used again.
        unsafe { w.dealloc(p, l) };
        assert!(!held(p as usize));
    }
}
