//! Encrypted, compressed licensed-asset archives (`.hwpk`).
//!
//! Every licensed/private asset pack (MetaHumans, Mixamo, WildMesh3D, or any
//! `PrivateAssets` bundle) is packed into a single `assets/<name>.hwpk` file
//! at build time with ChaCha20-Poly1305 authenticated encryption and deflate
//! compression, and decrypted strictly in memory on a worker thread (never
//! unpacked to plaintext files on disk).
//!
//! # Binary format (`HWPK` v1)
//!
//! - Header (32 bytes, little-endian):
//!   - `[0..4]`: magic `b"HWPK"`
//!   - `[4..8]`: format version `1u32`
//!   - `[8..16]`: `index_offset: u64`
//!   - `[16..20]`: `index_len: u32`
//!   - `[20..32]`: `index_nonce: [u8; 12]`
//! - Payload region (`32..index_offset`):
//!   - Each entry is ChaCha20-Poly1305 ciphertext + 16-byte tag over the
//!     compressed (or raw) file bytes, encrypted with a unique 12-byte CSPRNG
//!     nonce and authenticated with AAD `"HWPK1:entry:<normalized_path>"`.
//! - Encrypted index (`index_offset..index_offset + index_len`):
//!   - ChaCha20-Poly1305 ciphertext + 16-byte tag over deflate-compressed JSON
//!     of `Vec<PackEntry>`, encrypted with `index_nonce` and authenticated with
//!     AAD `"HWPK1:index"`.

use flate2::read::DeflateDecoder;
use flate2::write::DeflateEncoder;
use flate2::Compression;
use ring::aead::{Aad, LessSafeKey, Nonce, UnboundKey, CHACHA20_POLY1305};
use ring::rand::{SecureRandom, SystemRandom};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

const MAGIC: &[u8; 4] = b"HWPK";
const VERSION: u32 = 1;
const HEADER_LEN: usize = 32;
const INDEX_AAD: &[u8] = b"HWPK1:index";
const CODEC_RAW: u8 = 0;
const CODEC_DEFLATE: u8 = 1;
/// Hard cap on a single unpacked entry (512 MiB) to guard against malformed archives.
const MAX_ENTRY_BYTES: u64 = 512 * 1024 * 1024;
/// Hard cap on encrypted index size (64 MiB).
const MAX_INDEX_BYTES: u32 = 64 * 1024 * 1024;

/// Summary sizes returned by [`HwPack::pack_dir`] and [`HwPack::verify`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PackStats {
    pub files: usize,
    pub raw_bytes: u64,
    pub packed_bytes: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct PackEntry {
    path: String,
    offset: u64,
    cipher_len: u64,
    raw_len: u64,
    codec: u8,
    nonce: [u8; 12],
}

/// An opened `.hwpk` archive whose decrypted index lives in memory and whose
/// entries are decrypted on demand into `Vec<u8>` without touching disk.
#[derive(Debug)]
pub struct HwPack {
    path: PathBuf,
    key: [u8; 32],
    entries: BTreeMap<String, PackEntry>,
}

/// Normalizes an archive entry path to forward slashes with no leading `./` or `/`.
pub fn normalize_entry_path(raw: &str) -> String {
    let mut s = raw.replace('\\', "/");
    while let Some(rest) = s.strip_prefix("./") {
        s = rest.to_string();
    }
    while let Some(rest) = s.strip_prefix('/') {
        s = rest.to_string();
    }
    s
}

/// Parses a 64-character hexadecimal string into a 32-byte ChaCha20-Poly1305 key.
pub fn parse_hex_key(hex: &str) -> Result<[u8; 32], String> {
    let trimmed = hex.trim();
    if trimmed.len() != 64 {
        return Err(format!(
            "HW_PACK_KEY must be 64 hex characters (32 bytes), got {} characters",
            trimmed.len()
        ));
    }
    let bytes = trimmed.as_bytes();
    let mut out = [0u8; 32];
    for i in 0..32 {
        let hi = hex_nibble(bytes[i * 2])
            .ok_or_else(|| format!("invalid hex character in HW_PACK_KEY at offset {}", i * 2))?;
        let lo = hex_nibble(bytes[i * 2 + 1]).ok_or_else(|| {
            format!(
                "invalid hex character in HW_PACK_KEY at offset {}",
                i * 2 + 1
            )
        })?;
        out[i] = (hi << 4) | lo;
    }
    Ok(out)
}

fn hex_nibble(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

/// Resolves the 32-byte `.hwpk` decryption key from the runtime `HW_PACK_KEY`
/// environment variable first, then the compile-time `option_env!("HW_PACK_KEY")`
/// baked into release builds. Never embeds a default or fallback key.
pub fn runtime_key() -> Option<[u8; 32]> {
    if let Ok(env_hex) = std::env::var("HW_PACK_KEY") {
        let trimmed = env_hex.trim();
        if !trimmed.is_empty() {
            match parse_hex_key(trimmed) {
                Ok(k) => return Some(k),
                Err(e) => {
                    eprintln!("hwpack: ignoring invalid HW_PACK_KEY env var: {e}");
                    return None;
                }
            }
        }
    }
    if let Some(baked) = option_env!("HW_PACK_KEY") {
        let trimmed = baked.trim();
        if !trimmed.is_empty() {
            if let Ok(k) = parse_hex_key(trimmed) {
                return Some(k);
            }
        }
    }
    None
}

fn make_key(raw: &[u8; 32]) -> Result<LessSafeKey, String> {
    let unbound = UnboundKey::new(&CHACHA20_POLY1305, raw)
        .map_err(|_| "failed to construct ChaCha20-Poly1305 key".to_string())?;
    Ok(LessSafeKey::new(unbound))
}

fn entry_aad(path: &str) -> Vec<u8> {
    format!("HWPK1:entry:{path}").into_bytes()
}

fn random_nonce(rng: &SystemRandom) -> Result<[u8; 12], String> {
    let mut n = [0u8; 12];
    rng.fill(&mut n)
        .map_err(|_| "system CSPRNG failed while generating nonce".to_string())?;
    Ok(n)
}

fn compress_deflate(raw: &[u8]) -> Result<Vec<u8>, String> {
    let mut enc = DeflateEncoder::new(Vec::new(), Compression::new(6));
    enc.write_all(raw)
        .map_err(|e| format!("deflate write failed: {e}"))?;
    enc.finish()
        .map_err(|e| format!("deflate finish failed: {e}"))
}

fn decompress_deflate(compressed: &[u8], expected_len: Option<u64>) -> Result<Vec<u8>, String> {
    let mut dec = DeflateDecoder::new(compressed);
    let mut out = match expected_len {
        Some(n) if n <= MAX_ENTRY_BYTES => Vec::with_capacity(n as usize),
        _ => Vec::new(),
    };
    dec.read_to_end(&mut out)
        .map_err(|e| format!("deflate decompression failed: {e}"))?;
    if let Some(exp) = expected_len {
        if out.len() as u64 != exp {
            return Err(format!(
                "decompressed size mismatch: expected {exp} bytes, got {}",
                out.len()
            ));
        }
    }
    Ok(out)
}

fn collect_files(root: &Path, dir: &Path, out: &mut Vec<(String, PathBuf)>) -> Result<(), String> {
    let mut children: Vec<PathBuf> = fs::read_dir(dir)
        .map_err(|e| format!("reading directory {}: {e}", dir.display()))?
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .collect();
    children.sort();
    for path in children {
        let meta =
            fs::symlink_metadata(&path).map_err(|e| format!("stat {}: {e}", path.display()))?;
        if meta.file_type().is_symlink() {
            continue;
        }
        if meta.is_dir() {
            collect_files(root, &path, out)?;
        } else if meta.is_file() {
            let rel = path
                .strip_prefix(root)
                .map_err(|e| format!("relpath {}: {e}", path.display()))?;
            let key = normalize_entry_path(&rel.to_string_lossy());
            out.push((key, path));
        }
    }
    Ok(())
}

impl HwPack {
    /// Opens an `.hwpk` archive using [`runtime_key`].
    pub fn open(path: impl AsRef<Path>) -> Result<Self, String> {
        let key = runtime_key().ok_or_else(|| {
            "HW_PACK_KEY is not set (required to open encrypted .hwpk archive)".to_string()
        })?;
        Self::open_with_key(path, key)
    }

    /// Opens an `.hwpk` archive with an explicit 32-byte key and decrypts its
    /// authenticated entry index into memory.
    pub fn open_with_key(path: impl AsRef<Path>, key: [u8; 32]) -> Result<Self, String> {
        let path = path.as_ref().to_path_buf();
        let mut file = File::open(&path).map_err(|e| format!("opening {}: {e}", path.display()))?;
        let file_len = file
            .metadata()
            .map_err(|e| format!("stat {}: {e}", path.display()))?
            .len();
        if file_len < HEADER_LEN as u64 {
            return Err(format!("{}: truncated .hwpk header", path.display()));
        }

        let mut hdr = [0u8; HEADER_LEN];
        file.read_exact(&mut hdr)
            .map_err(|e| format!("reading header of {}: {e}", path.display()))?;
        if &hdr[0..4] != MAGIC {
            return Err(format!("{}: invalid .hwpk magic", path.display()));
        }
        let version = u32::from_le_bytes(hdr[4..8].try_into().unwrap());
        if version != VERSION {
            return Err(format!(
                "{}: unsupported .hwpk version {version} (expected {VERSION})",
                path.display()
            ));
        }
        let index_offset = u64::from_le_bytes(hdr[8..16].try_into().unwrap());
        let index_len = u32::from_le_bytes(hdr[16..20].try_into().unwrap());
        let index_nonce: [u8; 12] = hdr[20..32].try_into().unwrap();

        if index_len == 0 || index_len > MAX_INDEX_BYTES {
            return Err(format!(
                "{}: invalid encrypted index length ({index_len})",
                path.display()
            ));
        }
        let index_end = index_offset
            .checked_add(index_len as u64)
            .ok_or_else(|| format!("{}: index offset overflow", path.display()))?;
        if index_offset < HEADER_LEN as u64 || index_end > file_len {
            return Err(format!("{}: encrypted index out of bounds", path.display()));
        }

        file.seek(SeekFrom::Start(index_offset))
            .map_err(|e| format!("seeking index in {}: {e}", path.display()))?;
        let mut index_buf = vec![0u8; index_len as usize];
        file.read_exact(&mut index_buf)
            .map_err(|e| format!("reading index of {}: {e}", path.display()))?;

        let aead_key = make_key(&key)?;
        let plain_compressed = aead_key
            .open_in_place(
                Nonce::assume_unique_for_key(index_nonce),
                Aad::from(INDEX_AAD),
                &mut index_buf,
            )
            .map_err(|_| {
                format!(
                    "{}: index authentication failed (wrong HW_PACK_KEY or corrupted archive)",
                    path.display()
                )
            })?;
        let index_json = decompress_deflate(plain_compressed, None)?;
        let list: Vec<PackEntry> = serde_json::from_slice(&index_json)
            .map_err(|e| format!("{}: parsing decrypted index: {e}", path.display()))?;

        let mut entries = BTreeMap::new();
        for entry in list {
            let end = entry
                .offset
                .checked_add(entry.cipher_len)
                .ok_or_else(|| format!("{}: entry offset overflow", path.display()))?;
            if entry.offset < HEADER_LEN as u64
                || end > index_offset
                || entry.raw_len > MAX_ENTRY_BYTES
            {
                return Err(format!(
                    "{}: entry '{}' has out-of-bounds span",
                    path.display(),
                    entry.path
                ));
            }
            entries.insert(normalize_entry_path(&entry.path), entry);
        }

        Ok(Self { path, key, entries })
    }

    /// Filesystem path of this opened `.hwpk` archive.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Returns `true` if `name` is present in the archive.
    pub fn contains(&self, name: &str) -> bool {
        let norm = normalize_entry_path(name);
        self.entries.contains_key(&norm)
    }

    /// Number of files stored in the archive.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// True when the archive contains no files.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Sorted iterator over every normalized entry path in the archive.
    pub fn entry_names(&self) -> impl Iterator<Item = &str> {
        self.entries.keys().map(String::as_str)
    }

    /// Decrypts and decompresses a single archive entry strictly in memory.
    pub fn read_entry(&self, name: &str) -> Result<Vec<u8>, String> {
        let norm = normalize_entry_path(name);
        let entry = self
            .entries
            .get(&norm)
            .ok_or_else(|| format!("{}: missing entry '{norm}'", self.path.display()))?;
        let mut file =
            File::open(&self.path).map_err(|e| format!("opening {}: {e}", self.path.display()))?;
        file.seek(SeekFrom::Start(entry.offset))
            .map_err(|e| format!("seeking '{norm}' in {}: {e}", self.path.display()))?;
        let mut buf = vec![0u8; entry.cipher_len as usize];
        file.read_exact(&mut buf)
            .map_err(|e| format!("reading '{norm}' from {}: {e}", self.path.display()))?;

        let aead_key = make_key(&self.key)?;
        let aad = entry_aad(&entry.path);
        let plain = aead_key
            .open_in_place(
                Nonce::assume_unique_for_key(entry.nonce),
                Aad::from(aad.as_slice()),
                &mut buf,
            )
            .map_err(|_| {
                format!(
                    "{}: entry '{norm}' failed ChaCha20-Poly1305 verification",
                    self.path.display()
                )
            })?;

        match entry.codec {
            CODEC_RAW => {
                if plain.len() as u64 != entry.raw_len {
                    return Err(format!(
                        "{}: entry '{norm}' size mismatch",
                        self.path.display()
                    ));
                }
                Ok(plain.to_vec())
            }
            CODEC_DEFLATE => decompress_deflate(plain, Some(entry.raw_len)),
            other => Err(format!(
                "{}: entry '{norm}' uses unsupported codec {other}",
                self.path.display()
            )),
        }
    }

    /// Packs every regular file under `src_dir` into an encrypted `.hwpk` file
    /// at `dst_file`. Writes to a temporary sibling first and renames atomically.
    pub fn pack_dir(src_dir: &Path, dst_file: &Path, key: [u8; 32]) -> Result<PackStats, String> {
        if !src_dir.is_dir() {
            return Err(format!("source directory not found: {}", src_dir.display()));
        }
        let mut files = Vec::new();
        collect_files(src_dir, src_dir, &mut files)?;
        files.sort_by(|a, b| a.0.cmp(&b.0));

        if let Some(parent) = dst_file.parent().filter(|p| !p.as_os_str().is_empty()) {
            fs::create_dir_all(parent)
                .map_err(|e| format!("creating {}: {e}", parent.display()))?;
        }
        let tmp_path = dst_file.with_extension("hwpk.tmp");
        let result = (|| -> Result<PackStats, String> {
            let mut out = File::create(&tmp_path)
                .map_err(|e| format!("creating {}: {e}", tmp_path.display()))?;
            out.write_all(&[0u8; HEADER_LEN])
                .map_err(|e| format!("writing placeholder header: {e}"))?;

            let rng = SystemRandom::new();
            let aead_key = make_key(&key)?;
            let mut entries = Vec::with_capacity(files.len());
            let mut cursor = HEADER_LEN as u64;
            let mut raw_bytes = 0u64;

            for (rel_path, full_path) in &files {
                let raw = fs::read(full_path)
                    .map_err(|e| format!("reading {}: {e}", full_path.display()))?;
                let raw_len = raw.len() as u64;
                if raw_len > MAX_ENTRY_BYTES {
                    return Err(format!(
                        "{}: file exceeds {MAX_ENTRY_BYTES} byte limit",
                        full_path.display()
                    ));
                }
                raw_bytes += raw_len;

                let compressed = compress_deflate(&raw)?;
                let (codec, mut payload) = if compressed.len() < raw.len() {
                    (CODEC_DEFLATE, compressed)
                } else {
                    (CODEC_RAW, raw)
                };

                let nonce = random_nonce(&rng)?;
                let aad = entry_aad(rel_path);
                aead_key
                    .seal_in_place_append_tag(
                        Nonce::assume_unique_for_key(nonce),
                        Aad::from(aad.as_slice()),
                        &mut payload,
                    )
                    .map_err(|_| format!("encrypting '{rel_path}' failed"))?;

                out.write_all(&payload)
                    .map_err(|e| format!("writing '{rel_path}': {e}"))?;
                let cipher_len = payload.len() as u64;
                entries.push(PackEntry {
                    path: rel_path.clone(),
                    offset: cursor,
                    cipher_len,
                    raw_len,
                    codec,
                    nonce,
                });
                cursor += cipher_len;
            }

            let index_offset = cursor;
            let index_json =
                serde_json::to_vec(&entries).map_err(|e| format!("serializing index: {e}"))?;
            let mut index_payload = compress_deflate(&index_json)?;
            let index_nonce = random_nonce(&rng)?;
            aead_key
                .seal_in_place_append_tag(
                    Nonce::assume_unique_for_key(index_nonce),
                    Aad::from(INDEX_AAD),
                    &mut index_payload,
                )
                .map_err(|_| "encrypting archive index failed".to_string())?;
            let index_len = u32::try_from(index_payload.len())
                .map_err(|_| "encrypted archive index exceeds u32::MAX".to_string())?;
            out.write_all(&index_payload)
                .map_err(|e| format!("writing encrypted index: {e}"))?;
            let packed_bytes = index_offset + index_len as u64;

            let mut hdr = [0u8; HEADER_LEN];
            hdr[0..4].copy_from_slice(MAGIC);
            hdr[4..8].copy_from_slice(&VERSION.to_le_bytes());
            hdr[8..16].copy_from_slice(&index_offset.to_le_bytes());
            hdr[16..20].copy_from_slice(&index_len.to_le_bytes());
            hdr[20..32].copy_from_slice(&index_nonce);

            out.seek(SeekFrom::Start(0))
                .map_err(|e| format!("seeking header: {e}"))?;
            out.write_all(&hdr)
                .map_err(|e| format!("writing header: {e}"))?;
            out.sync_all()
                .map_err(|e| format!("flushing {}: {e}", tmp_path.display()))?;

            Ok(PackStats {
                files: entries.len(),
                raw_bytes,
                packed_bytes,
            })
        })();

        match result {
            Ok(stats) => {
                fs::rename(&tmp_path, dst_file).map_err(|e| {
                    let _ = fs::remove_file(&tmp_path);
                    format!(
                        "moving {} -> {}: {e}",
                        tmp_path.display(),
                        dst_file.display()
                    )
                })?;
                Ok(stats)
            }
            Err(e) => {
                let _ = fs::remove_file(&tmp_path);
                Err(e)
            }
        }
    }

    /// Opens `path` and verifies that every entry decrypts and decompresses
    /// cleanly with `key`.
    pub fn verify(path: &Path, key: [u8; 32]) -> Result<PackStats, String> {
        let pack = Self::open_with_key(path, key)?;
        let packed_bytes = fs::metadata(path)
            .map_err(|e| format!("stat {}: {e}", path.display()))?
            .len();
        let mut raw_bytes = 0u64;
        for name in pack.entries.keys() {
            let data = pack.read_entry(name)?;
            raw_bytes += data.len() as u64;
        }
        Ok(PackStats {
            files: pack.entries.len(),
            raw_bytes,
            packed_bytes,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT_ID: AtomicU64 = AtomicU64::new(0);

    fn temp_dir(tag: &str) -> PathBuf {
        let n = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("hw-hwpk-{tag}-{}-{n}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn parse_hex_key_validates_length_and_hex() {
        let hex = "00112233445566778899aabbccddeeff0123456789abcdefFEDCBA9876543210";
        let key = parse_hex_key(hex).expect("valid 64-char hex");
        assert_eq!(key[0], 0x00);
        assert_eq!(key[1], 0x11);
        assert_eq!(key[31], 0x10);

        assert!(parse_hex_key("short").is_err());
        assert!(parse_hex_key(&"zz".repeat(32)).is_err());
    }

    #[test]
    fn pack_open_read_verify_round_trip() {
        let work = temp_dir("roundtrip");
        let src = work.join("src");
        fs::create_dir_all(src.join("presets/human-f")).unwrap();
        let manifest_bytes = br#"{"version":1,"clips":["idle"],"presets":[]}"#.repeat(16);
        let bin_bytes: Vec<u8> = (0..4096u32).map(|i| ((i * 73 + 19) & 0xff) as u8).collect();
        fs::write(src.join("manifest.json"), &manifest_bytes).unwrap();
        fs::write(src.join("presets/human-f/blob.bin"), &bin_bytes).unwrap();

        let key = parse_hex_key("a1b2c3d4e5f60718293a4b5c6d7e8f9011223344556677889900aabbccddeeff")
            .unwrap();
        let archive = work.join("test.hwpk");

        let packed = HwPack::pack_dir(&src, &archive, key).expect("pack_dir");
        assert_eq!(packed.files, 2);
        assert_eq!(
            packed.raw_bytes,
            (manifest_bytes.len() + bin_bytes.len()) as u64
        );

        let opened = HwPack::open_with_key(&archive, key).expect("open_with_key");
        assert_eq!(opened.len(), 2);
        assert!(opened.contains("manifest.json"));
        assert!(opened.contains("./presets\\human-f/blob.bin"));
        assert_eq!(
            opened.read_entry("manifest.json").expect("read manifest"),
            manifest_bytes
        );
        assert_eq!(
            opened
                .read_entry("presets/human-f/blob.bin")
                .expect("read blob"),
            bin_bytes
        );

        let verified = HwPack::verify(&archive, key).expect("verify");
        assert_eq!(verified, packed);

        let _ = fs::remove_dir_all(&work);
    }

    #[test]
    fn wrong_key_rejected() {
        let work = temp_dir("wrongkey");
        let src = work.join("src");
        fs::create_dir_all(&src).unwrap();
        fs::write(src.join("hello.txt"), b"licensed payload").unwrap();

        let key = [0x42u8; 32];
        let mut bad_key = key;
        bad_key[31] ^= 0x01;

        let archive = work.join("secret.hwpk");
        HwPack::pack_dir(&src, &archive, key).unwrap();

        assert!(HwPack::open_with_key(&archive, bad_key).is_err());
        assert!(HwPack::verify(&archive, bad_key).is_err());

        let _ = fs::remove_dir_all(&work);
    }

    #[test]
    fn tampered_bytes_rejected() {
        let work = temp_dir("tamper");
        let src = work.join("src");
        fs::create_dir_all(&src).unwrap();
        fs::write(
            src.join("data.bin"),
            b"heroic retro-future bytes".repeat(32),
        )
        .unwrap();

        let key = [0x9au8; 32];
        let archive = work.join("tamper.hwpk");
        HwPack::pack_dir(&src, &archive, key).unwrap();

        // Flip a byte inside the encrypted entry payload (just past the 32-byte header).
        let mut bytes = fs::read(&archive).unwrap();
        bytes[HEADER_LEN + 4] ^= 0xff;
        let payload_bad = work.join("tamper_payload.hwpk");
        fs::write(&payload_bad, &bytes).unwrap();
        let opened = HwPack::open_with_key(&payload_bad, key).expect("index still intact");
        assert!(
            opened.read_entry("data.bin").is_err(),
            "tampered entry payload must fail Poly1305 verification"
        );
        assert!(HwPack::verify(&payload_bad, key).is_err());

        // Flip a byte inside the encrypted index at the end of the file.
        let mut bytes2 = fs::read(&archive).unwrap();
        let last = bytes2.len() - 1;
        bytes2[last] ^= 0x80;
        let index_bad = work.join("tamper_index.hwpk");
        fs::write(&index_bad, &bytes2).unwrap();
        assert!(
            HwPack::open_with_key(&index_bad, key).is_err(),
            "tampered encrypted index must fail verification"
        );

        let _ = fs::remove_dir_all(&work);
    }

    #[test]
    fn missing_entry_returns_error() {
        let work = temp_dir("missing");
        let src = work.join("src");
        fs::create_dir_all(&src).unwrap();
        fs::write(src.join("only.txt"), b"present").unwrap();

        let key = [0x11u8; 32];
        let archive = work.join("one.hwpk");
        HwPack::pack_dir(&src, &archive, key).unwrap();

        let opened = HwPack::open_with_key(&archive, key).unwrap();
        assert!(!opened.contains("does/not/exist.glb"));
        assert!(opened.read_entry("does/not/exist.glb").is_err());

        let _ = fs::remove_dir_all(&work);
    }
}
