# Working in HeroWorld (for coding agents)

HeroWorld is a co-op superhero sandbox on a procedurally generated planet, written in
Rust on Arnd's [Engine](https://github.com/ArndRosemeier/Engine).

**Read first:** [`docs/DESIGN.md`](docs/DESIGN.md) (what the game is and how it is built),
then [`docs/ENGINE_REQUESTS.md`](docs/ENGINE_REQUESTS.md) (what we asked Engine for, and what
it does not do yet). The plan of what to build next, milestone by milestone, and which
milestones can run side by side, is [`docs/MILESTONES.md`](docs/MILESTONES.md). What the game does today, with
the numbers the code uses, is [`docs/GAME_GUIDE.md`](docs/GAME_GUIDE.md): update it when you change a mechanic. The living copies of both are Claude Docs linked at the top of each
file; when they change, re-export the snapshot here.

## Crates

| Crate | Owns | May depend on |
| --- | --- | --- |
| `hw-core` | planet coordinates (f64, planet-centred), seed hashing, IDs | std, glam |
| `hw-gen` | plans as pure data: planet, region, city, building, interior | hw-core |
| `hw-sim` | the server and the truth: entities, bubbles, physics, combat, destruction, saves (bevy_ecs); `host::Host` wraps it with players, interest and a socket; binary `hw-headless` | hw-core, hw-gen, hw-net, engine (`engine::physics::PhysicsWorld` only) |
| `hw-net` | protocol, UDP sockets and the GameHub relay, client connection, reliable messages, replication (per-client acks, change-only updates); later host migration | hw-core |
| `hw-client` | Engine client: rendering, input, camera, UI, prediction; binary `heroworld` | all of the above, engine |
| `hw-launcher` | the launcher (`HeroWorldLauncher.exe`, eframe): installs and updates the game from the `windows-latest` release via `manifest.json` and bundles (`scripts/release-bundles.py`), what's new, Play/Host/Join; own version in its Cargo.toml, bump it when it changes | std, eframe, ureq (no Engine, no hw-*) |
| `dupcheck` (`tools/`) | a dev tool: finds duplicated code (`scripts/dupcheck.sh`) | std only |
| `hw-seams` (`tools/seams`) | the build guard: the list of things with one home; every crate's `build.rs` runs it | engine_seams (build time only) |

## Rules

- **Push straight to `main`.** No branches or pull requests (Arnd's standing rule).
- **Every push bumps the version.** Add 0.001 to `VERSION` (0.001, 0.002, ...) and put a
  `## <version> (<date>)` section at the top of `WHATS_NEW.md` with a few plain lines for
  players. The game shows both (top right, "What's new"); a test checks they agree. If a
  rebase brings in someone else's bump, take the next number.
- **Engine's renderer only in `hw-client`.** Generation never imports Engine; the server uses
  only Engine's headless `PhysicsWorld` (`hw-sim/src/physics.rs`), never `World`, windows or
  the GPU, so it runs without a display. (Engine is one crate, so on Linux every crate that
  links it needs `libasound2-dev`.)
- **The server is the truth.** Game state lives in `hw-sim`; the client mirrors it into Engine
  and predicts only the local hero. No gameplay logic in client rendering code.
- **Same seed, same world.** Generation is deterministic: derive every random choice from the
  world seed with path-keyed hashing (`hw-core`), never from unseeded randomness, `HashMap`
  iteration order, time or thread scheduling. Use `hw_core::det` for `sin`, `cos`, `atan2`
  and the like: std's versions can round differently per platform, and co-op players each
  generate the world themselves. Bump `WORLD_VERSION` when a change alters what
  an existing seed produces.
- **No "+Y is up" assumption** in world code: the planet is round. Positions are f64 from the
  planet centre; local frames give an up vector.
- **Generic needs go to Engine.** If something belongs in a game engine (rendering, physics,
  streaming, destruction), propose it in ENGINE_REQUESTS.md rather than working around it.
- **What is drawn is what collides.** Every new solid or moving thing (a prop, a landmark, a
  vehicle, a robot, a building part) gets its solid shape from the same data it is drawn from
  (`hw_gen::urban::footprint::Footprint`: `Prop::footprints`, `Landmark::footprints` and
  `stairs`), so heroes, NPCs and cars cannot pass through it; raised ground (plinths, decks)
  goes into `Obstacles::ground_at`. Cars drive only `street_lanes`, which keep clear of
  buildings, parked cars and props; people on foot step round props (`citizens.rs`). Extend
  the checks (`street_cars_keep_clear_of_buildings_and_props`, `no_building_stands_on_a_street`,
  `visible_things_are_solid`) for anything new, and never loosen them.
- **Work that takes time runs on a worker thread by default** (Arnd's standing rule): generation,
  mesh and texture building, simulation, anything with a loop over many things. The main thread
  only hands finished results to Engine. Keep something on it only for a strong reason, and say
  why in a comment; never "on the main thread first, move it out later". A worker thread that
  builds things starts with `engine::parallel::spawn_background` (or `Job`), which lowers its priority
  first, so the frame wins the cores (the build refuses `std::thread::spawn`); work a frame waits for runs on threads that are kept (`engine::parallel::beside_frame`),
  never on a thread started that frame.
- **Licensed & private assets:** Every licensed or private asset pack (MetaHumans, Mixamo,
  WildMesh3D, or any `PrivateAssets` pack) stays out of public git (`/assets/*.hwpk`,
  `/assets/metahumans`). CI packs it into a single compressed + ChaCha20-Poly1305 encrypted
  `assets/<name>.hwpk` archive via `hw-pack` (`HW_PACK_KEY` env var / Actions secret, never
  committed), ships it as its own one-time launcher bundle in `scripts/release-bundles.py`, and
  the client decrypts entries strictly in memory on a worker thread via Engine's
  `load_bytes_with` (`hw_client::hwpack`) — with graceful fallback when absent so open-source
  builds and CI stay 100% green.
- **One home for the small things; the build refuses a second copy.** `tools/seams/src/lib.rs`
  lists what has one home and where (easing curves: `hw_core::ease`; random numbers that need
  no seed, small hashes and FNV: `hw_core::seed`; starting a thread: `engine::parallel::spawn_background`
  or `Job` for one that builds or loads, `hw_core::worker::service` for one that must keep its priority;
  wrapping an angle: `hw_core::angle`; reading a switch or anything else from the environment: `hw_core::switch`, whose `KNOWN`
  lists every `HW_*` name (a test keeps it in step, and a start names a switch that is set and that nothing reads); the grid cell of a point: `hw_core::grid`; in the client, the heading of a direction and back: `engine::flat`). Every crate's `build.rs`
  runs it: writing one of them out elsewhere stops the build and names what to use. When you
  centralize something no type or private field can guard, add a seam there. Where a second place
  is right, say why on the line: `// seam-ok: <why>`. A change that must not alter generation:
  compare `cargo run --release -p hw-gen --example world_print` before and after.
- Measure before and after a speed change: `scripts/bench.sh` (or `bench.bat`; `HW_BENCH=street|flight`,
  see `crates/hw-client/src/bench.rs`) writes frame times and the update's sections to `logs/bench-*.txt`.
- Measure memory the same way: build with `--features heapwatch` (`crates/hw-client/src/heapwatch.rs`)
  and the game names who holds its heap (`HW_HEAP_AT=<seconds>`, and after every lap of
  `HW_BENCH_LAPS`) in `logs/heap-*.txt`; the bench report lists what grew from lap to lap. A leak
  is fixed when the laps level off.
- **A finished model lies packed in RAM.** Load an animated model with `hw_client::packed::animated`
  and finish a mesh that carries maps with `packed::mesh` (or call Engine's `AnimatedModel::pack`
  on one built in code): Engine packs what it prepares itself, not what a loader returns, and an
  unpacked model the game holds for later keeps megabytes per picture. Read a texture layer's
  texels with `.texels()`, never like a slice (`layer.albedo[..]`, `as_chunks`): that unpacks it
  for the rest of the program.
- **The client's `main.rs` stays a table of contents.** What the game remembers between frames is
  `Game` (one field per thing, with its doc). `main()` puts it together from the pieces in
  `crates/hw-client/src/setup/`; a frame is `frame_step` and `play`, which name the steps in
  `crates/hw-client/src/steps/` in their order. New work of a frame is a step there (or a part of
  one), which takes the `Game` and says what else it needs of the frame (`Present`: who the server
  sends; `Moment`: when and from where the frame is seen), never more lines in `play` or `main`.
- Warnings are errors. Do not silence a lint or skip a test to get green.

## Visual quality bar

Every model the player sees (cars, taxis, vans, robots, props, landmarks, furniture) ships at
**final quality**, never as a low-poly stand-in. Arnd judges the game by its screenshots; a
boxy car is a bug, not a first version. The early box cars, the box ambulance and the cube
people were proofs of concept, not the bar: do not copy them, and do not build a new model
"like the existing ones" without checking they meet this section.

- **Look:** golden-age retro-future (1950s Googie and streamline: long fins, chrome bumpers and
  spears, whitewalls, bubble glass, two-tone paint, rocket and atom motifs). A real designer's
  object of that era, with its details: bumpers, grilles, lamps in bezels, door seams, handles,
  trim, wheel arches, tyres with tread and hubcaps.
- **Shape:** curved things are smooth. Build them as lofted or lathed surfaces with smooth
  normals (`MeshBuilder::grid`, or an AssetGenerator `.glb`), not boxes, tapers or 6-12 sided
  ellipsoids with flat facets. Hard edges only where the real object has them.
- **Close-up budget:** spend what a close-up needs. A car or van near the camera is several
  thousand triangles (about 5 000-15 000); a lamp, hydrant or bench a few hundred to a couple of
  thousand. Round parts get at least 24 sides near the camera.
- **Frame rate comes from LODs,** not from crude meshes: give every model at least three levels
  (close-up, mid at a fifth or so of the triangles, far at a few hundred) and instance them
  (`spawn_lod_at`). Check `ENGINE_FRAME_STATS=1` on a busy street.
- **Look before you push:** take a close-up screenshot of every new or changed model (a
  `HW_VIEW` for it, the camera within 5 m) and compare it with a photo of a real 1950s car or
  object. If it would look out of place in a modern game, it is not done.
- Tools: AssetGenerator (`prop.assembly`, `organic.sculpt`; see M11's `tools/robots/`) for
  complex parts; OpenRouter for reference images and textures (`tools/openrouter/or.py`).

## Checks

```
scripts/check.sh        # before every push: fmt, clippy, blocker tests of the crates you touched
scripts/check.sh --daily # gameplay and slow tests too (CI's first run of the day); see docs/CHECKS.md
scripts/check.sh --on-demand # looks and balance tests (z-fighting, textures, ...): never run automatically
scripts/screenshot.sh   # renders the client headless to screenshots/client.png
cargo run -p hw-gen --example city_map -- 1 screenshots/city.svg   # a city plan as a map
scripts/dupcheck.sh     # duplicated code: same-name functions, body clones, repeated snippets
```

Copied functions are refused: `check.sh` fails on a function whose body is another file's but for
the names in it (`tools/dupcheck`, `no_new_copied_functions`); give the two one home, or list them
with the reason in `tools/dupcheck/known-copies.txt`. Other duplicated code: run `scripts/dupcheck.sh` now and then (after a milestone, before adding a
helper you suspect exists) and read `reports/repeated-code.md` first. It is a reading list, not
a gate; how to read it is in [`tools/dupcheck/README.md`](tools/dupcheck/README.md). Shared
geometry already lives in `hw_gen::geom` (`Polyline`, `signed_area`, `bounds`), `hw_gen::water::segment_distance`
and `hw_gen::urban::roadgrid` (roads near a point): use those rather than writing them again.

Playing together on one machine: `HW_HOST=1 cargo run -p hw-client` in one window,
`HW_JOIN=127.0.0.1:7777 cargo run -p hw-client` in another (or `cargo run -p hw-sim --bin
hw-headless` as the host). `crates/hw-sim/tests/join_over_udp.rs` tests the same.

Z-fighting: `cargo run --release -p hw-client --bin zfight -- <seed> [--cut N]` lists faces that fight
(where, which colours, which building), `-- <seed> --town <people>` a town's streets and junctions (add `--at X,Z` for the one square round a spot, in seconds, with the faces there and any road place nothing is drawn on);
`tests/no_zfighting.rs` in hw-client keeps the city and town streets clean, and
`ENGINE_ZFIGHT=1` marks spots in the game (the finder is Engine's, `engine::zfight`). Fix overlaps in the geometry, never by loosening the check.

Run `check.sh` before every push (the fast default: blocker tests only; `--daily` when you change
what a daily test covers). Tests have three tiers (docs/CHECKS.md): blockers (crash, saves, same
seed same world, network, memory, walking through solid things) run every time; a gameplay test,
or a blocker over ~10 s in a debug build, is `#[ignore = "daily (gameplay): ..."]` (or
`(slow blocker)`; `(timing, release build)` for one that holds the server to a time on the clock, which the daily run does in a release build); a test that only checks looks or balance (z-fighting, textures, model budgets,
levelling pace) is `#[ignore = "on demand (looks): scripts/check.sh --on-demand"]` (or `(balance)`)
and nothing runs it automatically. For client changes also take a screenshot and look at it.
On Linux the client needs `libasound2-dev`, and headless screenshots need `xvfb`,
`libxkbcommon-x11-0` and `mesa-vulkan-drivers`.

Commit code, specs and docs; never `target/`, `screenshots/` or `assets/out/`.
