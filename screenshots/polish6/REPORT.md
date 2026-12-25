# Hitch fixes in 0.365 and 0.366, measured 25 December 2026

PC: RTX 5070, 12 threads, screen locked the whole time. All runs uncapped
(`ENGINE_PRESENT_MODE=immediate`), `HW_HOUR=12` for the benchmarks, `ENGINE_AUDIO=0`, a new
empty `HW_PROFILE_DIR` each, one game at a time for every timing run. "Before" is 0.359 from
`screenshots/polish5`.

## What is valid and what is not

Another project (Solvane) built and ran its game on this PC for most of the afternoon. Only
the runs below had no Solvane build or game beside them (checked every half second). Everything
else is in `bench/invalid/` and is not used here.

| Run | Version | Valid | fps | median ms | 99% ms | worst ms (report) | hitches |
| --- | --- | --- | --- | --- | --- | --- | --- |
| flight | 0.366 | yes | 62.5 | 15.0 | 34.5 | 103.2 | 51 |
| flight (second) | 0.365 | yes | 62.4 | 14.9 | 35.3 | 149.4 | 70 |
| flight (first) | 0.365 | no valid run | | | | | |
| street | 0.365 | yes | 90.8 | 9.7 | 27.6 | 169.1 | 29 |
| thrown-car fight | 0.366 | yes | 87 (1573 frames in 18.1 s after loading) | about 11 | not measured | 71.4 | 24 written |
| thrown-car fight | 0.365 | no valid run (three tries, Solvane each time) | | | | | |
| street + colossus march | 0.366 | yes | 74.3 | 11.6 | 54.3 | 117.4 | 31 |
| flight | 0.359 (before) | | 62.7 | 14.7 | 33.2 | 317.1 | 69 |
| street | 0.359 (before) | | 95.2 | 9.4 | 25.7 | 157.5 | 26 |
| street + march | 0.359 (before) | | 90.6 | 9.8 | 28.0 | 221.5 | 30 |

The fight has no benchmark report, so its fps comes from Engine's frame statistics and there
is no 99% value. Street on 0.366 was not asked for and not measured.

The benchmark report's "worst" frame is larger than the largest hitch in the hitch log in
three runs (flight 0.366: 103.2 against 62.3; flight 0.365: 149.4 against 130.2; march 0.366:
117.4 against 91.5). The report says nothing about which frame that was, so I cannot name
its cause.

## Flight

- Traffic square swap ("new people and traffic square swapped in", at 86 s):
  - 0.366: largest hitch within 2 s after it 42.8 ms (game update 9.8 ms, Engine 33.0 ms;
    sections crowd and traffic 3.1, camera 2.7, town 2.4).
  - 0.365: 32.1 ms (game update 20.5 ms; sections news 8.3, crowd and traffic 7.3).
  - Before: about 300 ms led by news. The fix holds. Each run shows one swap.
- Dystopia's edge (49.7 s):
  - 0.365: 130.2 ms, led by `robot works` 42.9 ms, Engine 81.9 ms (sync 79.7). No better
    than before (130 ms, dystopia 44 to 47 ms): the cost only moved into `robot works`.
  - 0.366: 62.3 ms, led by `robot works` 23.1 ms, Engine 32.9 ms (sync 30.3). The frames
    before and after have `robot works` at 8.2, 6.2, 3.8 and 4.9 ms. `dystopia edge`,
    `tesla tower` and `watchers` never reach 5 ms in a flight hitch.
- Longest hitch of each run: 0.366 the 62.3 ms above; 0.365 the 130.2 ms above.

## 'town cells drawn on the main thread' and 'props and damage'

In every valid run: one line with 'town cells drawn on the main thread', and it is the
loading frame (frame 1). None in a hitch after loading. 'props and damage' above 20 ms:
0 in every run, also in the thrown-car fight on 0.366.

## Thrown-car fight (0.366)

Lifted the Cruiser, "threw it: true", 1577 frames, closed by itself.

| | Before (0.359) | 0.366 |
| --- | --- | --- |
| worst | 159.1 ms, dystopia | 71.4 ms, `robot works` 22.9 ms, Engine 40.1 ms |
| second | 92.5 ms, sky and lights | 54.5 ms, the lift (frame 407), heroes 14.7 ms |
| lift | 70.5 ms | 54.5 ms |
| throw | 37.4 ms | 31.7 ms (frame 513, heroes 16.9 ms) |
| after the crash | 58 fps for 2 s | last hitch 28.5 ms at frame 537, none after |

`tesla tower` leads one 48.9 ms hitch with 6.5 ms (frame 409).

Picture `thrown-car-house-0366.jpg` (frame 700, about 3 s after the throw): the car sticks in
the house, the wall is open and the room behind it with stairs and an armchair shows. The
house is there once, not doubled and not missing. `thrown-car-dust-0366.jpg` (frame 620)
shows the dust cloud just after the hit, with the shop front still closed beside it.

## Colossus march (0.366)

The colossus arrives at about 65 s in this run (loading took longer than before, so not
57 s). Worst hitches there: 76.6 ms (robots 10.5 ms, Engine 59.5 ms, sync 53.6), 76.3 ms
(robots 9.7), 73.6 ms (robots 23.3 ms, Engine 41.6 ms). Before: 147 ms with robots 43 ms
plus 99 ms in Engine. The largest hitch of the run, 91.5 ms, is at 43 s right after loading
(Engine 82.8 ms), not at the arrival.

Picture `colossus-march-0366.jpg` (frame 1700, from above): hull, turret with cannon and all
four legs with their lit joints are there. It is the only angle I got: the close view
(`HW_VIEW=colossus_close`) ended inside a tree.

## Time of day (0.366, real graphics card)

`HW_SEED=1 HW_POP=40000 HW_TITLE=0`, hero on a street looking along it, sky in view
(`HW_CAM_TURN=90 HW_CAM_PITCH=10`), frame 300. No green cast at 17.5: the picture is warm
orange, and green is below red in both halves.

| Hour | upper half R / G / B | lower half R / G / B |
| --- | --- | --- |
| 15 | 129 / 119 / 98 | 89 / 83 / 71 |
| 17.5 | 100 / 81 / 59 | 68 / 54 / 38 |
| 18.5 | 101 / 95 / 92 | 106 / 95 / 78 |

Averages include the interface drawn over the picture.

## Checks (0.366)

- Z-fighting: city seed 1, 20,396,163 triangles, 0 fighting pairs, 29,079 doubled faces of
  one look. Town of 40000, streets: 1,021,589 triangles, 0 fighting pairs, 0 doubled faces.
- Duplicate code: 331 files, 6560 functions, 125 clusters of copied bodies (92 under
  different names), 875 repeated snippets. Last round: 126 clusters, 867 snippets.

## What went wrong

- The first two rounds of runs (15:07 to 16:41 UTC) all had a Solvane build or game beside
  them. Flight then showed 37 to 54 fps and up to 228 hitches. Not results.
- 0.365 has only one valid flight and no valid thrown-car fight, so the fight's "before"
  is 0.359, not 0.365.
- I ran screenshot runs three at a time twice (16:52 to 17:02 and 17:17 to 17:27 UTC), which
  took memory Solvane was waiting for. No timing run overlapped them.
- One colossus screenshot run of mine (17:36 to 17:44 UTC) overlapped a Solvane run whose
  lock file was missing. No timing run of mine fell in those minutes; the valid march ran
  17:34:18 to 17:35:57 UTC with no Solvane process.
- No game code was changed. `C:\Projekte\HeroWorld` was not touched.
