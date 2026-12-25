# Performance check: 0.338 (cebfbd1) against 0.359 (6a62826), 2026-12-25

**State of the PC: the screen was locked for every run** (LockApp in front). With vsync on, as
`scripts\bench.bat` runs it, Windows hands the game about 4 frames a second, so those runs say
nothing about the game. I ran everything a second time with `ENGINE_PRESENT_MODE=immediate`
(frames are not held for the display); those reach 95 fps and are the ones to read. Old and new
ran in the same state, turn about. All runs: fresh `HW_PROFILE_DIR`, `ENGINE_AUDIO=0`,
`HW_HOUR=12`, `HW_PACKS` pointing at the polish worktree's packs (0.55.2 for both), no hwpk or
MetaHumans. Both versions use the same Engine (beca403).

## Frame times (ms) and fps

Uncapped (`ENGINE_PRESENT_MODE=immediate`), two runs each:

| Run | median | 99% | worst | fps | hitches |
| --- | --- | --- | --- | --- | --- |
| street, new 0.359 | 9.4 / 9.5 | 25.7 / 24.2 | 157.5 / 180.5 | 95.2 / 95.1 | 26 / 19 |
| street, old 0.338 | 9.5 / 9.4 | 24.3 / 24.7 | 159.0 / 179.2 | 95.8 / 95.2 | 19 / 21 |
| flight, new 0.359 | 14.7 / 15.0 | 33.2 / 35.3 | 317.1 / 303.5 | 62.7 / 62.1 | 69 / 72 |
| flight, old 0.338 | 14.9 / 15.2 | 35.3 / 36.4 | 281.6 / 296.4 | 62.2 / 61.1 | 58 / 57 |
| street + invasion, new | 11.3 | 32.4 | 179.3 | 78.9 | 38 |
| street + march, new | 9.8 | 28.0 | 221.5 | 90.6 | 30 |
| street, 3 laps of 60 s, new | 9.7 | 20.9 | 214.7 | 96.0 | 133 |
| street, Engine timings on, new | 15.0 | 41.2 | 190.5 | 60.7 | 43 |
| flight, Engine timings on, new | 20.3 | 49.0 | 306.8 | 46.1 | 24 |

As specified (vsync on, screen locked):

| Run | median | 99% | worst | fps |
| --- | --- | --- | --- | --- |
| street, new | 232.4 | 535.2 | 540.3 | 3.9 |
| street, old | 233.9 | 536.9 | 552.4 | 4.0 |
| flight, new | 230.0 | 531.7 | 539.1 | 4.0 |
| flight, old | 221.2 | 533.3 | 537.9 | 4.0 |
| street, Engine timings on, new | 252.4 | 524.9 | 528.3 | 3.9 |
| flight, Engine timings on, new | 252.2 | 513.2 | 524.0 | 4.0 |

The game's own update in those locked runs: street 8.4 ms median for both versions, flight
11.2 (new) and 11.4 (old).

## Top five update sections, new version (ms a frame on average / worst frame)

| street | flight |
| --- | --- |
| town 2.00 / 23.7 | town 2.43 / 21.3 |
| crowd and traffic 1.28 / 10.5 | crowd and traffic 1.96 / 15.3 |
| camera 0.97 / 3.5 | camera 1.48 / 14.7 |
| people built 0.17 / 61.1 | people built 0.26 / 52.0 |
| heroes 0.13 / 9.1 | heroes 0.17 / 9.7 |

0.338 has the same five with the same numbers (town 2.03, crowd and traffic 1.27, camera 0.98
on the street).

## Long run (3 laps)

| lap | frames | ms a frame | memory in use |
| --- | --- | --- | --- |
| 1 | 11535 | 10.4 | 4989 MB |
| 2 | 11351 | 10.6 | 5112 MB |
| 3 | 11692 | 10.3 | 5354 MB |

The report says "growth: none (frame time and every count level off)". Memory still rose by
365 MB from lap 1 to lap 3 (3878 MB at the start, 5531 MB at most); mesh memory on the card
went 1402, 1443, 1462 MiB and geometry pages 152, 154, 157.

## Hitch logs

Counts are the benchmark's own (the measured minute); the three worst are from the log, loading
frames left out.

- **street, new and old (uncapped):** 19 to 26; worst 50 to 65 ms. All three worst in every
  run are at 76 to 77 s game time with a game update of about 5 ms and 35 to 55 ms in Engine's
  "sync" phase. The benchmark's worst frame (157 to 180 ms) is in the first seconds of the
  measured minute, while people are still being built (people built: 49 to 61 ms worst).
- **flight, new and old (uncapped):** 57 to 72; worst about 300 ms at 85 s: section "news"
  takes 282 to 295 ms (old: 262 to 275 ms) while the next area's people and traffic load.
  Second about 130 ms at 49 s: "dystopia" 44 to 47 ms plus 70 to 78 ms Engine sync. Third 40 to
  49 ms, Engine side.
- **invasion:** 38; worst 60.6, 58.1, 46.0 ms, the same Engine sync at 77 s; "radio" 2 to
  3.5 ms is the largest game section.
- **march:** 30; worst 147 ms at 57 s: "robots" 43 ms plus 99 ms in Engine; then 61.5 and
  56.1 ms, Engine sync at 77 s.
- **long run:** 133 (20 to 26 a minute, steady); worst 214.7 ms at 215 s: "props and damage"
  147 ms, with one town cell drawn on the main thread; then 94.7 and 93.9 ms in Engine
  (animation 18 ms, sync 70 ms).
- **fight with a thrown car:** 26 in 1566 frames; worst 159.1 ms (frame 459: "dystopia" 52 ms,
  Engine sync 97 ms), 92.5 ms (frame 412: "sky and lights" 47.8 ms), 76.0 ms (frame 406:
  "dystopia" 24.6 ms). The lift itself (frame 405) 70.5 ms, the throw (frame 524) 37.4 ms
  ("heroes" 16.8 ms). Frame rate: 91 to 108 fps before, 58 fps in the two seconds after the
  throw, 80 to 126 after.
- **vsync runs with the screen locked:** 16 to 48 written, 13 or 14 slow-stretch reports each,
  worst 524 to 552 ms: every one is Engine waiting for the display (game update 7 to 13 ms).

## Shots

- `heave-lift.png`, `heave-crash.png`: the car held up, and the car in the house wall.
- `cone-ray-fan-1.png` (frame 244), `cone-ray-fan-2.png` (frame 245): Ray Burst. Three thin
  green rays, one to each enemy, each ending in a small spark. **Not a fan of eleven.** None of
  the frames asked for (184 to 238) shows any ray; the burst is on screen from frame 244 to
  about 252, and from 245 a white-green glow grows round the hero until it covers the figure.

## Checks

- Z-fighting (`zfight 1`, `zfight 1 --town 40000`): 0 fighting pairs in the city (20.4 million
  triangles) and in the town's streets (1.0 million). The city has 29079 doubled faces of one
  look (same colour on top of each other, 1.0 km²).
- Duplicated code (`scripts/dupcheck.sh`): 331 files, 6536 functions; 126 clusters of copied
  bodies, 92 of them under different names; 867 repeated snippets. Largest: `stove`/`radio`
  in interior/pieces.rs (480 tokens), three `add_*_clip` in poses.rs (395), `add_audience_clips`/
  `add_fan_clips` (369), `Masses::mansard`/`block` in skyline.rs (334), `Workers::start` in
  skyline.rs and townmesh.rs (279).

## Files

`bench/<run>.txt` the benchmark report, `bench/<run>.hitches.log` its hitch log,
`bench/<run>.engine-stderr.txt` Engine's timings (runs named `-engine`, and the fight's frame
stats). `-immediate` means uncapped; without it, vsync on a locked screen. `small/` holds JPEG
copies of the shots, 1600 px wide.
