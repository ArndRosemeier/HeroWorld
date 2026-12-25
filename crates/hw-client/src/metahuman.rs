//! MetaHuman hero loader, procedural Hero Costume Kit adapter, glowing eyes,
//! co-op metadata ([`MetaHumanLook`]), and live face morph helpers.
//!
//! Exported MetaHuman presets live under `assets/metahumans/` (gitignored,
//! optional: when absent or when `HW_METAHUMANS=0`, HeroWorld falls back
//! seamlessly to `actors-engine` MakeHuman characters).

use crate::hwpack::HwPack;
use crate::people::{self, Built, Who};
use crate::poses;
use actors_core::parts::{PartBone, PartKind, PartMesh};
use actors_core::FittedSkeleton;
use actors_engine::cape::{swing_cape, CapeRig, CapeWind};
use actors_engine::texture::{self, hex_linear, srgb_to_linear};
use actors_generator::{costume_dyes_solid, costume_finish, CharacterConfig, COSTUME_DYED_PATTERN};
use actors_human::costume::{build_costume, costume_hides_hair, has_costume};
use actors_human::PartsBody;
use engine::anim::{AnimatedModel, SkinMesh, MAX_JOINTS};
use engine::dress::{even_rims, DressStyle, Dresser, Garment};
use engine::limits::EngineLimits;
use engine::mesh::{AlbedoMap, EyeLook, MaterialMaps, SurfaceLook};
use engine::world::{EntityId, World};
use glam::{Mat4, Vec3, Vec4};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// Maximum magnitude of a MetaHuman face slider weight.
pub const FACE_WEIGHT_LIMIT: f32 = 2.5;

/// How far (metres) clothes are taken to stand off the skin where the costume
/// kit finds none to measure.
const GARMENT_CLEARANCE: f32 = 0.006;

/// Maximum texture dimension for player heroes' non-groom maps, alpha-card
/// grooms (pre-downscaled with strand-preserving alpha coverage so GPU mipmaps
/// never thin strands into a wispy halo), and Hero Hall `NpcHero` maps.
const HERO_MAP_MAX: u32 = 1024;
const GROOM_MAP_MAX: u32 = 512;
const NPC_HERO_MAP_MAX: u32 = 512;

/// Default HeroWorld MetaHuman suit fallback if none of a hero's outfit pieces
/// exist in a preset's exported garment list, so MetaHumans are never naked.
const DEFAULT_HERO_GARMENTS: &[&str] = &[
    "tights",
    "cuffed-boots",
    "gloves-short",
    "tank-top",
    "wool-pants",
    "biker-boots",
    "leather-boots",
    "worksuit",
];

/// Garments that cover the torso or legs (checked so a hero with only gloves
/// or glasses still gets a suit piece underneath).
const BODY_GARMENT_HINTS: &[&str] = &[
    "tights",
    "suit",
    "worksuit",
    "tank-top",
    "turtleneck",
    "vest",
    "trousers",
    "pants",
    "dress",
    "gown",
    "skirt",
    "sweater",
    "polo",
    "longsleeve",
    "jacket",
    "coat",
    "briefs",
];

/// Curated face slider keyword priority for the Creator's Simple face panel.
const CURATED_SLIDER_KEYWORDS: &[&str] = &[
    "jawwidth",
    "cheekbone",
    "noselength",
    "nosewidth",
    "eyessize",
    "eyesspacing",
    "lipsfullness",
    "chinlength",
    "browsheight",
    "facewidth",
];

// ------------------------------------------------------------------ manifest & JSON schemas

/// Root `assets/metahumans/manifest.json` contract.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Manifest {
    pub version: u32,
    pub clips: Vec<String>,
    pub presets: Vec<PresetEntry>,
}

/// One exported MetaHuman preset listed in `manifest.json`.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PresetEntry {
    pub id: String,
    pub gender: String,
    pub label: String,
    pub character: String,
    pub look: Option<String>,
    pub garments_dir: String,
    pub grooms_dir: String,
    pub garments: Vec<String>,
    pub grooms: GroomList,
}

/// Groom ids available for a preset, by slot.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct GroomList {
    pub hair: Vec<String>,
    pub eyebrows: Vec<String>,
    pub beard: Vec<String>,
    pub mustache: Vec<String>,
}

/// Per-garment metadata (`garments/<id>.json`).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ExportGarmentInfo {
    pub id: String,
    pub layer: f32,
    pub tint: Option<GarmentTintInfo>,
    pub hides_body_vertices: Vec<u32>,
    pub body_vertex_count: Option<u32>,
    pub joints: Vec<String>,
}

/// Colour/luminance hint inside [`ExportGarmentInfo`].
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct GarmentTintInfo {
    pub colour: Option<String>,
    pub mean_lum: Option<f32>,
    pub mask: Option<String>,
}

/// Per-preset `look.json` metadata (all fields optional and defensive).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct LookJson {
    #[serde(alias = "height_m")]
    pub height: Option<f32>,
    pub face: Option<FaceLookField>,
    pub expressions: Vec<String>,
    pub hair: Option<serde_json::Value>,
    pub materials: Option<serde_json::Value>,
}

impl LookJson {
    /// Face slider entries from `look.json`, whether stored as a top-level
    /// array (`"face": [...]`) or object (`"face": { "sliders": [...] }`).
    pub fn face_sliders(&self) -> &[FaceSliderInfo] {
        match self.face.as_ref() {
            Some(FaceLookField::List(v)) => v,
            Some(FaceLookField::Object(o)) => &o.sliders,
            None => &[],
        }
    }
}

/// Accepts either `"face": [ ... ]` (Subagent A's exported format) or
/// `"face": { "sliders": [ ... ] }`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum FaceLookField {
    List(Vec<FaceSliderInfo>),
    Object(FaceLookJson),
}

/// Face slider metadata object form inside `look.json`.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct FaceLookJson {
    pub sliders: Vec<FaceSliderInfo>,
}

/// One face morph slider entry in `look.json`.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct FaceSliderInfo {
    #[serde(alias = "slider")]
    pub name: String,
    pub morph: Option<String>,
    pub label: Option<String>,
    pub group: Option<String>,
    pub mean: Option<f32>,
    pub sd: Option<f32>,
    pub min: Option<f32>,
    pub max: Option<f32>,
}

// ------------------------------------------------------------------ backward-compatible hero metadata

/// Optional MetaHuman-specific overrides carried beside a hero's
/// `CharacterConfig` in saves and co-op wire JSON.
///
/// Older saves and co-op peers without MetaHumans simply ignore this section.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct MetaHumanLook {
    /// Preset id (`"human-f"` / `"human-m"`). When `None`, derived from
    /// `CharacterConfig::body.gender`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preset: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hair: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eyebrows: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub beard: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mustache: Option<String>,
    /// Face slider morph weights (`face:<slider>`), clamped to `[-2.5, 2.5]`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub face: BTreeMap<String, f32>,
}

impl MetaHumanLook {
    /// True when every override is unset and no face slider is active.
    pub fn is_empty(&self) -> bool {
        self.preset.is_none()
            && self.hair.is_none()
            && self.eyebrows.is_none()
            && self.beard.is_none()
            && self.mustache.is_none()
            && self.face.is_empty()
    }

    /// Returns a clean copy with empty strings dropped and face weights finite
    /// and clamped to `[-FACE_WEIGHT_LIMIT, FACE_WEIGHT_LIMIT]`.
    pub fn sanitized(&self) -> Self {
        let clean = |s: &Option<String>| {
            s.as_deref()
                .map(str::trim)
                .filter(|v| !v.is_empty() && v.len() <= 96)
                .map(String::from)
        };
        let face = self
            .face
            .iter()
            .filter_map(|(k, &v)| {
                let k = k.trim();
                if k.is_empty() || k.len() > 96 || !v.is_finite() {
                    return None;
                }
                let clamped = v.clamp(-FACE_WEIGHT_LIMIT, FACE_WEIGHT_LIMIT);
                (clamped.abs() >= 1e-4).then(|| (k.to_string(), clamped))
            })
            .collect();
        Self {
            preset: clean(&self.preset),
            hair: clean(&self.hair),
            eyebrows: clean(&self.eyebrows),
            beard: clean(&self.beard),
            mustache: clean(&self.mustache),
            face,
        }
    }

    /// Copy without `face` morph weights (for creator preview caching: moving
    /// live face sliders updates morph weights in place without rebuilding).
    pub fn without_face(&self) -> Self {
        let mut s = self.sanitized();
        s.face.clear();
        s
    }
}

// ------------------------------------------------------------------ source (.hwpk / dir) & catalog cache

/// Backing storage for MetaHuman assets: either an encrypted `.hwpk` archive
/// (decrypted strictly in memory via [`AnimatedModel::load_bytes_with`]) or an
/// unpacked development directory (`assets/metahumans/`).
#[derive(Clone, Debug)]
pub enum MetaHumanSource {
    Pack(Arc<HwPack>),
    Dir(PathBuf),
}

impl MetaHumanSource {
    /// Reads a UTF-8 file relative to the pack root (`"manifest.json"`, etc.).
    pub fn read_string(&self, rel: &str) -> Result<String, String> {
        let bytes = self.read_bytes(rel)?;
        String::from_utf8(bytes).map_err(|e| format!("UTF-8 decode {rel}: {e}"))
    }

    /// Reads raw bytes relative to the pack root.
    pub fn read_bytes(&self, rel: &str) -> Result<Vec<u8>, String> {
        match self {
            Self::Pack(pack) => pack.read_entry(rel),
            Self::Dir(dir) => {
                let full = dir.join(rel);
                std::fs::read(&full).map_err(|e| format!("reading {}: {e}", full.display()))
            }
        }
    }

    /// True if a relative file exists in this source.
    pub fn has_file(&self, rel: &str) -> bool {
        match self {
            Self::Pack(pack) => pack.contains(rel),
            Self::Dir(dir) => dir.join(rel).is_file(),
        }
    }

    /// Loads an [`AnimatedModel`] from `rel` (`Pack` decrypts strictly in
    /// memory via `AnimatedModel::load_bytes_with`; `Dir` loads from disk).
    pub fn load_animated_model(
        &self,
        rel: &str,
        limits: &EngineLimits,
    ) -> Result<AnimatedModel, String> {
        match self {
            Self::Pack(pack) => {
                let bytes = pack.read_entry(rel)?;
                AnimatedModel::load_bytes_with(&bytes, limits)
                    .map_err(|e| format!("loading {rel} from {}: {e}", pack.path().display()))
            }
            Self::Dir(dir) => AnimatedModel::load_with(rel, dir, limits)
                .map_err(|e| format!("loading {rel}: {e}")),
        }
    }

    /// Canonical cache key path (the `.hwpk` file path or the loose directory).
    pub fn cache_key(&self) -> PathBuf {
        let raw = match self {
            Self::Pack(pack) => pack.path(),
            Self::Dir(dir) => dir.as_path(),
        };
        std::fs::canonicalize(raw).unwrap_or_else(|_| raw.to_path_buf())
    }
}

/// Where exported MetaHuman presets live as a loose directory: `HW_METAHUMANS`
/// (`"0"` disables), else `./assets/metahumans`, workspace root, or up to 4
/// executable ancestors. Returns `Some(dir)` only when `dir/manifest.json` is a file.
pub fn metahumans_dir() -> Option<PathBuf> {
    let env_val = std::env::var("HW_METAHUMANS").ok();
    let tries: Vec<PathBuf> = crate::assetdir::roots()
        .into_iter()
        .map(|r| r.join("assets/metahumans"))
        .collect();
    metahumans_dir_from(env_val.as_deref(), &tries)
}

/// Pure resolver behind [`metahumans_dir`] (deterministic and unit-testable).
pub fn metahumans_dir_from(env_override: Option<&str>, candidates: &[PathBuf]) -> Option<PathBuf> {
    let has = |p: &Path| p.join("manifest.json").is_file();
    if let Some(raw) = env_override {
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed == "0" || trimmed.eq_ignore_ascii_case("false") {
            return None;
        }
        let p = PathBuf::from(trimmed);
        return has(&p).then_some(p);
    }
    candidates.iter().find(|p| has(p)).cloned()
}

/// Resolves the MetaHuman asset source in priority order:
/// 1. `HW_METAHUMANS` env var (`"0"`/`"false"` disables; file path opens `.hwpk`; dir uses loose files)
/// 2. Encrypted `assets/metahumans.hwpk` (first!)
/// 3. Loose `assets/metahumans/manifest.json` (second!)
/// 4. `None` -> graceful MakeHuman fallback.
pub fn metahumans_source() -> Option<MetaHumanSource> {
    let env_val = std::env::var("HW_METAHUMANS").ok();
    if let Some(raw) = env_val.as_deref() {
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed == "0" || trimmed.eq_ignore_ascii_case("false") {
            return None;
        }
        let p = PathBuf::from(trimmed);
        if p.is_file() {
            return match HwPack::open(&p) {
                Ok(pack) => Some(MetaHumanSource::Pack(Arc::new(pack))),
                Err(e) => {
                    eprintln!("metahuman pack {} disabled: {e}", p.display());
                    None
                }
            };
        }
        return p
            .join("manifest.json")
            .is_file()
            .then_some(MetaHumanSource::Dir(p));
    }

    let roots = crate::assetdir::roots();
    // 1. Encrypted .hwpk archive takes precedence over loose dev files.
    for root in &roots {
        let pack_path = root.join("assets/metahumans.hwpk");
        if pack_path.is_file() {
            match HwPack::open(&pack_path) {
                Ok(pack) => return Some(MetaHumanSource::Pack(Arc::new(pack))),
                Err(e) => {
                    eprintln!("metahuman pack {} skipped: {e}", pack_path.display());
                }
            }
        }
    }
    // 2. Loose directory (local dev checkout).
    for root in &roots {
        let dir = root.join("assets/metahumans");
        if dir.join("manifest.json").is_file() {
            return Some(MetaHumanSource::Dir(dir));
        }
    }
    None
}

/// One loaded preset entry plus its parsed `look.json`.
#[derive(Clone, Debug)]
pub struct MetaHumanPreset {
    pub entry: PresetEntry,
    pub look: LookJson,
}

/// Loaded MetaHuman catalog (`manifest.json` + every preset's `look.json`).
#[derive(Clone, Debug)]
pub struct MetaHumanCatalog {
    pub source: MetaHumanSource,
    pub manifest: Manifest,
    pub presets: Vec<MetaHumanPreset>,
}

static CATALOG_CACHE: Mutex<BTreeMap<PathBuf, Arc<MetaHumanCatalog>>> = Mutex::new(BTreeMap::new());

impl MetaHumanCatalog {
    /// Loads `manifest.json` and each preset's optional `look.json` from a loose directory.
    pub fn load(dir: &Path) -> Result<Self, String> {
        Self::load_source(MetaHumanSource::Dir(dir.to_path_buf()))
    }

    /// Loads `manifest.json` and each preset's optional `look.json` from an
    /// encrypted `.hwpk` archive using an explicit 32-byte key.
    pub fn load_pack(path: &Path, key: [u8; 32]) -> Result<Self, String> {
        let pack = HwPack::open_with_key(path, key)?;
        Self::load_source(MetaHumanSource::Pack(Arc::new(pack)))
    }

    /// Loads `manifest.json` and each preset's optional `look.json` from `source`.
    pub fn load_source(source: MetaHumanSource) -> Result<Self, String> {
        let text = source.read_string("manifest.json")?;
        let manifest: Manifest =
            serde_json::from_str(&text).map_err(|e| format!("parsing manifest.json: {e}"))?;
        let mut presets = Vec::with_capacity(manifest.presets.len());
        for entry in &manifest.presets {
            let look = entry
                .look
                .as_deref()
                .filter(|rel| source.has_file(rel))
                .and_then(|rel| match source.read_string(rel) {
                    Ok(s) => match serde_json::from_str::<LookJson>(&s) {
                        Ok(l) => Some(l),
                        Err(e) => {
                            eprintln!("metahuman look {rel} parse warning: {e}");
                            None
                        }
                    },
                    Err(_) => None,
                })
                .unwrap_or_default();
            presets.push(MetaHumanPreset {
                entry: entry.clone(),
                look,
            });
        }
        Ok(Self {
            source,
            manifest,
            presets,
        })
    }

    /// Cached catalog for [`metahumans_source`], loaded once per source path.
    pub fn cached() -> Option<Arc<Self>> {
        let source = metahumans_source()?;
        let key = source.cache_key();
        {
            let guard = CATALOG_CACHE.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(cat) = guard.get(&key) {
                return Some(cat.clone());
            }
        }
        match Self::load_source(source) {
            Ok(cat) => {
                let arc = Arc::new(cat);
                let mut guard = CATALOG_CACHE.lock().unwrap_or_else(|e| e.into_inner());
                guard.insert(key, arc.clone());
                Some(arc)
            }
            Err(e) => {
                eprintln!("metahuman catalog disabled: {e}");
                None
            }
        }
    }

    /// Selects the preset matching `mh_look.preset`, else `female` (`"human-f"` /
    /// `"human-m"` or matching gender `"f"` / `"m"`), else the first preset.
    pub fn preset_for(
        &self,
        mh_look: Option<&MetaHumanLook>,
        female: bool,
    ) -> Option<&MetaHumanPreset> {
        if let Some(id) = mh_look.and_then(|m| m.preset.as_deref()) {
            if let Some(found) = self.presets.iter().find(|p| p.entry.id == id) {
                return Some(found);
            }
        }
        let want_id = if female { "human-f" } else { "human-m" };
        let want_gender = if female { "f" } else { "m" };
        self.presets
            .iter()
            .find(|p| p.entry.id == want_id)
            .or_else(|| {
                self.presets
                    .iter()
                    .find(|p| p.entry.gender.eq_ignore_ascii_case(want_gender))
            })
            .or_else(|| self.presets.first())
    }
}

// ------------------------------------------------------------------ UI & morph helpers

/// Top ~8–10 intuitive `face:*` sliders from `preset.look.face_sliders()` for
/// the Hero Creator Simple face tab. Deterministic; falls back to the first 10
/// sliders if none match the preferred keywords.
pub fn curated_face_sliders(preset: &MetaHumanPreset) -> Vec<&FaceSliderInfo> {
    let sliders = preset.look.face_sliders();
    if sliders.is_empty() {
        return Vec::new();
    }
    let squash = |s: &str| -> String {
        s.chars()
            .filter(|c| c.is_ascii_alphanumeric())
            .flat_map(char::to_lowercase)
            .collect()
    };
    let mut picked: Vec<&FaceSliderInfo> = Vec::new();
    for kw in CURATED_SLIDER_KEYWORDS {
        if let Some(s) = sliders.iter().find(|s| {
            let name = squash(s.name.strip_prefix("face:").unwrap_or(&s.name));
            let label = s.label.as_deref().map(squash).unwrap_or_default();
            (name.contains(kw) || label.contains(kw)) && !picked.iter().any(|p| p.name == s.name)
        }) {
            picked.push(s);
        }
    }
    for s in sliders {
        if picked.len() >= 10 {
            break;
        }
        if !picked.iter().any(|p| p.name == s.name) {
            picked.push(s);
        }
    }
    picked
}

/// Human-readable label for a MetaHuman groom id (`"Hair_S_Clean"` -> `"S Clean"`).
pub fn format_groom_label(id: &str) -> String {
    let trimmed = id
        .strip_prefix("Hair_")
        .or_else(|| id.strip_prefix("Eyebrows_"))
        .or_else(|| id.strip_prefix("Beard_"))
        .or_else(|| id.strip_prefix("Mustache_"))
        .or_else(|| id.strip_prefix("Moustache_"))
        .unwrap_or(id);
    trimmed.replace('_', " ")
}

/// Human-readable label for a MetaHuman face slider (`"jaw.width"` or
/// `"face:jawWidth"` -> `"Jaw width"`).
pub fn format_slider_label(slider: &FaceSliderInfo) -> String {
    if let Some(label) = slider
        .label
        .as_deref()
        .map(str::trim)
        .filter(|l| !l.is_empty())
    {
        return label.to_string();
    }
    let raw = slider.name.strip_prefix("face:").unwrap_or(&slider.name);
    let mut out = String::new();
    for (i, ch) in raw.chars().enumerate() {
        if ch == '_' || ch == '-' || ch == '.' {
            out.push(' ');
        } else if i == 0 {
            for u in ch.to_uppercase() {
                out.push(u);
            }
        } else if ch.is_uppercase() {
            out.push(' ');
            for l in ch.to_lowercase() {
                out.push(l);
            }
        } else {
            out.push(ch);
        }
    }
    out
}

/// Applies `Built::initial_morphs` onto a freshly spawned animated entity
/// without touching unrelated expression targets (such as `"blink"`).
pub fn apply_initial_morphs(world: &mut World, entity: EntityId, initial_morphs: &[(String, f32)]) {
    for (name, w) in initial_morphs {
        if w.is_finite() {
            let _ = world.set_morph_weight(
                entity,
                name,
                w.clamp(-FACE_WEIGHT_LIMIT, FACE_WEIGHT_LIMIT),
            );
        }
    }
}

/// Live-updates every `face:*` morph target on `entity` from `face` (resetting
/// cleared sliders back to `0.0`), leaving `"blink"` and other non-face
/// expression targets untouched.
pub fn apply_face_morphs(
    world: &mut World,
    entity: EntityId,
    model: &AnimatedModel,
    face: &BTreeMap<String, f32>,
) {
    for target in &model.morph_targets {
        let Some(short) = target.strip_prefix("face:") else {
            continue;
        };
        let w = face
            .get(target)
            .or_else(|| face.get(short))
            .copied()
            .unwrap_or(0.0);
        let clamped = if w.is_finite() {
            w.clamp(-FACE_WEIGHT_LIMIT, FACE_WEIGHT_LIMIT)
        } else {
            0.0
        };
        let _ = world.set_morph_weight(entity, target, clamped);
    }
}

// ------------------------------------------------------------------ pure mesh/colour helpers

/// Base colour factor (linear RGB) for MetaHuman hair cards from an sRGB
/// `#rrggbb` hex string: `linear_rgb * 1.35`, clamped to `0..=1` (matching
/// `@actors/three`'s `hairColourFactor`).
pub fn hair_colour_factor(hex: &str) -> Option<[f32; 3]> {
    let lin = hex_linear(hex)?;
    Some([
        (lin[0] * 1.35).min(1.0),
        (lin[1] * 1.35).min(1.0),
        (lin[2] * 1.35).min(1.0),
    ])
}

/// Applies MetaHuman hair tinting and `SurfaceLook` across a groom's meshes:
/// `"scalp"` is darkened by `0.55 / 1.35` with `SurfaceLook::default()`, while
/// hair/eyebrows/beard/mustache cards receive `factor` and `SurfaceLook::hair()`.
pub fn tint_groom_meshes(meshes: &mut [SkinMesh], kind: &str, hair_hex: Option<&str>) {
    let factor = hair_hex.and_then(hair_colour_factor);
    let scalp_k = 0.55 / 1.35;
    for mesh in meshes.iter_mut() {
        if mesh.material.is_empty() {
            mesh.material = kind.to_string();
        }
        let is_scalp = mesh.material == "scalp";
        if let Some(f) = factor {
            let rgb = if is_scalp {
                [f[0] * scalp_k, f[1] * scalp_k, f[2] * scalp_k]
            } else {
                f
            };
            for c in &mut mesh.colors {
                c.x = rgb[0];
                c.y = rgb[1];
                c.z = rgb[2];
            }
        }
        mesh.maps.look = if is_scalp {
            SurfaceLook::default()
        } else {
            SurfaceLook::hair()
        };
    }
}

/// Strips triangles from `"skin_body"` whose three corner vertices are all in
/// `hidden`. If `expected_vertex_count` is `Some(n)` and does not match
/// `mesh.positions.len()`, the mesh is left untouched to avoid corrupting an
/// mismatched body mesh. All indices are bounds-checked safely.
pub fn strip_hidden_body_triangles(
    mesh: &mut SkinMesh,
    hidden: &BTreeSet<u32>,
    expected_vertex_count: Option<u32>,
) {
    if hidden.is_empty() {
        return;
    }
    if let Some(expected) = expected_vertex_count {
        if mesh.positions.len() != expected as usize {
            return;
        }
    }
    let n = mesh.positions.len() as u32;
    let is_hidden = |v: u32| v < n && hidden.contains(&v);
    let mut kept = Vec::with_capacity(mesh.indices.len());
    for tri in mesh.indices.as_chunks::<3>().0 {
        if !(is_hidden(tri[0]) && is_hidden(tri[1]) && is_hidden(tri[2])) {
            kept.extend_from_slice(tri);
        }
    }
    mesh.indices = kept.into();
}

/// Applies HeroWorld garment tint and [`actors_generator::COSTUME_FINISHES`]
/// roughness/metallic/sheen onto a garment's meshes.
fn style_garment_meshes(
    meshes: &mut [SkinMesh],
    garment_id: &str,
    info: Option<&ExportGarmentInfo>,
    config: &CharacterConfig,
) {
    let tint_lin = config
        .garment_colors
        .get(garment_id)
        .and_then(|h| hex_linear(h));
    let finish = config.costume.finishes.get(garment_id).map(String::as_str);
    let mean_lum = info
        .and_then(|i| i.tint.as_ref())
        .and_then(|t| t.mean_lum)
        .unwrap_or(0.25);

    for mesh in meshes.iter_mut() {
        if mesh.material.is_empty() {
            mesh.material = garment_id.to_string();
        }
        if let Some(tint) = tint_lin {
            if let Some(albedo) = mesh.albedo.as_mut() {
                *albedo = if finish.is_some_and(costume_dyes_solid) {
                    texture::tint_flat(albedo, tint, mean_lum, COSTUME_DYED_PATTERN as f32)
                } else {
                    texture::tint(albedo, tint, mean_lum)
                };
                for c in &mut mesh.colors {
                    c.x = 1.0;
                    c.y = 1.0;
                    c.z = 1.0;
                }
            } else {
                for c in &mut mesh.colors {
                    c.x = tint[0];
                    c.y = tint[1];
                    c.z = tint[2];
                }
            }
        }
        if let Some((metal, rough, coat, sheen)) = finish.and_then(costume_finish) {
            mesh.maps.metallic = metal as f32;
            mesh.maps.roughness = (rough * (1.0 - 0.35 * coat)) as f32;
            mesh.maps.look =
                finish_surface_look(mesh.maps.metallic, mesh.maps.roughness, sheen as f32);
        } else {
            mesh.maps.look =
                people::surface_look_for(&mesh.material, &mesh.maps, config.eye_glow as f32);
        }
    }
}

fn finish_surface_look(metallic: f32, roughness: f32, sheen: f32) -> SurfaceLook {
    if sheen > 0.0 {
        let s = (sheen * 0.25).min(0.4);
        SurfaceLook::cloth([s, s, s])
    } else if metallic < 0.2 && roughness > 0.45 {
        SurfaceLook::cloth([0.18, 0.18, 0.18])
    } else {
        SurfaceLook::default()
    }
}

/// Applies eye repair (for normal eyes) or glowing emissive material (for
/// powered heroes with `config.eye_glow > 0.0`) on `"eyeL"` and `"eyeR"`.
fn configure_eyes(model: &mut AnimatedModel, config: &CharacterConfig) {
    let glow = config.eye_glow as f32;
    if glow <= 0.0 {
        let _ = model.repair_eyes("eyeL", [0.5, 0.5]);
        let _ = model.repair_eyes("eyeR", [0.5, 0.5]);
        for mesh in &mut model.meshes {
            if mesh.material == "eyeL" || mesh.material == "eyeR" {
                mesh.maps.look = SurfaceLook::eye(EyeLook::default());
            }
        }
        return;
    }
    let linear_rgb = config
        .eye_color
        .as_deref()
        .and_then(hex_linear)
        .unwrap_or([0.4, 0.85, 1.0]);
    let strength = 3.0 + 2.0 * glow;
    let emissive = linear_rgb.map(|c| c * strength);
    for mesh in &mut model.meshes {
        if mesh.material == "eyeL" || mesh.material == "eyeR" {
            mesh.maps.look = SurfaceLook::default();
            mesh.maps.emissive = None;
            mesh.maps.emissive_factor = emissive;
            for c in &mut mesh.colors {
                c.x = linear_rgb[0];
                c.y = linear_rgb[1];
                c.z = linear_rgb[2];
            }
        }
    }
}

// ------------------------------------------------------------------ Procedural Hero Costume Kit adapter

/// Owned buffers backing a [`PartsBody`] constructed from an [`AnimatedModel`].
struct OwnedPartsBody {
    positions: Vec<f32>,
    normals: Vec<f32>,
    triangles: Vec<u32>,
    joints: Vec<u16>,
    weights: Vec<f32>,
    uvs: Vec<f32>,
    is_body: Vec<u8>,
    skeleton: FittedSkeleton,
    eyes: [[f64; 3]; 2],
    ear_mid: [f64; 3],
    mouth: [f64; 3],
}

impl OwnedPartsBody {
    fn as_parts_body(&self) -> PartsBody<'_> {
        PartsBody {
            positions: &self.positions,
            normals: &self.normals,
            triangles: self.triangles.clone(),
            joints: self.joints.clone(),
            weights: self.weights.clone(),
            uvs: self.uvs.clone(),
            is_body: self.is_body.clone(),
            skeleton: &self.skeleton,
            eyes: self.eyes,
            ear_mid: self.ear_mid,
            mouth: self.mouth,
        }
    }
}

/// Builds a [`FittedSkeleton`] from an [`AnimatedModel`]'s `inverse_bind` and
/// `bind_local` arrays.
fn fitted_skeleton_from_model(model: &AnimatedModel) -> FittedSkeleton {
    let sk = &model.skeleton;
    let n = sk.joint_names.len();
    let heads: Vec<[f64; 3]> = sk
        .inverse_bind
        .iter()
        .map(|inv| {
            let p = inv.inverse().w_axis.truncate();
            [p.x as f64, p.y as f64, p.z as f64]
        })
        .collect();
    let parents: Vec<i32> = sk
        .parents
        .iter()
        .map(|p| p.map_or(-1, |i| i as i32))
        .collect();
    let mut tails = Vec::with_capacity(n);
    for i in 0..n {
        let mut sum = [0.0f64; 3];
        let mut count = 0u32;
        for (c, &p) in parents.iter().enumerate() {
            if p == i as i32 {
                sum[0] += heads[c][0];
                sum[1] += heads[c][1];
                sum[2] += heads[c][2];
                count += 1;
            }
        }
        if count > 0 {
            let k = count as f64;
            tails.push([sum[0] / k, sum[1] / k, sum[2] / k]);
        } else {
            tails.push([heads[i][0], heads[i][1] + 0.08, heads[i][2]]);
        }
    }
    let local_positions = model
        .bind_local
        .iter()
        .map(|(t, _, _)| [t.x as f64, t.y as f64, t.z as f64])
        .collect();
    let local_rotations = model
        .bind_local
        .iter()
        .map(|(_, r, _)| [r.x as f64, r.y as f64, r.z as f64, r.w as f64])
        .collect();
    FittedSkeleton {
        names: sk.joint_names.clone(),
        parents,
        heads,
        tails,
        world_rotations: vec![[1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]; n],
        local_positions,
        local_rotations,
    }
}

/// Builds a [`PartsBody`] from `model`'s `"skin_body"` and `"head"` meshes,
/// baking any active `morph_weights` (e.g. `face:*` deltas) into the vertex
/// positions first so masks and cowls fit the customised face tightly.
fn build_parts_body(
    model: &AnimatedModel,
    morph_weights: &[(String, f32)],
) -> Option<OwnedPartsBody> {
    let skin_meshes: Vec<&SkinMesh> = model
        .meshes
        .iter()
        .filter(|m| m.material == "skin_body" || m.material == "head")
        .collect();
    if skin_meshes.is_empty() {
        return None;
    }
    let skeleton = fitted_skeleton_from_model(model);
    let head_idx = skeleton.names.iter().position(|n| n == "head").unwrap_or(0) as u16;
    let is_facial: Vec<bool> = skeleton
        .names
        .iter()
        .map(|n| n.starts_with("FACIAL_"))
        .collect();

    let weight_by_target: Vec<f32> = model
        .morph_targets
        .iter()
        .map(|name| {
            morph_weights
                .iter()
                .find(|(n, _)| n == name)
                .map_or(0.0, |(_, w)| *w)
        })
        .collect();

    let total_verts: usize = skin_meshes.iter().map(|m| m.positions.len()).sum();
    let mut positions = Vec::with_capacity(total_verts * 3);
    let mut normals = Vec::with_capacity(total_verts * 3);
    let mut uvs = Vec::with_capacity(total_verts * 2);
    let mut joints = Vec::with_capacity(total_verts * 4);
    let mut weights = Vec::with_capacity(total_verts * 4);
    let mut triangles = Vec::new();
    let mut base = 0u32;

    for mesh in &skin_meshes {
        let mut pos = mesh.positions.clone();
        let mut nrm = mesh.normals.clone();
        if nrm.len() < pos.len() {
            nrm.resize(pos.len(), Vec3::Y);
        }
        // Apply active morph deltas (face:* sliders) so masks/cowls conform.
        for morph in &mesh.morphs {
            let w = weight_by_target.get(morph.target).copied().unwrap_or(0.0);
            if w.abs() < 1e-6 {
                continue;
            }
            for (k, &v) in morph.vertices.iter().enumerate() {
                let vi = v as usize;
                if vi >= pos.len() {
                    continue;
                }
                if let Some(&dp) = morph.positions.get(k) {
                    pos[vi] += dp * w;
                }
                if let Some(&dn) = morph.normals.get(k) {
                    nrm[vi] += dn * w;
                }
            }
        }

        for i in 0..pos.len() {
            let p = pos[i];
            let n = nrm[i].normalize_or_zero();
            positions.extend_from_slice(&[p.x, p.y, p.z]);
            normals.extend_from_slice(&[n.x, n.y, n.z]);
            let uv = mesh.uvs.get(i).copied().unwrap_or([0.0, 0.0]);
            uvs.extend_from_slice(&uv);

            // Fold FACIAL_* weights into `head` so masks/cowls recognise the
            // whole face/chin as head vertices (matching `@actors/three`).
            let raw_j = mesh.joints.get(i).copied().unwrap_or([head_idx, 0, 0, 0]);
            let raw_w = mesh.weights.get(i).copied().unwrap_or([1.0, 0.0, 0.0, 0.0]);
            let mut merged: [(u16, f32); 4] = [(0, 0.0); 4];
            let mut mlen = 0usize;
            for k in 0..4 {
                let wt = raw_w[k];
                if wt <= 0.0 {
                    continue;
                }
                let j = raw_j[k];
                let mapped = if is_facial.get(j as usize).copied().unwrap_or(false) {
                    head_idx
                } else {
                    j
                };
                if let Some(slot) = merged[..mlen].iter_mut().find(|(mj, _)| *mj == mapped) {
                    slot.1 += wt;
                } else if mlen < 4 {
                    merged[mlen] = (mapped, wt);
                    mlen += 1;
                }
            }
            merged[..mlen].sort_by(|a, b| b.1.total_cmp(&a.1));
            for slot in merged {
                joints.push(slot.0);
                weights.push(slot.1);
            }
        }
        for &idx in &mesh.indices {
            triangles.push(base + idx);
        }
        base += pos.len() as u32;
    }

    let joint_head = |name: &str| -> Option<[f64; 3]> {
        skeleton
            .names
            .iter()
            .position(|n| n == name)
            .map(|i| skeleton.heads[i])
    };
    let head_pos = skeleton.heads[head_idx as usize];
    let eye_mesh_center = |mat: &str| -> Option<[f64; 3]> {
        let m = model.meshes.iter().find(|m| m.material == mat)?;
        if m.positions.is_empty() {
            return None;
        }
        let sum: Vec3 = m.positions.iter().copied().sum();
        let c = sum / m.positions.len() as f32;
        Some([c.x as f64, c.y as f64, c.z as f64])
    };
    let eye_l = joint_head("FACIAL_L_Eye")
        .or_else(|| joint_head("eye_l"))
        .or_else(|| eye_mesh_center("eyeL"))
        .unwrap_or([head_pos[0] + 0.032, head_pos[1] + 0.06, head_pos[2] + 0.08]);
    let eye_r = joint_head("FACIAL_R_Eye")
        .or_else(|| joint_head("eye_r"))
        .or_else(|| eye_mesh_center("eyeR"))
        .unwrap_or([head_pos[0] - 0.032, head_pos[1] + 0.06, head_pos[2] + 0.08]);
    let eye_mid = [
        (eye_l[0] + eye_r[0]) * 0.5,
        (eye_l[1] + eye_r[1]) * 0.5,
        (eye_l[2] + eye_r[2]) * 0.5,
    ];
    let mouth =
        joint_head("FACIAL_C_Jaw").unwrap_or([eye_mid[0], eye_mid[1] - 0.07, eye_mid[2] + 0.01]);
    let ear_mid = [head_pos[0], eye_mid[1], head_pos[2]];

    Some(OwnedPartsBody {
        positions,
        normals,
        triangles,
        joints,
        weights,
        uvs,
        is_body: vec![1u8; total_verts],
        skeleton,
        eyes: [eye_l, eye_r],
        ear_mid,
        mouth,
    })
}

/// Extra outward normal clearance (metres) applied to torso/waist procedural
/// costume kit pieces so emblems and belts sit cleanly outside worn garments.
#[derive(Clone, Copy, Debug, Default)]
pub struct CostumeClearance {
    pub torso_offset: f32,
    pub waist_offset: f32,
}

/// Measures how far worn garment meshes protrude in front of `part` along
/// `part`'s outward vertex normals (within local neighbourhood `radius`), so
/// procedural emblems and belts clear the actual outer garment surface
/// (tights, tank-top, sweater, jacket) instead of a fixed guess.
pub fn max_garment_protrusion(
    part: &SkinMesh,
    garments: &[&SkinMesh],
    radius: f32,
    front_only: bool,
) -> f32 {
    if part.positions.is_empty() || garments.is_empty() {
        return 0.0;
    }
    let (mut min_y, mut max_y) = (f32::INFINITY, f32::NEG_INFINITY);
    let (mut min_x, mut max_x) = (f32::INFINITY, f32::NEG_INFINITY);
    for p in &part.positions {
        min_y = min_y.min(p.y);
        max_y = max_y.max(p.y);
        min_x = min_x.min(p.x);
        max_x = max_x.max(p.x);
    }
    let band_min_y = min_y - radius;
    let band_max_y = max_y + radius;
    let band_min_x = min_x - radius;
    let band_max_x = max_x + radius;

    let mut nearby: Vec<Vec3> = Vec::new();
    for g in garments {
        for &v in &g.positions {
            if v.y >= band_min_y
                && v.y <= band_max_y
                && v.x >= band_min_x
                && v.x <= band_max_x
                && (!front_only || v.z > 0.0)
            {
                nearby.push(v);
            }
        }
    }
    if nearby.is_empty() {
        return 0.0;
    }

    let r2 = radius * radius;
    let mut best = 0.0f32;
    for (p, n) in part.positions.iter().zip(part.normals.iter()) {
        let dir = n.normalize_or_zero();
        if dir.length_squared() < 0.5 {
            continue;
        }
        for &g in &nearby {
            let d = g - *p;
            let along = d.dot(dir);
            if along <= best || along > 0.04 {
                continue;
            }
            // Distance perpendicular to the surface normal.
            let perp = d - dir * along;
            if perp.length_squared() <= r2 {
                best = along;
            }
        }
    }
    best.clamp(0.0, 0.028)
}

/// Converts a procedural costume [`PartMesh`] into an Engine [`SkinMesh`] with
/// matching HeroWorld finish, vertex shading, and chest emblem texture.
fn costume_part_to_skin_mesh(p: &PartMesh, config: &CharacterConfig) -> SkinMesh {
    let n = p.positions.len() / 3;
    let (metal, rough, coat, sheen) = config
        .costume
        .finish_of(&p.name)
        .and_then(costume_finish)
        .unwrap_or((0.0, 0.6, 0.0, 0.0));
    let roughness = (rough * (1.0 - 0.35 * coat)) as f32;
    let metallic = metal as f32;
    let mut color = p
        .color
        .map(|col| col.map(srgb_to_linear))
        .unwrap_or([0.3, 0.2, 0.12].map(srgb_to_linear));
    let albedo = if p.kind == PartKind::Emblem {
        color = [1.0; 3];
        Some(texture::emblem_texture(&config.costume))
    } else {
        None
    };
    let maps = MaterialMaps {
        roughness,
        metallic,
        look: finish_surface_look(metallic, roughness, sheen as f32),
        ..MaterialMaps::default()
    };
    let v3 = |a: &[f32], i: usize| Vec3::new(a[i * 3], a[i * 3 + 1], a[i * 3 + 2]);
    let shade = |i: usize| p.shade.get(i).copied().unwrap_or(1.0);
    SkinMesh {
        positions: (0..n).map(|i| v3(&p.positions, i)).collect(),
        normals: (0..n)
            .map(|i| v3(&p.normals, i).normalize_or_zero())
            .collect(),
        colors: (0..n)
            .map(|i| {
                let s = shade(i);
                Vec4::new(color[0] * s, color[1] * s, color[2] * s, 1.0)
            })
            .collect(),
        uvs: (0..n).map(|i| [p.uvs[i * 2], p.uvs[i * 2 + 1]]).collect(),
        joints: p.joints.as_chunks::<4>().0.to_vec().into(),
        weights: p.weights.as_chunks::<4>().0.to_vec().into(),
        indices: p.indices.clone().into(),
        double_sided: true,
        albedo,
        maps,
        morphs: Vec::new(),
        push: Vec::new().into(),
        material: p.name.clone(),
    }
}

/// Builds and attaches procedural Hero Costume Kit parts (`cape`, `collar`,
/// `mask`, `belt`, `emblem`) and extra cape bones to `model`. Returns `true`
/// when cape bones were attached.
pub fn attach_hero_costume(
    model: &mut AnimatedModel,
    config: &CharacterConfig,
    morph_weights: &[(String, f32)],
) -> Result<bool, String> {
    attach_hero_costume_with_clearance(model, config, morph_weights, CostumeClearance::default())
}

/// Like [`attach_hero_costume`], measuring worn torso/waist garments on `model`
/// (with `clearance` as minimum floor) so chest emblems and belts sit cleanly
/// outside layered suits with zero edge clipping.
pub fn attach_hero_costume_with_clearance(
    model: &mut AnimatedModel,
    config: &CharacterConfig,
    morph_weights: &[(String, f32)],
    clearance: CostumeClearance,
) -> Result<bool, String> {
    let costume_parts = config.costume.parts();
    if !has_costume(Some(&costume_parts)) {
        return Ok(false);
    }
    let Some(owned) = build_parts_body(model, morph_weights) else {
        return Ok(false);
    };
    let body = owned.as_parts_body();
    let base_joints = model.skeleton.joint_names.len();
    let parts = build_costume(&body, &costume_parts, base_joints);
    if parts.is_empty() {
        return Ok(false);
    }

    let extra: Vec<PartBone> = parts.iter().flat_map(|p| p.bones.iter().cloned()).collect();
    if base_joints + extra.len() > MAX_JOINTS {
        return Err(format!(
            "{} joints with hero costume exceeds engine MAX_JOINTS ({MAX_JOINTS})",
            base_joints + extra.len()
        ));
    }

    let mut globals: Vec<Mat4> = model
        .skeleton
        .inverse_bind
        .iter()
        .map(|inv| inv.inverse())
        .collect();
    for b in &extra {
        let parent = model
            .skeleton
            .joint_names
            .iter()
            .position(|x| x == &b.parent);
        let world = Mat4::from_translation(Vec3::new(b.head[0], b.head[1], b.head[2]));
        let local = parent.map_or(world, |p| globals[p].inverse() * world);
        let (s, r, t) = local.to_scale_rotation_translation();
        let idx = model.skeleton.joint_names.len();
        model.skeleton.joint_names.push(b.name.clone());
        model.skeleton.parents.push(parent);
        model.skeleton.inverse_bind.push(world.inverse());
        model.skeleton.joint_node_indices.push(idx);
        model.skeleton.root_transforms.push(Mat4::IDENTITY);
        model.bind_local.push((t, r, s));
        globals.push(world);
    }

    let total_joints = model.skeleton.joint_names.len();
    for clip in &mut model.clips {
        clip.channels.resize_with(total_joints, Default::default);
    }

    let mut skin_parts: Vec<SkinMesh> = parts
        .iter()
        .map(|p| costume_part_to_skin_mesh(p, config))
        .collect();

    // Measure actual worn garment protrusion in front of emblem & belt meshes so
    // layered suits (e.g. tank-top over tights) never clip emblem edges or belt.
    let torso_garments: Vec<&SkinMesh> = model
        .meshes
        .iter()
        .filter(|m| is_torso_garment(&m.material))
        .collect();
    let waist_garments: Vec<&SkinMesh> = model
        .meshes
        .iter()
        .filter(|m| is_waist_garment(&m.material))
        .collect();

    let mut emblem_protrusion = 0.0f32;
    let mut belt_protrusion = 0.0f32;
    for m in &skin_parts {
        match m.material.as_str() {
            "emblem" | "emblem-rim" => {
                emblem_protrusion =
                    emblem_protrusion.max(max_garment_protrusion(m, &torso_garments, 0.025, true));
            }
            "belt" | "buckle" => {
                belt_protrusion =
                    belt_protrusion.max(max_garment_protrusion(m, &waist_garments, 0.022, false));
            }
            _ => {}
        }
    }

    let emblem_offset = if emblem_protrusion > 0.0 {
        (emblem_protrusion + 0.0075).min(0.032)
    } else if clearance.torso_offset > 0.0 {
        clearance.torso_offset + 0.0065
    } else {
        0.0
    };
    let belt_offset = if belt_protrusion > 0.0 {
        (belt_protrusion + 0.003).min(0.028)
    } else if clearance.waist_offset > 0.0 {
        clearance.waist_offset + 0.002
    } else {
        0.0
    };

    let emblem_dir = skin_parts
        .iter()
        .find(|m| m.material == "emblem")
        .or_else(|| skin_parts.iter().find(|m| m.material == "emblem-rim"))
        .map(|m| m.normals.iter().copied().sum::<Vec3>().normalize_or_zero())
        .filter(|d| d.length_squared() > 0.5)
        .unwrap_or(Vec3::Z);

    for m in &mut skin_parts {
        match m.material.as_str() {
            "emblem" | "emblem-rim" if emblem_offset > 0.0 => {
                // Translate emblem and its beveled rim rigidly along the shared
                // chest normal so sharp shield/star tips never self-intersect.
                let shift = emblem_dir * emblem_offset;
                for p in &mut m.positions {
                    *p += shift;
                }
            }
            "belt" | "buckle" if belt_offset > 0.0 => {
                // Shift belt/buckle radially outward in XZ from the waist axis
                // so top/bottom bevel faces never bloat vertically.
                for p in &mut m.positions {
                    let radial = Vec3::new(p.x, 0.0, p.z).normalize_or_zero();
                    *p += radial * belt_offset;
                }
            }
            _ => {}
        }
    }

    model.meshes.extend(skin_parts);

    Ok(extra.iter().any(|b| b.name.starts_with("cape_")))
}

/// Forward airspeed (m/s) for a baked gait clip name (for cape cloth swing).
fn gait_speed(name: &str) -> f32 {
    let n = name.to_ascii_lowercase();
    if n.contains("sprint") {
        6.5
    } else if n.contains("run") {
        4.5
    } else if n.contains("jog") {
        3.2
    } else if n.contains("crouch") && n.contains("walk") {
        0.8
    } else if n.contains("walk") {
        1.4
    } else {
        0.0
    }
}

/// Runs `actors_engine::cape::swing_cape` across every baked and procedural
/// clip on `model` (if cape bones are present).
fn swing_all_clips(model: &mut AnimatedModel) {
    let Some(rig) = CapeRig::of(model) else {
        return;
    };
    let winds: Vec<Vec3> = model
        .clips
        .iter()
        .map(|clip| match clip.name.as_str() {
            "fly" => Vec3::new(0.0, 0.99, 0.14) * 14.0,
            "hover" => Vec3::new(0.0, 0.3, 0.6),
            "heroic" => Vec3::new(0.6, 0.0, 2.6),
            "power pose" => Vec3::new(0.8, -0.4, 3.2),
            other => Vec3::Z * gait_speed(other),
        })
        .collect();
    for (i, travel) in winds.into_iter().enumerate() {
        swing_cape(
            model,
            &rig,
            i,
            CapeWind {
                travel,
                root_motion: false,
            },
        );
    }
}

// ------------------------------------------------------------------ main MetaHuman hero builder

fn glb_limits() -> EngineLimits {
    EngineLimits {
        max_gltf_buffer_bytes: 256 * 1024 * 1024,
        ..EngineLimits::default()
    }
}

/// Resolves which garment ids from `preset` to attach for `config`.
fn resolve_garments(preset: &PresetEntry, config: &CharacterConfig) -> Vec<String> {
    let available: BTreeSet<&str> = preset.garments.iter().map(String::as_str).collect();
    let mut chosen: Vec<String> = Vec::new();
    for g in &config.outfit {
        if available.contains(g.as_str()) && !chosen.contains(g) {
            chosen.push(g.clone());
        }
    }
    let has_body_cover = chosen
        .iter()
        .any(|g| BODY_GARMENT_HINTS.iter().any(|h| g.contains(h)));
    if !has_body_cover {
        for &fallback in DEFAULT_HERO_GARMENTS {
            if available.contains(fallback) && !chosen.contains(&fallback.to_string()) {
                chosen.push(fallback.to_string());
                if chosen.len() >= 3 && fallback != "tights" && fallback != "cuffed-boots" {
                    break;
                }
            }
        }
        if chosen.is_empty() {
            if let Some(first) = preset.garments.first() {
                chosen.push(first.clone());
            }
        }
    }
    chosen
}

fn join_rel(dir: &str, file: &str) -> String {
    let d = dir.trim_end_matches('/');
    if d.is_empty() {
        file.to_string()
    } else {
        format!("{d}/{file}")
    }
}

fn resolve_groom_rel(
    source: &MetaHumanSource,
    grooms_dir: &str,
    kind: &str,
    id: &str,
) -> Option<String> {
    let direct = join_rel(grooms_dir, &format!("{id}.glb"));
    if source.has_file(&direct) {
        return Some(direct);
    }
    let nested = join_rel(grooms_dir, &format!("{kind}/{id}.glb"));
    if source.has_file(&nested) {
        return Some(nested);
    }
    None
}

fn pick_groom<'a>(
    override_id: Option<&str>,
    available: &'a [String],
    fallback_key: Option<&str>,
    default_first: bool,
) -> Option<&'a str> {
    if available.is_empty() {
        return None;
    }
    if let Some(ov) = override_id {
        if ov.is_empty() || ov.eq_ignore_ascii_case("none") {
            return None;
        }
        if let Some(found) = available.iter().find(|g| g.as_str() == ov) {
            return Some(found.as_str());
        }
    }
    if let Some(key) = fallback_key {
        if key.is_empty() || key.eq_ignore_ascii_case("none") {
            return None;
        }
        if let Some(found) = available.iter().find(|g| g.as_str() == key) {
            return Some(found.as_str());
        }
        let idx = people::name_seed(key) as usize % available.len();
        return Some(available[idx].as_str());
    }
    default_first.then(|| available[0].as_str())
}

/// Classic dense 1950s superhero hairstyles used for `Auto` hair selection when
/// a hero's MakeHuman hair id is unmapped (avoids alphabetically-first thin
/// `Hair_S_AfroFade` unless explicitly requested).
const CLASSIC_MALE_HAIR: &[&str] = &[
    "Hair_S_Clean",
    "Hair_S_SlickBack",
    "Hair_S_SideSweptFringe",
    "Hair_S_Casual",
];
const CLASSIC_FEMALE_HAIR: &[&str] = &[
    "Hair_M_BobStraight",
    "Hair_L_Straight",
    "Hair_M_BobBangs",
    "Hair_M_Layered",
];

/// Maps MakeHuman hair ids (e.g. `"hair-short-slick"`, `"ponytail01"`, `"bob"`)
/// to semantically matching MetaHuman hair grooms before falling back to classic
/// 1950s superhero styles (`Hair_S_Clean`/`Hair_S_SlickBack` for male,
/// `Hair_M_BobStraight`/`Hair_L_Straight` for female).
pub fn pick_hair_groom<'a>(
    override_id: Option<&str>,
    available: &'a [String],
    fallback_key: Option<&str>,
    female: bool,
) -> Option<&'a str> {
    if available.is_empty() {
        return None;
    }
    if let Some(ov) = override_id {
        if ov.is_empty() || ov.eq_ignore_ascii_case("none") {
            return None;
        }
        if let Some(found) = available.iter().find(|g| g.as_str() == ov) {
            return Some(found.as_str());
        }
    }
    let key = fallback_key?;
    if key.is_empty() || key.eq_ignore_ascii_case("none") {
        return None;
    }
    if let Some(found) = available.iter().find(|g| g.as_str() == key) {
        return Some(found.as_str());
    }
    let lower = key.to_ascii_lowercase();
    let pool: Vec<&str> = if lower.contains("afro") {
        // Keep dense AfroCurly for female afro ids; never auto-pick sparse
        // Hair_S_AfroFade unless the player explicitly selects it in the picker.
        available
            .iter()
            .map(String::as_str)
            .filter(|g| g.contains("Afro") && !g.contains("AfroFade"))
            .collect()
    } else if lower.contains("curly") {
        available
            .iter()
            .map(String::as_str)
            .filter(|g| g.contains("Curly") && !g.contains("AfroFade"))
            .collect()
    } else if lower.contains("ponytail") {
        available
            .iter()
            .map(String::as_str)
            .filter(|g| g.contains("Ponytail") || g.contains("Updo") || g.contains("SweptUp"))
            .collect()
    } else if lower.contains("bob") {
        available
            .iter()
            .map(String::as_str)
            .filter(|g| g.contains("Bob"))
            .collect()
    } else if lower.contains("braid") || lower.contains("bun") || lower.contains("updo") {
        available
            .iter()
            .map(String::as_str)
            .filter(|g| g.contains("Updo") || g.contains("SweptUp") || g.contains("Ponytail"))
            .collect()
    } else if lower.contains("long") {
        available
            .iter()
            .map(String::as_str)
            .filter(|g| (g.contains("_L_") || g.contains("Layered")) && !g.contains("Afro"))
            .collect()
    } else if lower.contains("slick") || lower.contains("back") {
        available
            .iter()
            .map(String::as_str)
            .filter(|g| g.contains("Slick") || g.contains("Swept") || g.contains("Clean"))
            .collect()
    } else if lower.contains("short") || lower.contains("buzz") || lower.contains("pixie") {
        available
            .iter()
            .map(String::as_str)
            .filter(|g| g.contains("_S_") && !g.contains("Afro"))
            .collect()
    } else {
        Vec::new()
    };
    let choices: Vec<&str> = if !pool.is_empty() {
        pool
    } else {
        let preferred = if female {
            CLASSIC_FEMALE_HAIR
        } else {
            CLASSIC_MALE_HAIR
        };
        let classic: Vec<&str> = preferred
            .iter()
            .filter_map(|&want| {
                available
                    .iter()
                    .find(|g| g.as_str() == want)
                    .map(String::as_str)
            })
            .collect();
        if !classic.is_empty() {
            classic
        } else {
            let non_afro: Vec<&str> = available
                .iter()
                .map(String::as_str)
                .filter(|g| !g.contains("AfroFade"))
                .collect();
            if !non_afro.is_empty() {
                non_afro
            } else {
                available.iter().map(String::as_str).collect()
            }
        }
    };
    let idx = people::name_seed(key) as usize % choices.len();
    Some(choices[idx])
}

// ------------------------------------------------------------------ texture memory & wearing order

type MapCacheKey = (u64, u32, u32, u32, bool, bool, u8);
static MAP_CACHE: Mutex<BTreeMap<MapCacheKey, AlbedoMap>> = Mutex::new(BTreeMap::new());
const MAP_CACHE_LIMIT: usize = 512;

fn is_alpha_groom_mat(mat: &str) -> bool {
    matches!(mat, "hair" | "eyebrows" | "beard" | "mustache" | "lashes")
}

/// Fills transparent texels' RGB (`a < 128`) with the average RGB of opaque
/// strand texels (`a >= 128`) so bilinear sampling and GPU mipmaps never bleed
/// dark/black background texels into hair, brow, beard, or lash cards.
pub fn bleed_transparent_rgb(map: &mut AlbedoMap) {
    let mut sum = [0u64; 3];
    let mut count = 0u64;
    for px in map.rgba.as_chunks::<4>().0 {
        if px[3] >= 128 {
            sum[0] += px[0] as u64;
            sum[1] += px[1] as u64;
            sum[2] += px[2] as u64;
            count += 1;
        }
    }
    let fill = [
        sum[0].checked_div(count).map_or(210, |v| v as u8),
        sum[1].checked_div(count).map_or(210, |v| v as u8),
        sum[2].checked_div(count).map_or(210, |v| v as u8),
    ];
    let mut out = map.rgba.to_vec();
    for px in out.as_chunks_mut::<4>().0 {
        if px[3] < 128 {
            px[0] = fill[0];
            px[1] = fill[1];
            px[2] = fill[2];
        }
    }
    map.rgba = out.into();
}

/// Re-binarizes MASK alpha on downscaled hair/brow/beard cards so surviving
/// strands have `a = 255` (`1.0 >= 0.999`). That ensures Engine's depth prepass
/// (`fs_depth`) writes depth for hair strands (preventing title-screen DoF from
/// blurring sky over the hair) and prevents hashed-alpha checkerboard dithering.
pub fn binarize_mask_alpha(map: &mut AlbedoMap, threshold: u8) {
    let mut out = map.rgba.to_vec();
    for px in out.as_chunks_mut::<4>().0 {
        px[3] = if px[3] >= threshold { 255 } else { 0 };
    }
    map.rgba = out.into();
}

/// Horizontally dilates vertical hair card strands by `radius` texels along X
/// (preserving vertical root-to-tip taper along Y), copying the nearest opaque
/// strand's RGB shading. MetaHuman hair atlases pack 1–2 px flyaway strands
/// vertically; thickening them horizontally keeps `a = 1.0` across GPU mip
/// levels 1–2 so Engine's depth prepass and hashed alpha render rich, solid
/// hair locks instead of a sparse dithered halo.
pub fn dilate_hair_strands_x(map: &mut AlbedoMap, radius: usize) {
    if radius == 0 || map.width == 0 || map.height == 0 {
        return;
    }
    let (w, h) = (map.width as usize, map.height as usize);
    let src = &map.rgba;
    let mut out = src.to_vec();
    for y in 0..h {
        let row = y * w;
        for x in 0..w {
            let idx = (row + x) * 4;
            if src[idx + 3] >= 128 {
                continue;
            }
            // Search outward symmetrically for the nearest opaque strand texel.
            for d in 1..=radius {
                if x >= d {
                    let li = (row + x - d) * 4;
                    if src[li + 3] >= 128 {
                        out[idx..idx + 3].copy_from_slice(&src[li..li + 3]);
                        out[idx + 3] = 255;
                        break;
                    }
                }
                if x + d < w {
                    let ri = (row + x + d) * 4;
                    if src[ri + 3] >= 128 {
                        out[idx..idx + 3].copy_from_slice(&src[ri..ri + 3]);
                        out[idx + 3] = 255;
                        break;
                    }
                }
            }
        }
    }
    map.rgba = out.into();
}

/// Halves `map` (2x2 box filter) repeatedly until `max(width, height) <= max_dim`.
/// When `preserve_alpha_coverage` is true, alpha preserves sparse card strand
/// density (`avg.max((avg + max_alpha * 3) / 4)`) so thin hair/lash strands stay
/// solid and opaque instead of collapsing under mipmapping and hashed alpha.
pub fn halve_map_to_max(map: &mut AlbedoMap, max_dim: u32, preserve_alpha_coverage: bool) {
    while (map.width > max_dim || map.height > max_dim) && map.width >= 2 && map.height >= 2 {
        let (w, h) = (map.width / 2, map.height / 2);
        let src = map.width as usize;
        let mut out = vec![0u8; (w * h * 4) as usize];
        for y in 0..h as usize {
            for x in 0..w as usize {
                let dst_i = (y * w as usize + x) * 4;
                for c in 0..3 {
                    let at = |dx: usize, dy: usize| {
                        map.rgba[((y * 2 + dy) * src + x * 2 + dx) * 4 + c] as u32
                    };
                    let sum = at(0, 0) + at(1, 0) + at(0, 1) + at(1, 1);
                    out[dst_i + c] = ((sum + 2) / 4) as u8;
                }
                let a = |dx: usize, dy: usize| {
                    map.rgba[((y * 2 + dy) * src + x * 2 + dx) * 4 + 3] as u32
                };
                let (a0, a1, a2, a3) = (a(0, 0), a(1, 0), a(0, 1), a(1, 1));
                let avg = (a0 + a1 + a2 + a3 + 2) / 4;
                let max_a = a0.max(a1).max(a2).max(a3);
                let alpha = if preserve_alpha_coverage {
                    avg.max((avg + max_a * 3) / 4)
                } else {
                    avg
                };
                out[dst_i + 3] = alpha.min(255) as u8;
            }
        }
        *map = AlbedoMap {
            width: w,
            height: h,
            rgba: out.into(),
        };
    }
}

fn cached_prepare_map(
    map: &mut AlbedoMap,
    max_dim: u32,
    preserve_alpha_coverage: bool,
    bleed_rgb: bool,
    dilate_x: u8,
) {
    let needs_scale = map.width > max_dim || map.height > max_dim;
    if !needs_scale && !bleed_rgb && dilate_x == 0 {
        return;
    }
    let key = (
        map.rgba.content_hash(),
        map.width,
        map.height,
        max_dim,
        preserve_alpha_coverage,
        bleed_rgb,
        dilate_x,
    );
    {
        let guard = MAP_CACHE.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(hit) = guard.get(&key) {
            *map = hit.clone();
            return;
        }
    }
    if bleed_rgb {
        bleed_transparent_rgb(map);
    }
    if needs_scale {
        halve_map_to_max(map, max_dim, preserve_alpha_coverage);
    }
    if preserve_alpha_coverage {
        binarize_mask_alpha(map, 80);
        if dilate_x > 0 {
            dilate_hair_strands_x(map, dilate_x as usize);
        }
    }
    let mut guard = MAP_CACHE.lock().unwrap_or_else(|e| e.into_inner());
    if guard.len() >= MAP_CACHE_LIMIT {
        guard.clear();
    }
    guard.insert(key, map.clone());
}

/// Caps MetaHuman texture maps by character role, sharing processed `Arc`
/// buffers across heroes and Hero Hall `NpcHero`s so five NPCs never blow up
/// RAM/VRAM, and prepares alpha-card grooms (RGB bleed + strand-preserving
/// 512 px reduction + horizontal strand dilation) so hair cards render rich
/// and solid without a wispy halo.
fn downscale_mesh_maps(mesh: &mut SkinMesh, who: &Who) {
    let is_npc = matches!(who, Who::NpcHero(_));
    let alpha_groom = is_alpha_groom_mat(&mesh.material);
    let is_scalp = mesh.material == "scalp";
    let max_dim = if is_npc {
        NPC_HERO_MAP_MAX
    } else {
        HERO_MAP_MAX
    };
    if let Some(albedo) = mesh.albedo.as_mut() {
        if alpha_groom {
            let dilate_x = match mesh.material.as_str() {
                "hair" => 3,
                "eyebrows" | "beard" | "mustache" => 1,
                _ => 0,
            };
            cached_prepare_map(albedo, GROOM_MAP_MAX.min(max_dim), true, true, dilate_x);
        } else if is_scalp {
            cached_prepare_map(albedo, max_dim, false, true, 0);
        } else {
            cached_prepare_map(albedo, max_dim, false, false, 0);
        }
    }
    for map in [
        mesh.maps.normal.as_mut(),
        mesh.maps.orm.as_mut(),
        mesh.maps.emissive.as_mut(),
    ]
    .into_iter()
    .flatten()
    {
        cached_prepare_map(map, max_dim, false, false, 0);
    }
}

fn is_footwear(id: &str) -> bool {
    id.contains("boot") || id.contains("shoe") || id.contains("sneaker")
}

fn is_glove(id: &str) -> bool {
    id.contains("glove")
}

fn is_torso_garment(id: &str) -> bool {
    !is_footwear(id)
        && !is_glove(id)
        && !matches!(
            id,
            "briefs"
                | "future-shorts"
                | "future-trousers"
                | "wool-pants"
                | "skirt"
                | "future-belt"
                | "future-cuffs"
        )
        && BODY_GARMENT_HINTS.iter().any(|h| id.contains(h))
}

fn is_waist_garment(id: &str) -> bool {
    !is_footwear(id) && !is_glove(id) && BODY_GARMENT_HINTS.iter().any(|h| id.contains(h))
}

/// Strips triangles from `mesh` whose three corner vertices all have `y < y_cut`.
/// Used to remove the toes of the tights inside worn boots.
pub fn strip_triangles_below_y(mesh: &mut SkinMesh, y_cut: f32) {
    let n = mesh.positions.len();
    let below = |v: u32| (v as usize) < n && mesh.positions[v as usize].y < y_cut;
    let mut kept = Vec::with_capacity(mesh.indices.len());
    for tri in mesh.indices.as_chunks::<3>().0 {
        if !(below(tri[0]) && below(tri[1]) && below(tri[2])) {
            kept.extend_from_slice(tri);
        }
    }
    mesh.indices = kept.into();
}

/// The place of a garment in the order clothes are put on: higher lies further
/// out. Every pair that can be worn together and meets on the body gets two
/// different numbers, because garments at the same height cross each other.
/// `0.0` for what lies on no other garment (hats, glasses).
///
/// Long gloves go over shirt sleeves and tights, under jackets and coats;
/// boots go over trouser legs, low shoes under them; skirts hang over boots.
pub fn wearing_order(gid: &str, info: Option<&ExportGarmentInfo>, worn: &[String]) -> f32 {
    let hides_body = info.is_some_and(|i| !i.hides_body_vertices.is_empty());
    let covers = |hints: &[&str]| hints.iter().any(|h| gid.contains(h));
    if !hides_body && !covers(BODY_GARMENT_HINTS) {
        return 0.0;
    }
    let over_tights = worn.iter().any(|g| g == "tights");
    match gid {
        // The superhero's trunks: over the tights.
        "briefs" if over_tights => 1.2,
        "briefs" => 1.0,
        "tights" => 1.1,
        "longsleeve" => 1.6,
        "future-trousers" => 1.65,
        "worksuit" => 1.75,
        "future-shorts" => 1.8,
        "tank-top" => 1.85,
        "future-vest" => 2.1,
        "fisherman-sweater" => 2.4,
        "jacket-jeans" => 2.45,
        "skirt" => 2.8,
        "gauntlet-gloves" => 2.75,
        "blouse-pencil-skirt" | "halter-midi" | "shift-dress" => 2.85,
        "future-mantle" => 2.9,
        "future-cuffs" => 3.2,
        "future-bolero" => 3.3,
        "future-belt" => 3.5,
        // Whatever else a pack may bring, by what it is.
        _ if is_glove(gid) => 2.2,
        _ if covers(&["shoe", "sneaker", "ankle-boot"]) => 1.3,
        _ if is_footwear(gid) => 2.6,
        _ if covers(&["pants", "trousers"]) => 1.7,
        _ if covers(&["coat"]) => info.map_or(4.5, |i| i.layer.max(4.5)),
        _ if covers(&["suit"]) => 2.5,
        _ if covers(&["dress", "gown"]) => 2.85,
        _ => info.map(|i| i.layer).filter(|&l| l > 0.0).unwrap_or(1.5),
    }
}

/// Resolves active `face:*` morph target weights present on `model`.
fn resolve_initial_morphs(
    model: &AnimatedModel,
    mh_look: Option<&MetaHumanLook>,
) -> Vec<(String, f32)> {
    let Some(mh) = mh_look else {
        return Vec::new();
    };
    let clean = mh.sanitized();
    let mut out = Vec::new();
    for target in &model.morph_targets {
        let short = target.strip_prefix("face:").unwrap_or(target);
        if let Some(&w) = clean.face.get(target).or_else(|| clean.face.get(short)) {
            if w.abs() >= 1e-4 {
                out.push((target.clone(), w));
            }
        }
    }
    out
}

/// How near (metres) the hem of a top or a skirt the cloth under it stays whole.
const HEM_MARGIN: f32 = 0.045;

/// Points by grid cell, to ask whether any lies near.
struct Near {
    cells: std::collections::HashMap<[i32; 3], Vec<Vec3>>,
}

impl Near {
    fn cell(p: Vec3) -> [i32; 3] {
        (p / HEM_MARGIN).floor().as_ivec3().to_array()
    }

    fn of(points: impl Iterator<Item = Vec3>) -> Self {
        let mut cells: std::collections::HashMap<[i32; 3], Vec<Vec3>> = Default::default();
        for p in points {
            cells.entry(Self::cell(p)).or_default().push(p);
        }
        Self { cells }
    }

    /// Whether one of the points lies within [`HEM_MARGIN`] of `p`.
    fn any(&self, p: Vec3) -> bool {
        let [x, y, z] = Self::cell(p);
        (-1..=1).any(|i| {
            (-1..=1).any(|j| {
                (-1..=1).any(|k| {
                    let cell = self.cells.get(&[x + i, y + j, z + k]);
                    cell.is_some_and(|c| c.iter().any(|q| q.distance(p) < HEM_MARGIN))
                })
            })
        })
    }
}

/// An open edge shorter than this (metres across) is a seam or a stray hole in
/// the garment, no hem, neck or arm hole.
const LEAST_OPENING: f32 = 0.14;

/// The points of a mesh's openings: hem, neck, arm holes.
fn rim_points(mesh: &SkinMesh) -> Vec<Vec3> {
    // Points split for their texture count as one.
    let key = |v: u32| {
        let p = mesh.positions[v as usize] * 1e4;
        p.round().as_ivec3().to_array()
    };
    let mut sides: BTreeMap<_, u32> = BTreeMap::new();
    for t in mesh.indices.as_chunks::<3>().0 {
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            let (a, b) = (key(a), key(b));
            *sides.entry((a.min(b), a.max(b))).or_default() += 1;
        }
    }
    let mut next: BTreeMap<[i32; 3], Vec<[i32; 3]>> = BTreeMap::new();
    for ((a, b), _) in sides.into_iter().filter(|(_, n)| *n == 1) {
        next.entry(a).or_default().push(b);
        next.entry(b).or_default().push(a);
    }
    // Edge by edge round each opening.
    let mut rims = Vec::new();
    while let Some((start, first)) = next.pop_first() {
        let mut open = first;
        let mut edge = vec![start];
        while let Some(p) = open.pop() {
            if let Some(more) = next.remove(&p) {
                edge.push(p);
                open.extend(more);
            }
        }
        let edge: Vec<Vec3> = (edge.into_iter())
            .map(|p| Vec3::from(p.map(|x| x as f32)) * 1e-4)
            .collect();
        let low = edge.iter().copied().fold(Vec3::INFINITY, Vec3::min);
        let high = edge.iter().copied().fold(Vec3::NEG_INFINITY, Vec3::max);
        if (high - low).length() >= LEAST_OPENING {
            rims.extend(edge);
        }
    }
    rims
}

/// Puts back the cloth that dressing left out right under the hem of a top or
/// a skirt. Dressing leaves cloth out where it would come through and is
/// covered in every pose it looks at; at a hem the next pose uncovers it, and
/// then one looks through a hole into the hero. A little cloth over a hem is
/// the lesser fault. Under gloves and boots nothing slips free: it stays out.
fn mend_hems(model: &mut AnimatedModel, garments: &[(String, AnimatedModel, f32)]) {
    let snug = |id: &str| is_glove(id) || is_footwear(id);
    let find = |model: &AnimatedModel, m: &SkinMesh| {
        let same =
            |x: &SkinMesh| x.material == m.material && x.positions.len() == m.positions.len();
        model.meshes.iter().position(same)
    };
    /// A garment as it lies on the body now, with all its faces.
    struct Worn {
        order: f32,
        snug: bool,
        points: Vec<Vec3>,
        rim: Vec<Vec3>,
    }
    let mut worn: Vec<Worn> = Vec::new();
    for (id, garment, order) in garments {
        for m in &garment.meshes {
            let Some(at) = find(model, m) else { continue };
            let mut whole = model.meshes[at].clone();
            whole.indices = m.indices.clone();
            worn.push(Worn {
                order: *order,
                snug: snug(id),
                rim: rim_points(&whole),
                points: whole.positions.to_vec(),
            });
        }
    }
    for (id, garment, order) in garments {
        if snug(id) {
            continue;
        }
        // Per hem over this garment: the hem, and what else lies between them
        // (that shows there, not this) or holds this in place.
        let hems: Vec<(Near, Near)> = worn
            .iter()
            .filter(|w| w.order > *order && !w.snug)
            .map(|hem| {
                let between = worn
                    .iter()
                    .filter(|w| w.order > *order && (w.snug || w.order < hem.order));
                (
                    Near::of(hem.rim.iter().copied()),
                    Near::of(between.flat_map(|w| w.points.iter().copied())),
                )
            })
            .collect();
        for m in &garment.meshes {
            let Some(at) = find(model, m) else { continue };
            let mesh = &mut model.meshes[at];
            let shown: BTreeSet<[u32; 3]> =
                mesh.indices.as_chunks::<3>().0.iter().copied().collect();
            let mut indices = mesh.indices.to_vec();
            for t in m.indices.as_chunks::<3>().0 {
                let p = t.map(|v| mesh.positions[v as usize]);
                let near = |to: &Near| p.iter().any(|p| to.any(*p));
                if !shown.contains(t)
                    && hems
                        .iter()
                        .any(|(hem, between)| near(hem) && !near(between))
                {
                    indices.extend_from_slice(t);
                }
            }
            mesh.indices = indices.into();
        }
    }
}

/// Clips a dressed hero is checked in while dressing, at [`DRESS_STEPS`] times
/// each: what still comes through an outer garment there is left out.
const DRESS_CLIPS: [&str; 11] = [
    "idle",
    "walk",
    "sprint",
    "fight stance",
    "punch cross",
    "fly",
    "heroic",
    "hover",
    "power pose",
    "talk",
    "dance",
];
const DRESS_STEPS: usize = 3;

/// A lock that a panic elsewhere does not take down with it.
fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// The dressers of the bodies dressed so far, by preset (and NPC or not: their
/// maps are smaller). Each keeps what it worked out per garment and per pair,
/// so a new outfit in the hero creator is quick. Bounded: two presets, twice.
static DRESSERS: Mutex<BTreeMap<String, Arc<Mutex<Dresser>>>> = Mutex::new(BTreeMap::new());

/// Puts `garments` (id, model, [`wearing_order`]) on `body`, which `key` names.
fn dress_garments(
    key: &str,
    body: AnimatedModel,
    garments: &[(String, AnimatedModel, f32)],
    cloth_motion: bool,
) -> Result<AnimatedModel, String> {
    let clips = body.clips.clone();
    let known = lock(&DRESSERS).get(key).cloned();
    let dresser = match known {
        Some(d) => d,
        None => {
            let mut posed = body;
            // Flying and the heroic stance bend a hero furthest: check in them too.
            poses::add_hero_clips(&mut posed).map_err(|e| format!("metahuman clips: {e}"))?;
            let checked: Vec<&str> = DRESS_CLIPS
                .into_iter()
                .filter(|c| posed.find_clip(c).is_some())
                .collect();
            let style = DressStyle::skin(&["skin_body", "head"]).checked_in(&checked, DRESS_STEPS);
            let made = Dresser::new(Arc::new(posed), style).map_err(|e| e.to_string())?;
            let made = Arc::new(Mutex::new(made));
            // Two heroes built at once may both get here: the first one stays.
            lock(&DRESSERS)
                .entry(key.to_string())
                .or_insert(made)
                .clone()
        }
    };
    let coat = garments.iter().any(|(id, ..)| id.contains("coat"));
    let list: Vec<Garment> = garments
        .iter()
        .map(|(id, model, order)| {
            let g = Garment::new(id, model, *order);
            // (The open coat has holes and hangs open: one sees what is under it.)
            if id.contains("belt") || id == "open-coat" {
                g.strap()
            } else if !cloth_motion
                || is_footwear(id)
                || is_glove(id)
                || (coat && !id.contains("coat"))
            {
                // (Under a coat nothing swings: it would come out through it.)
                g.rigid()
            } else {
                g
            }
        })
        .collect();
    let (mut model, _) = lock(&dresser)
        .dress_garments(&list)
        .map_err(|e| e.to_string())?;
    mend_hems(&mut model, garments);
    // The game's own clips go on last, once the cape's bones are there.
    model.clips = clips;
    Ok(model)
}

/// Builds a MetaHuman hero (or NPC hero) from `catalog`, attaching garments,
/// grooms, procedural Hero Costume Kit parts, glowing eyes, HeroWorld clips,
/// and cape cloth swing.
pub fn build_metahuman(
    catalog: &MetaHumanCatalog,
    who: &Who,
    config: &CharacterConfig,
    mh_look: Option<&MetaHumanLook>,
) -> Result<Built, String> {
    let female = config.body.gender < 0.5;
    let preset = catalog
        .preset_for(mh_look, female)
        .ok_or_else(|| "metahuman catalog has no presets".to_string())?;
    let preset_female = preset.entry.gender.eq_ignore_ascii_case("f");
    let limits = glb_limits();

    let mut model = catalog
        .source
        .load_animated_model(&preset.entry.character, &limits)?;
    for mesh in &mut model.meshes {
        downscale_mesh_maps(mesh, who);
    }

    // 1. Garments: loaded, tinted, and dressed onto the body in their wearing
    //    order by Engine, so each follows the skin and stays outside what is
    //    under it.
    let mut styled_garment_mats: BTreeSet<String> = BTreeSet::new();
    let mut clearance = CostumeClearance::default();
    let mut dressed: Vec<(String, AnimatedModel, f32)> = Vec::new();
    let garments = resolve_garments(&preset.entry, config);
    let mut loose: Vec<AnimatedModel> = Vec::new();
    let mut hidden_body: BTreeSet<u32> = BTreeSet::new();
    let mut body_verts: Option<u32> = None;
    let mut boot_top: Option<f32> = None;
    for gid in &garments {
        let file = |ext: &str| join_rel(&preset.entry.garments_dir, &format!("{gid}.{ext}"));
        if !catalog.source.has_file(&file("glb")) {
            continue;
        }
        let info: Option<ExportGarmentInfo> = catalog
            .source
            .read_string(&file("json"))
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok());
        let mut garment = match catalog.source.load_animated_model(&file("glb"), &limits) {
            Ok(g) => g,
            Err(e) => {
                eprintln!("metahuman garment {gid} skipped: {e}");
                continue;
            }
        };
        for m in &mut garment.meshes {
            downscale_mesh_maps(m, who);
            // Hems cut along the body's triangles end in a zigzag.
            even_rims(m);
        }
        // One sees the foot in a strapped shoe.
        let closed_shoe = is_footwear(gid) && gid != "t-bar-shoes";
        if let Some(i) = &info {
            body_verts = body_verts.or(i.body_vertex_count);
            // (Not under loose legs and skirts: they swing clear of the skin.)
            if is_glove(gid) || closed_shoe || gid == "tights" {
                hidden_body.extend(i.hides_body_vertices.iter().copied());
            }
        }
        if closed_shoe {
            let heights = garment.meshes.iter().flat_map(|m| m.positions.iter());
            boot_top = heights
                .map(|p| p.y)
                .fold(boot_top, |top, y| Some(top.map_or(y, |t: f32| t.max(y))));
        }
        style_garment_meshes(&mut garment.meshes, gid, info.as_ref(), config);
        styled_garment_mats.extend(garment.meshes.iter().map(|m| m.material.clone()));
        if is_torso_garment(gid) {
            clearance.torso_offset = GARMENT_CLEARANCE;
        }
        if is_waist_garment(gid) {
            clearance.waist_offset = GARMENT_CLEARANCE;
        }
        let order = wearing_order(gid, info.as_ref(), &garments);
        if order > 0.0 {
            dressed.push((gid.clone(), garment, order));
        } else {
            loose.push(garment);
        }
    }
    // The whole skin's faces: the costume kit samples the body it lies on,
    // also where clothes cover it.
    let whole_skin: Vec<_> = model.meshes.iter().map(|m| m.indices.clone()).collect();
    if !dressed.is_empty() {
        let npc = matches!(who, Who::NpcHero(_));
        let key = format!(
            "{}|{}|{npc}",
            catalog.source.cache_key().display(),
            preset.entry.id
        );
        model = dress_garments(&key, model, &dressed, config.cloth_motion)?;
    }
    // Dressing leaves cloth near an opening drawn. A glove's and a boot's inside
    // is never seen: the skin the garments themselves name goes as well, and the
    // feet of the tights in boots.
    for mesh in &mut model.meshes {
        if mesh.material == "skin_body" {
            strip_hidden_body_triangles(mesh, &hidden_body, body_verts);
        } else if mesh.material == "tights" {
            if let Some(top) = boot_top {
                strip_triangles_below_y(mesh, (top - 0.045).clamp(0.08, 0.28));
            }
        }
    }
    for hat in &loose {
        if let Err(e) = model.attach_meshes(hat) {
            eprintln!("metahuman accessory attach skipped: {e}");
        }
    }

    // 2. Grooms: hair, eyebrows, beard, mustache (hair & brows skipped under cowl).
    let hides_hair = costume_hides_hair(Some(&config.costume.parts()));
    let hair_hex = config.hair_color.as_deref();
    let groom_picks: [(&str, Option<&str>); 4] = [
        (
            "hair",
            if hides_hair {
                None
            } else {
                pick_hair_groom(
                    mh_look.and_then(|m| m.hair.as_deref()),
                    &preset.entry.grooms.hair,
                    config.hair.as_deref(),
                    preset_female,
                )
            },
        ),
        (
            "eyebrows",
            if hides_hair {
                None
            } else {
                pick_groom(
                    mh_look.and_then(|m| m.eyebrows.as_deref()),
                    &preset.entry.grooms.eyebrows,
                    config.brows.as_deref(),
                    true,
                )
            },
        ),
        (
            "beard",
            pick_groom(
                mh_look.and_then(|m| m.beard.as_deref()),
                &preset.entry.grooms.beard,
                (config.beard != "none" && !config.beard.is_empty())
                    .then_some(config.beard.as_str()),
                false,
            ),
        ),
        (
            "mustache",
            pick_groom(
                mh_look.and_then(|m| m.mustache.as_deref()),
                &preset.entry.grooms.mustache,
                (config.beard == "mustache").then_some("mustache"),
                false,
            ),
        ),
    ];
    for (kind, picked) in groom_picks {
        let Some(gid) = picked else { continue };
        let Some(rel) = resolve_groom_rel(&catalog.source, &preset.entry.grooms_dir, kind, gid)
        else {
            continue;
        };
        let mut groom = match catalog.source.load_animated_model(&rel, &limits) {
            Ok(g) => g,
            Err(e) => {
                eprintln!("metahuman groom {kind}/{gid} skipped: {e}");
                continue;
            }
        };
        tint_groom_meshes(&mut groom.meshes, kind, hair_hex);
        for m in &mut groom.meshes {
            downscale_mesh_maps(m, who);
        }
        if let Err(e) = model.attach_meshes(&groom) {
            eprintln!("metahuman groom {kind}/{gid} attach skipped: {e}");
        }
    }

    // 3. Active face morph weights (resolved after grooms merge morph targets).
    let initial_morphs = resolve_initial_morphs(&model, mh_look);

    // 4. Procedural Hero Costume Kit, on the whole skin: emblems, belts and
    //    capes sample the full torso and head, not what the clothes left of it.
    let mut shown = Vec::with_capacity(whole_skin.len());
    for (mesh, whole) in model.meshes.iter_mut().zip(whole_skin) {
        shown.push(std::mem::replace(&mut mesh.indices, whole));
    }
    let caped = attach_hero_costume_with_clearance(&mut model, config, &initial_morphs, clearance)?;
    for (mesh, shown) in model.meshes.iter_mut().zip(shown) {
        mesh.indices = shown;
    }

    // 5. Eyes & surface looks across all meshes.
    configure_eyes(&mut model, config);
    let eye_glow = config.eye_glow as f32;
    for mesh in &mut model.meshes {
        // Keep explicit garment/costume finishes, scalp, and glowing/repaired eyes.
        if mesh.material == "eyeL"
            || mesh.material == "eyeR"
            || mesh.material == "scalp"
            || styled_garment_mats.contains(&mesh.material)
            || matches!(
                mesh.material.as_str(),
                "cape" | "cape-lining" | "mask" | "belt" | "buckle" | "emblem" | "emblem-rim"
            )
        {
            continue;
        }
        mesh.maps.look = people::surface_look_for(&mesh.material, &mesh.maps, eye_glow);
    }

    // 6. Procedural HeroWorld clips on the MetaHuman GAME_JOINTS rig.
    poses::add_hero_clips(&mut model).map_err(|e| format!("metahuman {who:?} clips: {e}"))?;

    // 7. Bake cape cloth swing on all clips (baked + procedural hero clips).
    if caped {
        swing_all_clips(&mut model);
    }

    Ok(Built {
        who: who.clone(),
        model: Arc::new(model),
        walk: "walk".into(),
        sits: false,
        stride: people::stride_of(config.youth),
        initial_morphs,
    })
}

// ------------------------------------------------------------------ CI-safe unit tests (no Epic assets)

#[cfg(test)]
mod tests {
    use super::*;
    use engine::anim::{AnimationClip, JointChannels, QuatTrack, Skeleton, Vec3Track};
    use glam::Quat;

    /// Synthetic 84-joint `GAME_JOINTS` skeleton matching MetaHuman's exported
    /// game rig (5-spine, 2-neck, head + FACIAL_* eyes/jaw, full arms/hands/
    /// fingers, twists, legs/feet), with a closed body + head cylinder mesh.
    fn synthetic_game_joints_model() -> AnimatedModel {
        let mut joints: Vec<(String, Option<usize>, Vec3)> = Vec::new();
        let mut add = |name: &str, parent: Option<usize>, pos: Vec3| -> usize {
            let idx = joints.len();
            joints.push((name.to_string(), parent, pos));
            idx
        };

        let root = add("root", None, Vec3::ZERO);
        let pelvis = add("pelvis", Some(root), Vec3::new(0.0, 0.94, 0.0));
        let s1 = add("spine_01", Some(pelvis), Vec3::new(0.0, 1.04, 0.0));
        let s2 = add("spine_02", Some(s1), Vec3::new(0.0, 1.14, 0.0));
        let s3 = add("spine_03", Some(s2), Vec3::new(0.0, 1.24, 0.0));
        let s4 = add("spine_04", Some(s3), Vec3::new(0.0, 1.34, 0.0));
        let s5 = add("spine_05", Some(s4), Vec3::new(0.0, 1.44, 0.0));
        let n1 = add("neck_01", Some(s5), Vec3::new(0.0, 1.52, 0.0));
        let n2 = add("neck_02", Some(n1), Vec3::new(0.0, 1.58, 0.0));
        let head = add("head", Some(n2), Vec3::new(0.0, 1.65, 0.0));
        add("FACIAL_C_Jaw", Some(head), Vec3::new(0.0, 1.59, 0.08));
        add("FACIAL_L_Eye", Some(head), Vec3::new(0.032, 1.67, 0.09));
        add("FACIAL_R_Eye", Some(head), Vec3::new(-0.032, 1.67, 0.09));

        for (side, sx) in [("l", 1.0f32), ("r", -1.0f32)] {
            let cl = add(
                &format!("clavicle_{side}"),
                Some(s5),
                Vec3::new(sx * 0.08, 1.45, 0.0),
            );
            let ua = add(
                &format!("upperarm_{side}"),
                Some(cl),
                Vec3::new(sx * 0.19, 1.43, 0.0),
            );
            add(
                &format!("upperarm_twist_01_{side}"),
                Some(ua),
                Vec3::new(sx * 0.25, 1.43, 0.0),
            );
            let la = add(
                &format!("lowerarm_{side}"),
                Some(ua),
                Vec3::new(sx * 0.45, 1.43, 0.0),
            );
            add(
                &format!("lowerarm_twist_01_{side}"),
                Some(la),
                Vec3::new(sx * 0.56, 1.43, 0.0),
            );
            let hand = add(
                &format!("hand_{side}"),
                Some(la),
                Vec3::new(sx * 0.70, 1.43, 0.0),
            );
            for (fi, finger) in ["thumb", "index", "middle", "ring", "pinky"]
                .iter()
                .enumerate()
            {
                let fy = 1.43 - fi as f32 * 0.008;
                let mut parent = hand;
                if *finger != "thumb" {
                    parent = add(
                        &format!("{finger}_metacarpal_{side}"),
                        Some(hand),
                        Vec3::new(sx * 0.74, fy, 0.0),
                    );
                }
                for seg in 1..=3 {
                    parent = add(
                        &format!("{finger}_0{seg}_{side}"),
                        Some(parent),
                        Vec3::new(sx * (0.76 + seg as f32 * 0.025), fy, 0.0),
                    );
                }
            }
            let th = add(
                &format!("thigh_{side}"),
                Some(pelvis),
                Vec3::new(sx * 0.10, 0.90, 0.0),
            );
            add(
                &format!("thigh_twist_01_{side}"),
                Some(th),
                Vec3::new(sx * 0.10, 0.72, 0.0),
            );
            let cf = add(
                &format!("calf_{side}"),
                Some(th),
                Vec3::new(sx * 0.10, 0.48, 0.0),
            );
            add(
                &format!("calf_twist_01_{side}"),
                Some(cf),
                Vec3::new(sx * 0.10, 0.30, 0.0),
            );
            let ft = add(
                &format!("foot_{side}"),
                Some(cf),
                Vec3::new(sx * 0.10, 0.08, 0.0),
            );
            add(
                &format!("ball_{side}"),
                Some(ft),
                Vec3::new(sx * 0.10, 0.02, 0.12),
            );
        }

        // Pad to exactly 84 joints (matching GAME_JOINTS).
        while joints.len() < 84 {
            let k = joints.len();
            joints.push((
                format!("twist_extra_{k}"),
                Some(pelvis),
                Vec3::new(0.0, 0.94, 0.0),
            ));
        }
        assert_eq!(joints.len(), 84);

        let n = joints.len();
        let joint_names: Vec<String> = joints.iter().map(|(nm, _, _)| nm.clone()).collect();
        let parents: Vec<Option<usize>> = joints.iter().map(|(_, p, _)| *p).collect();
        let globals: Vec<Mat4> = joints
            .iter()
            .map(|(_, _, pos)| Mat4::from_translation(*pos))
            .collect();
        let inverse_bind: Vec<Mat4> = globals.iter().map(|g| g.inverse()).collect();
        let bind_local: Vec<(Vec3, Quat, Vec3)> = (0..n)
            .map(|i| {
                let local = match parents[i] {
                    Some(p) => globals[p].inverse() * globals[i],
                    None => globals[i],
                };
                let (s, r, t) = local.to_scale_rotation_translation();
                (t, r, s)
            })
            .collect();

        // Build closed body+head cylinder so cape, collar, mask, belt & emblem all cut cleanly.
        let rings = 36usize;
        let segs = 24usize;
        let mut body_pos = Vec::new();
        let mut body_nrm = Vec::new();
        let mut body_uv = Vec::new();
        let mut body_j = Vec::new();
        let mut body_w = Vec::new();
        for iy in 0..=rings {
            let y = 1.76 * iy as f32 / rings as f32;
            let (rx, rz) = if y > 1.56 {
                (0.09, 0.10)
            } else if y > 1.46 {
                (0.06, 0.06)
            } else {
                (0.18, 0.12)
            };
            let bone = if y > 1.58 {
                head as u16
            } else if y > 1.47 {
                n1 as u16
            } else if y > 1.25 {
                s5 as u16
            } else {
                pelvis as u16
            };
            for ia in 0..segs {
                let a = ia as f32 * std::f32::consts::TAU / segs as f32;
                let (nx, nz) = (a.cos(), a.sin());
                body_pos.push(Vec3::new(nx * rx, y, nz * rz));
                body_nrm.push(Vec3::new(nx, 0.0, nz));
                body_uv.push([ia as f32 / segs as f32, iy as f32 / rings as f32]);
                body_j.push([bone, 0, 0, 0]);
                body_w.push([1.0, 0.0, 0.0, 0.0]);
            }
        }
        let mut body_idx = Vec::new();
        for iy in 0..rings {
            for ia in 0..segs {
                let a = (iy * segs + ia) as u32;
                let b = (iy * segs + (ia + 1) % segs) as u32;
                let c = ((iy + 1) * segs + ia) as u32;
                let d = ((iy + 1) * segs + (ia + 1) % segs) as u32;
                body_idx.extend_from_slice(&[a, b, c, b, d, c]);
            }
        }
        let vcount = body_pos.len();
        let skin_body = SkinMesh {
            positions: body_pos.into(),
            normals: body_nrm.into(),
            colors: vec![Vec4::ONE; vcount].into(),
            uvs: body_uv.into(),
            joints: body_j.into(),
            weights: body_w.into(),
            indices: body_idx.into(),
            double_sided: false,
            albedo: None,
            maps: MaterialMaps::default(),
            morphs: Vec::new(),
            push: Vec::new().into(),
            material: "skin_body".into(),
        };

        let make_idle = |name: &str| AnimationClip {
            name: name.into(),
            duration: 1.0,
            channels: (0..n)
                .map(|j| JointChannels {
                    translation: Some(Vec3Track {
                        times: vec![0.0, 1.0].into(),
                        values: vec![bind_local[j].0, bind_local[j].0].into(),
                    }),
                    rotation: Some(QuatTrack {
                        times: vec![0.0, 1.0].into(),
                        values: vec![bind_local[j].1, bind_local[j].1].into(),
                    }),
                    scale: None,
                })
                .collect(),
        };

        AnimatedModel {
            skeleton: Skeleton {
                joint_names,
                parents,
                inverse_bind,
                joint_node_indices: (0..n).collect(),
                root_transforms: vec![Mat4::IDENTITY; n],
            },
            meshes: vec![skin_body],
            clips: vec![make_idle("idle"), make_idle("walk")],
            bind_local,
            morph_targets: vec!["blink".into(), "face:jawWidth".into()],
            colliders: Vec::new(),
            cloth: None,
        }
    }

    #[test]
    fn metahumans_dir_respects_disable_flag() {
        let dir = std::env::temp_dir().join(format!("hw-mh-test-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let manifest = dir.join("manifest.json");
        std::fs::write(&manifest, r#"{"version":1,"clips":[],"presets":[]}"#).unwrap();

        let candidates = vec![dir.clone()];
        assert_eq!(metahumans_dir_from(None, &candidates), Some(dir.clone()));
        assert_eq!(
            metahumans_dir_from(Some("0"), &candidates),
            None,
            "HW_METAHUMANS=0 must disable MetaHumans even when manifest exists"
        );
        assert_eq!(metahumans_dir_from(Some("false"), &candidates), None);
        assert_eq!(metahumans_dir_from(Some(""), &candidates), None);
        assert_eq!(
            metahumans_dir_from(Some(dir.to_str().unwrap()), &[]),
            Some(dir.clone())
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn strip_hidden_body_triangles_removes_only_fully_hidden_faces() {
        let mut mesh = SkinMesh {
            positions: vec![
                Vec3::new(0.0, 0.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(1.0, 1.0, 0.0),
                Vec3::new(2.0, 0.0, 0.0),
            ]
            .into(),
            normals: vec![Vec3::Z; 5].into(),
            colors: vec![Vec4::ONE; 5].into(),
            uvs: vec![[0.0, 0.0]; 5].into(),
            joints: vec![[0; 4]; 5].into(),
            weights: vec![[1.0, 0.0, 0.0, 0.0]; 5].into(),
            // tri0: (0,1,2) fully hidden -> removed
            // tri1: (1,2,3) only 2 hidden -> kept
            // tri2: (2,3,4) only 1 hidden -> kept
            indices: vec![0, 1, 2, 1, 2, 3, 2, 3, 4].into(),
            double_sided: false,
            albedo: None,
            maps: MaterialMaps::default(),
            morphs: Vec::new(),
            push: Vec::new().into(),
            material: "skin_body".into(),
        };
        let hidden: BTreeSet<u32> = [0, 1, 2, 999].into_iter().collect();

        // Wrong expected vertex count is safely ignored.
        strip_hidden_body_triangles(&mut mesh, &hidden, Some(99));
        assert_eq!(mesh.indices.len(), 9);

        // Matching vertex count removes only tri0.
        strip_hidden_body_triangles(&mut mesh, &hidden, Some(5));
        assert_eq!(mesh.indices, vec![1, 2, 3, 2, 3, 4]);
    }

    #[test]
    fn hair_colour_factor_tints_cards_and_darkens_scalp() {
        let f = hair_colour_factor("#804020").expect("valid hex");
        let lin = hex_linear("#804020").unwrap();
        for c in 0..3 {
            assert!((f[c] - (lin[c] * 1.35).min(1.0)).abs() < 1e-6);
        }

        let dummy = |mat: &str| SkinMesh {
            positions: vec![Vec3::ZERO].into(),
            normals: vec![Vec3::Y].into(),
            colors: vec![Vec4::ONE].into(),
            uvs: vec![[0.0, 0.0]].into(),
            joints: vec![[0; 4]].into(),
            weights: vec![[1.0, 0.0, 0.0, 0.0]].into(),
            indices: vec![].into(),
            double_sided: true,
            albedo: None,
            maps: MaterialMaps::default(),
            morphs: Vec::new(),
            push: Vec::new().into(),
            material: mat.into(),
        };
        let mut meshes = vec![dummy("hair"), dummy("scalp")];
        tint_groom_meshes(&mut meshes, "hair", Some("#804020"));

        assert_eq!(meshes[0].maps.look, SurfaceLook::hair());
        assert_eq!(meshes[1].maps.look, SurfaceLook::default());
        let ratio = 0.55 / 1.35;
        assert!((meshes[0].colors[0].x - f[0]).abs() < 1e-6);
        assert!((meshes[1].colors[0].x - f[0] * ratio).abs() < 1e-6);
        assert!(meshes[1].colors[0].x < meshes[0].colors[0].x);
    }

    #[test]
    fn parts_body_and_hero_costume_attach_to_game_joints_within_max_joints() {
        let mut model = synthetic_game_joints_model();
        assert_eq!(model.skeleton.joint_names.len(), 84);

        let mut cfg = CharacterConfig::default();
        cfg.costume.cape = "classic".into();
        cfg.costume.collar = "standing".into();
        cfg.costume.mask = "domino".into();
        cfg.costume.belt = "buckle".into();
        cfg.costume.emblem = "shield".into();
        cfg.costume.symbol = "bolt".into();

        let caped = attach_hero_costume(&mut model, &cfg, &[("face:jawWidth".into(), 0.5)])
            .expect("hero costume attaches cleanly");
        assert!(caped, "classic cape should add 15 cape bones");
        let total = model.skeleton.joint_names.len();
        assert_eq!(total, 84 + 15, "84 GAME_JOINTS + 15 cape bones = 99");
        assert!(
            total <= MAX_JOINTS,
            "must stay within MAX_JOINTS ({MAX_JOINTS})"
        );

        let mat_names: Vec<&str> = model.meshes.iter().map(|m| m.material.as_str()).collect();
        for expected in [
            "cape",
            "cape-lining",
            "mask",
            "belt",
            "buckle",
            "emblem",
            "emblem-rim",
        ] {
            assert!(
                mat_names.contains(&expected),
                "missing costume mesh {expected:?} in {mat_names:?}"
            );
        }

        // Verify procedural hero clips + cape cloth simulation run cleanly on 99 joints.
        poses::add_hero_clips(&mut model).expect("hero clips on 5-spine GAME_JOINTS");
        swing_all_clips(&mut model);
        assert!(model.clips.iter().any(|c| c.name == "fly"));
        assert!(model.clips.iter().any(|c| c.name == "heroic"));
        for clip in &model.clips {
            assert_eq!(clip.channels.len(), total);
        }
    }

    #[test]
    fn looks_round_trip_with_and_without_metahuman_metadata() {
        let mut cfg = CharacterConfig::default();
        cfg.body.muscle = 0.85;
        cfg.outfit = vec!["tights".into(), "cuffed-boots".into()];
        cfg.garment_colors.insert("tights".into(), "#1f4fa8".into());

        // Without MetaHuman metadata: compact JSON has no "metahuman" key.
        let plain_bytes = crate::looks::encode_with(&cfg, None);
        let plain_text = String::from_utf8(plain_bytes.clone()).unwrap();
        assert!(!plain_text.contains("metahuman"));
        assert_eq!(
            crate::looks::decode_with(&plain_bytes),
            Some((cfg.clone(), None))
        );
        assert_eq!(crate::looks::decode(&plain_bytes), Some(cfg.clone()));

        // With MetaHuman metadata: round-trips cleanly AND remains backward-compatible
        // with legacy `looks::decode` (co-op peers without MetaHumans).
        let mut mh = MetaHumanLook {
            preset: Some("human-f".into()),
            hair: Some("Hair_S_Clean".into()),
            eyebrows: Some("Eyebrows_M_Natural".into()),
            beard: None,
            mustache: None,
            face: BTreeMap::new(),
        };
        mh.face.insert("jawWidth".into(), 0.45);
        mh.face.insert("cheekboneHeight".into(), -0.3);
        mh.face.insert("extremeOutOfBounds".into(), 99.0);

        let mh_bytes = crate::looks::encode_with(&cfg, Some(&mh));
        let (back_cfg, back_mh) = crate::looks::decode_with(&mh_bytes).expect("decode_with");
        assert_eq!(back_cfg, cfg);
        let back_mh = back_mh.expect("metahuman metadata preserved");
        assert_eq!(back_mh.preset.as_deref(), Some("human-f"));
        assert_eq!(back_mh.hair.as_deref(), Some("Hair_S_Clean"));
        assert_eq!(back_mh.face.get("jawWidth"), Some(&0.45));
        assert_eq!(
            back_mh.face.get("extremeOutOfBounds"),
            Some(&FACE_WEIGHT_LIMIT),
            "weights clamped to FACE_WEIGHT_LIMIT"
        );
        // Legacy peer decoder still recovers CharacterConfig without error.
        assert_eq!(crate::looks::decode(&mh_bytes), Some(cfg.clone()));
        // Preview key ignores face morph weights so dragging face sliders avoids rebuild.
        let mut mh_tweaked = mh.clone();
        mh_tweaked.face.insert("jawWidth".into(), -0.8);
        assert_eq!(
            crate::looks::preview_key(&cfg, Some(&mh)),
            crate::looks::preview_key(&cfg, Some(&mh_tweaked))
        );
        assert_ne!(
            crate::looks::key_with(&cfg, Some(&mh)),
            crate::looks::key_with(&cfg, Some(&mh_tweaked))
        );
    }

    #[test]
    fn real_metahuman_presets_build_with_costume_grooms_and_clips() {
        let Some(cat) = MetaHumanCatalog::cached() else {
            // CI / clean checkout without optional MetaHuman assets: skip cleanly.
            return;
        };
        for (preset_id, gender, hair, eyebrows, beard) in [
            (
                "human-f",
                0.0,
                "Hair_M_BobStraight",
                "Eyebrows_M_Natural",
                None,
            ),
            (
                "human-m",
                1.0,
                "Hair_S_Clean",
                "Eyebrows_M_Natural",
                Some("Beard_S_Full"),
            ),
        ] {
            let preset = cat
                .presets
                .iter()
                .find(|p| p.entry.id == preset_id)
                .unwrap_or_else(|| panic!("missing preset {preset_id}"));
            assert!(
                !preset.look.face_sliders().is_empty(),
                "{preset_id} look.json should expose face sliders"
            );
            assert!(
                curated_face_sliders(preset).len() >= 8,
                "{preset_id} should have curated face sliders"
            );

            let mut cfg = CharacterConfig::default();
            cfg.body.gender = gender;
            cfg.hair = Some(hair.into());
            cfg.hair_color = Some("#3b281c".into());
            cfg.outfit = vec![
                "tights".into(),
                "tank-top".into(),
                "cuffed-boots".into(),
                "gloves-short".into(),
            ];
            cfg.garment_colors.insert("tights".into(), "#1f4fa8".into());
            cfg.garment_colors
                .insert("tank-top".into(), "#c8202a".into());
            cfg.garment_colors
                .insert("cuffed-boots".into(), "#c8202a".into());
            cfg.garment_colors
                .insert("gloves-short".into(), "#c8202a".into());
            cfg.costume.cape = "classic".into();
            cfg.costume.collar = "standing".into();
            cfg.costume.mask = "domino".into();
            cfg.costume.belt = "buckle".into();
            cfg.costume.emblem = "shield".into();
            cfg.costume.symbol = "bolt".into();

            let mut mh = MetaHumanLook {
                preset: Some(preset_id.into()),
                hair: Some(hair.into()),
                eyebrows: Some(eyebrows.into()),
                beard: beard.map(String::from),
                mustache: None,
                face: BTreeMap::new(),
            };
            mh.face.insert("jaw.width".into(), 0.25);

            let built = build_metahuman(&cat, &Who::Hero(preset_id.into()), &cfg, Some(&mh))
                .unwrap_or_else(|e| panic!("build_metahuman({preset_id}) failed: {e}"));
            let joints = built.model.skeleton.joint_names.len();
            assert!(
                joints <= MAX_JOINTS,
                "{preset_id}: {joints} joints > MAX_JOINTS ({MAX_JOINTS})"
            );
            let mats: Vec<&str> = built
                .model
                .meshes
                .iter()
                .map(|m| m.material.as_str())
                .collect();
            for want in [
                "skin_body",
                "head",
                "eyeL",
                "eyeR",
                "tights",
                "hair",
                "eyebrows",
                "cape",
                "cape-lining",
                "mask",
                "belt",
                "buckle",
                "emblem",
                "emblem-rim",
            ] {
                assert!(
                    mats.contains(&want),
                    "{preset_id}: missing mesh {want:?} in {mats:?}"
                );
            }
            if beard.is_some() {
                assert!(mats.contains(&"beard"), "{preset_id}: missing beard mesh");
            }
            for clip_name in [
                "idle",
                "walk",
                "fly",
                "hover",
                "heroic",
                "power pose",
                "visor tap",
                "sign",
            ] {
                let clip = built
                    .model
                    .clips
                    .iter()
                    .find(|c| c.name == clip_name)
                    .unwrap_or_else(|| panic!("{preset_id}: missing clip {clip_name:?}"));
                assert_eq!(clip.channels.len(), joints);
            }
            assert!(
                built
                    .initial_morphs
                    .iter()
                    .any(|(n, w)| n == "face:jaw.width" && (*w - 0.25).abs() < 1e-5),
                "{preset_id}: initial_morphs missing face:jaw.width: {:?}",
                built.initial_morphs
            );
            // Verify NpcHero downscales textures so 5 Hero Hall NPCs fit in RAM.
            let npc = build_metahuman(&cat, &Who::NpcHero(0), &cfg, Some(&mh))
                .unwrap_or_else(|e| panic!("build_metahuman(NpcHero, {preset_id}) failed: {e}"));
            let npc_bytes = people::map_bytes(&npc.model);
            assert!(
                npc_bytes <= 30 * 1024 * 1024,
                "{preset_id}: NpcHero map_bytes too large: {} MiB",
                npc_bytes / (1024 * 1024)
            );
        }
    }

    #[test]
    fn clothes_go_on_in_the_order_people_wear_them() {
        let known = ExportGarmentInfo {
            layer: 2.2,
            hides_body_vertices: vec![0],
            ..Default::default()
        };
        // Each line from the skin outwards.
        for worn in [
            &["tights", "briefs", "longsleeve", "tank-top", "biker-boots"][..],
            &["tights", "longsleeve", "gloves-long", "ga-trench-coat"],
            &["tights", "worksuit", "gloves-medium"],
            &[
                "gloves-short",
                "suit-double",
                "gauntlet-gloves",
                "open-coat",
            ],
            &[
                "tights",
                "black-shoes",
                "wool-pants",
                "riding-boots",
                "skirt",
            ],
            &[
                "future-trousers",
                "future-vest",
                "future-bolero",
                "future-belt",
            ],
        ] {
            let names: Vec<String> = worn.iter().map(|g| g.to_string()).collect();
            let order: Vec<f32> = names
                .iter()
                .map(|g| wearing_order(g, Some(&known), &names))
                .collect();
            assert!(order[0] > 0.0, "{worn:?}: {order:?}");
            assert!(order.is_sorted_by(|a, b| a < b), "{worn:?}: {order:?}");
        }
        let hat = wearing_order("fedora", Some(&ExportGarmentInfo::default()), &[]);
        assert_eq!(hat, 0.0, "a hat lies on no other garment");
    }

    #[test]
    fn only_real_openings_count_as_hems() {
        // Two loose triangles: an opening 30 cm across and a stray hole of 3 cm.
        let tri = |x: f32, size: f32| {
            [(0.0, 0.0), (size, 0.0), (0.0, size)].map(|(a, b)| Vec3::new(x + a, b, 0.0))
        };
        let positions: Vec<Vec3> = tri(0.0, 0.3).into_iter().chain(tri(1.0, 0.03)).collect();
        let mesh = SkinMesh {
            normals: vec![Vec3::Z; 6].into(),
            colors: vec![Vec4::ONE; 6].into(),
            uvs: vec![[0.0, 0.0]; 6].into(),
            joints: vec![[0; 4]; 6].into(),
            weights: vec![[1.0, 0.0, 0.0, 0.0]; 6].into(),
            indices: vec![0, 1, 2, 3, 4, 5].into(),
            positions: positions.into(),
            double_sided: true,
            albedo: None,
            maps: MaterialMaps::default(),
            morphs: Vec::new(),
            push: Vec::new().into(),
            material: "sweater".into(),
        };
        let rim = rim_points(&mesh);
        assert_eq!(rim.len(), 3);
        assert!(rim.iter().all(|p| p.x < 0.5));
        let near = Near::of(rim.into_iter());
        assert!(near.any(Vec3::new(0.0, -0.04, 0.0)));
        assert!(!near.any(Vec3::new(0.0, -0.05, 0.0)));
    }

    #[test]
    fn halve_map_to_max_shrinks_and_preserves_alpha_coverage() {
        // 4x4 texture with a 1-pixel opaque hair strand in each 2x2 quad.
        let mut rgba = vec![0u8; 4 * 4 * 4];
        for y in (0..4).step_by(2) {
            for x in (0..4).step_by(2) {
                let i = (y * 4 + x) * 4;
                rgba[i..i + 4].copy_from_slice(&[200, 160, 120, 255]);
            }
        }
        let mut plain = AlbedoMap {
            width: 4,
            height: 4,
            rgba: rgba.clone().into(),
        };
        halve_map_to_max(&mut plain, 2, false);
        assert_eq!((plain.width, plain.height), (2, 2));
        assert_eq!(plain.rgba[3], 64);

        let mut strand = AlbedoMap {
            width: 4,
            height: 4,
            rgba: rgba.into(),
        };
        halve_map_to_max(&mut strand, 2, true);
        assert_eq!((strand.width, strand.height), (2, 2));
        assert!(
            strand.rgba[3] >= 180,
            "preserve_alpha_coverage keeps sparse strands solid: {}",
            strand.rgba[3]
        );
    }

    #[test]
    fn auto_hair_picks_classic_styles_not_afro_fade() {
        let male_grooms: Vec<String> = [
            "Hair_S_AfroFade",
            "Hair_S_Clean",
            "Hair_S_SlickBack",
            "Hair_S_Casual",
        ]
        .into_iter()
        .map(String::from)
        .collect();
        let female_grooms: Vec<String> = [
            "Hair_L_AfroCurly",
            "Hair_S_AfroFade",
            "Hair_M_BobStraight",
            "Hair_L_Straight",
        ]
        .into_iter()
        .map(String::from)
        .collect();

        for unmapped in [
            "hair-feathered",
            "hair-80s",
            "hair-cloud",
            "hair-shag",
            "hair-hazel",
        ] {
            let m = pick_hair_groom(None, &male_grooms, Some(unmapped), false).unwrap();
            assert_ne!(
                m, "Hair_S_AfroFade",
                "male Auto must not default to AfroFade for {unmapped}"
            );
            let f = pick_hair_groom(None, &female_grooms, Some(unmapped), true).unwrap();
            assert!(
                f == "Hair_M_BobStraight" || f == "Hair_L_Straight",
                "female Auto should pick classic BobStraight/Straight for {unmapped}, got {f}"
            );
        }

        // Explicit AfroFade override still works; female afro picks dense AfroCurly,
        // while male Auto avoids sparse AfroFade.
        assert_eq!(
            pick_hair_groom(
                Some("Hair_S_AfroFade"),
                &male_grooms,
                Some("hair-short"),
                false
            ),
            Some("Hair_S_AfroFade")
        );
        assert_eq!(
            pick_hair_groom(None, &female_grooms, Some("hair-afro-puffs"), true),
            Some("Hair_L_AfroCurly")
        );
        assert_ne!(
            pick_hair_groom(None, &male_grooms, Some("hair-afro-puffs"), false),
            Some("Hair_S_AfroFade")
        );
    }

    #[test]
    fn bleed_transparent_rgb_prevents_dark_mipmap_bleeding() {
        let mut map = AlbedoMap {
            width: 2,
            height: 1,
            rgba: vec![200, 180, 160, 255, 10, 10, 10, 0].into(),
        };
        bleed_transparent_rgb(&mut map);
        assert_eq!(&map.rgba[0..4], &[200, 180, 160, 255]);
        assert_eq!(&map.rgba[4..8], &[200, 180, 160, 0]);
    }

    #[test]
    fn dilate_hair_strands_x_thickens_horizontally_only() {
        // 5x2 image: a 1-px strand at (2, 0), empty row at y=1.
        let mut rgba = vec![0u8; 5 * 2 * 4];
        let c = 2 * 4;
        rgba[c..c + 4].copy_from_slice(&[210, 190, 170, 255]);
        let mut map = AlbedoMap {
            width: 5,
            height: 2,
            rgba: rgba.into(),
        };
        dilate_hair_strands_x(&mut map, 1);
        // Row 0: x=1,2,3 become opaque with strand RGB; x=0,4 stay transparent.
        assert_eq!(map.rgba[3], 0);
        assert_eq!(&map.rgba[4..8], &[210, 190, 170, 255]);
        assert_eq!(&map.rgba[8..12], &[210, 190, 170, 255]);
        assert_eq!(&map.rgba[12..16], &[210, 190, 170, 255]);
        assert_eq!(map.rgba[19], 0);
        // Row 1 stays completely transparent (preserves root-to-tip taper).
        for x in 0..5 {
            assert_eq!(map.rgba[(5 + x) * 4 + 3], 0);
        }
    }

    #[test]
    fn max_garment_protrusion_and_strip_triangles_below_y_work() {
        let mk = |positions: Vec<Vec3>, normals: Vec<Vec3>, indices: Vec<u32>, mat: &str| {
            let n = positions.len();
            SkinMesh {
                positions: positions.into(),
                normals: normals.into(),
                colors: vec![Vec4::ONE; n].into(),
                uvs: vec![[0.0, 0.0]; n].into(),
                joints: vec![[0; 4]; n].into(),
                weights: vec![[1.0, 0.0, 0.0, 0.0]; n].into(),
                indices: indices.into(),
                double_sided: true,
                albedo: None,
                maps: MaterialMaps::default(),
                morphs: Vec::new(),
                push: Vec::new().into(),
                material: mat.into(),
            }
        };

        let emblem = mk(
            vec![Vec3::new(0.0, 1.35, 0.14)],
            vec![Vec3::Z],
            vec![],
            "emblem",
        );
        let tank = mk(
            vec![Vec3::new(0.005, 1.355, 0.154)],
            vec![Vec3::Z],
            vec![],
            "tank-top",
        );
        let prot = max_garment_protrusion(&emblem, &[&tank], 0.025, true);
        assert!(
            (prot - 0.014).abs() < 1e-4,
            "expected ~14mm protrusion, got {prot}"
        );

        let mut tights = mk(
            vec![
                Vec3::new(0.0, 0.05, 0.0),
                Vec3::new(0.1, 0.08, 0.0),
                Vec3::new(0.0, 0.12, 0.0),
                Vec3::new(0.0, 0.40, 0.0),
            ],
            vec![Vec3::Z; 4],
            vec![0, 1, 2, 1, 2, 3],
            "tights",
        );
        strip_triangles_below_y(&mut tights, 0.25);
        assert_eq!(tights.indices, vec![1, 2, 3]);
    }

    #[test]
    fn catalog_loads_from_encrypted_hwpk_pack() {
        let work = std::env::temp_dir().join(format!("hw-mh-pack-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&work);
        let src = work.join("src");
        std::fs::create_dir_all(src.join("presets/human-f")).unwrap();
        std::fs::write(
            src.join("manifest.json"),
            r#"{"version":1,"clips":["idle"],"presets":[{"id":"human-f","gender":"f","label":"F","character":"presets/human-f/character.glb","look":"presets/human-f/look.json","garmentsDir":"presets/human-f/garments","groomsDir":"presets/human-f/grooms","garments":[],"grooms":{"hair":[],"eyebrows":[],"beard":[],"mustache":[]}}]}"#,
        )
        .unwrap();
        std::fs::write(
            src.join("presets/human-f/look.json"),
            r#"{"height":1.68,"face":[{"name":"face:jaw.width"}]}"#,
        )
        .unwrap();

        let key = [0x5au8; 32];
        let pack_path = work.join("metahumans.hwpk");
        HwPack::pack_dir(&src, &pack_path, key).expect("pack_dir");

        let cat = MetaHumanCatalog::load_pack(&pack_path, key).expect("load_pack");
        assert!(matches!(cat.source, MetaHumanSource::Pack(_)));
        assert_eq!(cat.presets.len(), 1);
        assert_eq!(cat.presets[0].entry.id, "human-f");
        assert_eq!(cat.presets[0].look.face_sliders().len(), 1);

        let _ = std::fs::remove_dir_all(&work);
    }

    /// Outfits that between them put every top with every pair of gloves, over
    /// and without tights, and go round all trousers, shoes, coats and extras:
    /// one garment per place on the body, as the creator allows.
    fn sweep_outfits() -> Vec<Vec<&'static str>> {
        let tops = [
            "longsleeve",
            "fisherman-sweater",
            "tank-top",
            "future-vest",
            "worksuit",
            "jacket-jeans",
            "suit-double",
            "suit-female",
            "suit-tie",
            "blouse-pencil-skirt",
            "halter-midi",
            "shift-dress",
        ];
        let gloves = [
            "gloves-short",
            "gloves-medium",
            "gloves-long",
            "gauntlet-gloves",
        ];
        let bottoms = ["future-trousers", "wool-pants", "skirt", "future-shorts"];
        let shoes = [
            "biker-boots",
            "black-shoes",
            "overknee-boots",
            "ankle-boots",
            "riding-boots",
            "sneakers",
            "cuffed-knee-boots",
            "t-bar-shoes",
            "leather-boots",
            "leather-shoes",
            "cuffed-boots",
        ];
        let extras: [&[&str]; 7] = [
            &[],
            &["future-belt"],
            &["open-coat"],
            &["future-bolero"],
            &["ga-trench-coat"],
            &["future-cuffs"],
            &["future-mantle", "future-belt"],
        ];
        let mut out = Vec::new();
        for (t, top) in tops.iter().enumerate() {
            for (g, glove) in gloves.iter().enumerate() {
                let i = out.len();
                let mut o = vec!["briefs", *top, *glove, shoes[i % shoes.len()]];
                if (t + g) % 2 == 0 {
                    o.push("tights");
                }
                if t < 4 {
                    o.push(bottoms[(t + g) % bottoms.len()]);
                }
                o.extend(extras[i % extras.len()]);
                out.push(o);
            }
        }
        out
    }

    /// Counts what comes through what on the real MetaHumans, over the outfits
    /// of [`sweep_outfits`] and the ready-made costumes, in the clips a hero
    /// spends the day in. `HW_CLIPPING_ALL=1` prints every outfit.
    #[test]
    #[ignore = "on demand (looks): scripts/check.sh --on-demand"]
    fn garments_do_not_come_through_each_other() {
        use engine::dress::{clipping_in, exposed_skin, Layered};
        let holes_at = |model: &AnimatedModel| -> Vec<(&'static str, Vec<f32>)> {
            [
                "walk",
                "sprint",
                "heroic",
                "hover",
                "power pose",
                "talk",
                "dance",
                "jump",
            ]
            .into_iter()
            .filter_map(|c| {
                let len = model.clips.iter().find(|k| k.name == c)?.duration;
                Some((c, vec![len * 0.17, len * 0.8]))
            })
            .collect()
        };
        let Some(cat) = MetaHumanCatalog::cached() else {
            eprintln!("no MetaHumans here: nothing to measure");
            return;
        };
        let times = |model: &AnimatedModel| -> Vec<(&'static str, Vec<f32>)> {
            [
                "idle",
                "walk",
                "sprint",
                "fight stance",
                "punch cross",
                "fly",
                "heroic",
            ]
            .into_iter()
            .filter_map(|c| {
                let len = model.clips.iter().find(|k| k.name == c)?.duration;
                Some((c, vec![0.0, len * 0.3, len * 0.65]))
            })
            .collect()
        };
        let mut outfits: Vec<Vec<String>> = sweep_outfits()
            .into_iter()
            .map(|o| o.into_iter().map(String::from).collect())
            .collect();
        outfits.extend(people::costume_garments());
        let jobs: Vec<(&str, &Vec<String>)> = ["human-f", "human-m"]
            .iter()
            .flat_map(|p| outfits.iter().map(move |o| (*p, o)))
            .collect();
        let next = std::sync::atomic::AtomicUsize::new(0);
        let found = Mutex::new(Vec::new());
        std::thread::scope(|s| {
            for _ in 0..4 {
                s.spawn(|| loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some((preset, outfit)) = jobs.get(i) else {
                        break;
                    };
                    let mut cfg = CharacterConfig::default();
                    cfg.body.gender = if *preset == "human-f" { 0.0 } else { 1.0 };
                    cfg.outfit = (*outfit).clone();
                    let who = Who::Hero(format!("clip {i}"));
                    let model = build_metahuman(&cat, &who, &cfg, None)
                        .expect("builds")
                        .model;
                    let layers: Vec<Layered> = model
                        .meshes
                        .iter()
                        .enumerate()
                        .filter_map(|(mesh, m)| {
                            let skin = m.material == "skin_body" || m.material == "head";
                            let place = outfit.iter().find(|g| {
                                m.material == **g || m.material.starts_with(&format!("{g}_"))
                            });
                            let layer = match place {
                                None if skin => 0.0,
                                None => return None,
                                Some(g) => {
                                    let hides = ExportGarmentInfo {
                                        layer: 4.5,
                                        hides_body_vertices: vec![0],
                                        ..Default::default()
                                    };
                                    let hat = ["hat", "fedora", "glasses"];
                                    if hat.iter().any(|h| g.contains(h)) {
                                        return None;
                                    }
                                    wearing_order(g, Some(&hides), outfit)
                                }
                            };
                            Some(Layered {
                                mesh,
                                layer,
                                garment: None,
                            })
                        })
                        .collect();
                    let worn = layers.iter().filter(|l| l.layer > 0.0).count();
                    assert!(
                        worn >= outfit.len() - 2,
                        "{outfit:?}: only {worn} meshes known"
                    );
                    let clips = times(&model);
                    let clips: Vec<(&str, &[f32])> =
                        clips.iter().map(|(c, t)| (*c, t.as_slice())).collect();
                    let c = clipping_in(&model, &layers, &clips).expect("measures");
                    let (rel, limits) = (format!("presets/{preset}/character.glb"), glb_limits());
                    let bare = cat
                        .source
                        .load_animated_model(&rel, &limits)
                        .expect("loads");
                    let mut hole = 0.0f32;
                    let mut at = String::new();
                    for (mesh, m) in bare.meshes.iter().enumerate() {
                        if m.material != "skin_body" {
                            continue;
                        }
                        for (clip, times) in &holes_at(&model) {
                            let e =
                                exposed_skin(&model, &layers, mesh, &m.indices, &[(clip, times)])
                                    .expect("measures");
                            if e.area > hole {
                                (hole, at) = (e.area, format!("{clip} {} {}", e.sample, e.yaw));
                            }
                        }
                    }
                    let hole = (hole * 1e4, at);
                    let mut pairs = Vec::new();
                    for (a, b, n) in &c.pairs {
                        let name = |k: usize| model.meshes[k].material.clone();
                        // `pairs` holds model mesh indices.
                        pairs.push((name(*a), name(*b), *n));
                    }
                    found
                        .lock()
                        .unwrap()
                        .push((i, c.total(), c.deepest, pairs, hole));
                });
            }
        });
        let mut found = found.into_inner().unwrap();
        found.sort_by_key(|f| f.0);
        let mut by_pair: BTreeMap<(String, String), (usize, usize)> = BTreeMap::new();
        for (i, total, deepest, pairs, (hole, at)) in &found {
            if std::env::var_os("HW_CLIPPING_ALL").is_some() {
                println!(
                    "{total:6} {:4.1} mm, hole {hole:.0} cm2 ({at})  {:?}",
                    deepest * 1000.0,
                    jobs[*i]
                );
            }
            for (a, b, n) in pairs {
                let e = by_pair.entry((a.clone(), b.clone())).or_default();
                e.0 += n;
                e.1 += 1;
            }
        }
        let mut list: Vec<_> = by_pair.into_iter().collect();
        list.sort_by_key(|(_, (n, _))| std::cmp::Reverse(*n));
        for ((a, b), (n, outfits)) in list.iter().take(40) {
            println!("{n:7} points of {a} through {b} ({outfits} outfits)");
        }
        let total: usize = found.iter().map(|f| f.1).sum();
        let hole = found.iter().map(|f| f.4 .0).fold(0.0, f32::max);
        println!(
            "{total} points through in {} outfits, largest hole {hole:.0} cm2",
            found.len()
        );
        assert!(total <= CLIPPING_ALLOWED, "{total} points come through");
        assert!(hole <= HOLE_ALLOWED, "a hole of {hole} cm2");
    }
    /// What the sweep may still find, over 108 outfits in 21 poses each (it was
    /// 1.3 million before Engine dressed them). Most of the rest is cloth kept
    /// on purpose at hems and under the ragged open coat. Only ever lower it.
    const CLIPPING_ALLOWED: usize = 250_000;
    /// The largest area (cm²) one may look right through a hero.
    const HOLE_ALLOWED: f32 = 65.0;
}
