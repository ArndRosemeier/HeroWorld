//! CLI tool to pack and verify encrypted HeroWorld licensed-asset archives (`.hwpk`).
//!
//! Usage:
//! - `HW_PACK_KEY=<64-hex> hw-pack pack <src_dir> <out.hwpk>`
//! - `HW_PACK_KEY=<64-hex> hw-pack verify <file.hwpk>`

use hw_client::hwpack::{parse_hex_key, HwPack};
use std::path::Path;
use std::process::ExitCode;

fn key_from_env() -> Result<[u8; 32], String> {
    let raw = hw_core::switch::text("HW_PACK_KEY")
        .ok_or_else(|| "HW_PACK_KEY environment variable must be set (64 hex chars)".to_string())?;
    parse_hex_key(&raw)
}

fn fmt_mib(bytes: u64) -> f64 {
    bytes as f64 / (1024.0 * 1024.0)
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("pack") if args.len() == 3 => {
            let key = key_from_env()?;
            let src = Path::new(&args[1]);
            let dst = Path::new(&args[2]);
            let stats = HwPack::pack_dir(src, dst, key)?;
            let pct = if stats.raw_bytes > 0 {
                (stats.packed_bytes as f64 / stats.raw_bytes as f64) * 100.0
            } else {
                100.0
            };
            println!(
                "packed {} files into {}: {:.2} MiB raw -> {:.2} MiB packed ({:.1}%)",
                stats.files,
                dst.display(),
                fmt_mib(stats.raw_bytes),
                fmt_mib(stats.packed_bytes),
                pct,
            );
            Ok(())
        }
        Some("verify") if args.len() == 2 => {
            let key = key_from_env()?;
            let path = Path::new(&args[1]);
            let stats = HwPack::verify(path, key)?;
            println!(
                "verified {} ({} files, {:.2} MiB raw, {:.2} MiB packed): OK",
                path.display(),
                stats.files,
                fmt_mib(stats.raw_bytes),
                fmt_mib(stats.packed_bytes),
            );
            Ok(())
        }
        _ => Err("usage:\n  hw-pack pack <src_dir> <out.hwpk>\n  hw-pack verify <file.hwpk>\n\nSet HW_PACK_KEY to a 64-character hex string (32 bytes).".to_string()),
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("hw-pack: {e}");
            ExitCode::FAILURE
        }
    }
}
