# HeroWorld MetaHuman Export Recipe

This folder holds the **recipe only** (`config.json`) for exporting MetaHuman-based `.glb`
character assets for HeroWorld from local sibling checkouts of `Actors` and `PrivateAssets`.

**Never commit Epic MetaHuman source files or exported `.glb` files to `HeroWorld`.**
Both `assets/packs` and `assets/out` are gitignored in `.gitignore`.

## Prerequisites

1. **Sibling `PrivateAssets` checkout on `main`** at `../PrivateAssets/metahuman` containing:
   - `index.json` (21 presets including `Neutral`)
   - `controls.bin` + `controls.json` (29 body controls / 58 variants)
   - `face.bin` + `face.json` (242 symmetric/asymmetric face sliders)
   - `makehuman.bin` + `makehuman.json` (MakeHuman `hm08` surface fit for garment transfer)
   - `hair/index.json` (79 groom cards)
   - `skins/index.json` (21 tones, 153 skin textures)
   - `eyes/index.json` (20 iris presets)
2. **Actors packs (`0.55.2`+)** unpacked in `assets/packs/` (so `assets/packs/human/manifest.json`
   exists). To stage the latest release locally:
   ```bash
   gh release download v0.55.2 -R ArndRosemeier/Actors -p 'actors-packs-0.55.2.tar.gz' -D /tmp/actors-packs
   mkdir -p /tmp/actors-packs/x && tar -xzf /tmp/actors-packs/actors-packs-0.55.2.tar.gz -C /tmp/actors-packs/x
   rm -rf assets/packs && mv /tmp/actors-packs/x/packs assets/packs
   echo "0.55.2" > assets/packs/.version
   rm -rf /tmp/actors-packs
   ```
3. **Sibling `Actors` checkout** at `../Actors` containing the MetaHuman export tooling
   (`viewer/` scripts `mh-peoples.mjs` / `mh-export.mjs` and the `actors-*` packages).

## What `config.json` covers

- **Clips** (`crates/hw-client/src/people.rs`):
  - `clips.hero` (12): exact `HERO_CLIPS` (`idle`, `walk`, `jog`, `sprint`, jumps, punches, `spell cast`, `fight stance`, `hit to chest`).
  - `clips.heroTransitions` (18): optional `0.55.2` locomotion starts, stops, turns, and pivots for smooth movement.
  - `clips.villain` (13), `clips.citizen` (9), `clips.street` (9), `clips.sidekick` (12): exact role clip sets (`clips.coreUnion` = 25 unique clips; 43 with transitions).
  - Note: procedural overlay poses (`fly`, `hover`, `heroic`, `power pose`, `carry`, `cuffed`, seated/indoor poses) are still built in Rust by `crates/hw-client/src/poses.rs` over `idle`/`walk`.
- **Garments** (`crates/hw-client/src/people.rs` & `looks.rs` & `creator.rs`):
  - `garments.era` (39): golden-age 1930s–1950s street wardrobe (`ERA`).
  - `garments.heroExtra` (33): superhero & retro-future garments (`HERO_EXTRA`, including all 16 `future-*` pieces, `tights`, `tank-top`, `turtleneck-halter`, `open-coat`, gloves, boots, glasses, `leather-helmet`).
  - `garments.heroCostumePresets` (6): the built-in `COSTUMES` presets (`hw-strongman`, `hw-mystery-man`, `hw-aviator`, `hw-rocket`, `hw-jungle`, `hw-starlet`) used by Hero Creator and Hero Hall NPCs.
  - `garments.npcAndVillain` (11): Sky Patrol officer uniform, gang/pirate/iron-masked villain pieces (`shirt-tie`, `dress-trousers`, `sunglasses`, `striped-shirt-jeans`, `tucked-tshirt`, `pirate-boots`, `corinthian-helmet`, `med-*`).
  - `garments.goldenAgeBonus` (31): additional `0.55.2` Golden Age & hero pieces (`ga-trench-coat`, `strapless-bodysuit`, `vintage-swimsuit`, `ga-*` accessories, vintage hats, skirts, dresses, oxfords, `face-mask`).
- **Curated Grooms** (40 of 79 from `PrivateAssets/metahuman/hair/index.json`):
  - `grooms.hair` (22): classic 1950s short/parted/slicked/pompadour/buzz, bobs/pixie/updo, wavy/layered, long/ponytail, afro/coils/curls/braids.
  - `grooms.eyebrows` (6): natural, thick, arched, thin, flat-thick, swept.
  - `grooms.beard` (6): short/full beards, curly, mutton chops, goatee, chin strap.
  - `grooms.mustache` (6): pencil-thin, handlebar, full, curly, gunslinger.

## Running the export (`export.mjs`)

`tools/metahumans/export.mjs` automates the full export pipeline:
1. Starts a local CORS static server for `../PrivateAssets/metahuman` and Vite for `../Actors/apps/viewer`.
2. Launches headless Chromium (auto-detecting `PLAYWRIGHT_BROWSERS_PATH` or `CHROMIUM_PATH`, with SwiftShader WebGL fallback).
3. Builds seeded `human-f` and `human-m` bases using Actors' `exportMetaHumanForGame` and `exportMetaHumanGrooms` with `faceMorphs: true`, `grooms: "separate"`, and `bakeSkin: true`.
4. Exports HeroWorld garments, curated grooms, `look.json`, and top-level `manifest.json` into gitignored `assets/metahumans/`.
5. Shuts down all servers and removes any temporary symlinks created in `../Actors`.

### First-time setup in `../Actors`

Install Node dependencies in the sibling `Actors` repo (without downloading a second browser if Playwright Chromium is already installed under `/opt/ms-playwright`):

```bash
cd ../Actors
mkdir -p vendor/assetgenerator/packages
cp -r ../AssetGenerator/packages/stage vendor/assetgenerator/packages/stage
PLAYWRIGHT_SKIP_BROWSER_DOWNLOAD=1 PLAYWRIGHT_BROWSERS_PATH=/opt/ms-playwright npm ci
rm -rf vendor/assetgenerator/packages   # export.mjs stages & cleans this automatically
```

### Export command

From the `HeroWorld` repository root:

```bash
PLAYWRIGHT_BROWSERS_PATH=/opt/ms-playwright node tools/metahumans/export.mjs
```

Presets can also be exported one at a time (`--presets human-f`, then `--presets human-m`); `manifest.json` automatically merges all complete presets on disk.

Useful options:
- `--out <dir>` — output directory (default: `assets/metahumans`, gitignored).
- `--presets human-f,human-m` — comma-separated presets to export.
- `--clips default|coreUnion|all|<list>` — `default` exports all 12 `clips.hero` plus `walk formal`, `talk`, `interact`, `arms folded`, `dance` (17 clips).
- `--garments core|all|<list>` — `core` exports the 45 HeroWorld hero & signature garments (including all 6 `heroCostumePresets` expanded); `all` exports every garment in `config.json`.
- `--grooms curated|all` — `curated` exports 14–17 iconic grooms per base (`hair`, `eyebrows`, `beard`, `mustache`); `all` exports all 40 grooms from `config.json`.
- `--private-assets <dir>`, `--actors <dir>`, `--packs <dir>` — override sibling paths.
- `--samples <N>` — face population sample count for `look.json` (default: `300`).
- `--batch-size <N>` — garments exported per `mh.wear` batch (default: `8`).
- `--no-bake` — skip skin texture baking; `--verbose` — print browser console output.

### Output layout (`assets/metahumans/`, gitignored)

```
assets/metahumans/
├── manifest.json
└── presets/
    ├── human-f/
    │   ├── character.glb          # ~84 GAME_JOINTS, 22 face:* morphs, baked clips & skin
    │   ├── look.json              # height, 22 face slider stats, hair list, materials, palettes
    │   ├── garments/<id>.glb      # skinned garment on the same GAME_JOINTS skeleton
    │   ├── garments/<id>.json     # layer, tint, hidesBodyVertices, bodyVertexCount, joints
    │   └── grooms/<kind>/<id>.glb # separate hair/eyebrows/beard/mustache with face:* morphs
    └── human-m/
        └── ...
```

Verify that `git status` inside both `HeroWorld` and `../Actors` remains clean of any exported `.glb`, `.bin`, or temporary symlinks before committing.

### Handing the export to the Windows build

The export goes to the private repo `ArndRosemeier/PrivateAssets`, never here: into
`heroworld-metahumans/` on the branch that `METAHUMANS_BRANCH` in
`.github/workflows/windows-build.yml` names, or as a `metahumans-<n>.tar.gz` on its latest
release (a release wins). The build encrypts it with the Actions secret `HW_PACK_KEY`
(`hw-pack pack`) and ships only `assets/metahumans.hwpk`.
