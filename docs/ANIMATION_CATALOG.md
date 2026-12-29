# Happy — GeckoLib animation catalog

Source: `src/main/resources/assets/stevecrawler/geckolib/animations/entity/mystical_steve.animation.json`.

The resource contains **exactly 27 animation clips**. The state machine in
`SteveAnim.java` selects every clip. Variant 2 uses the matching `_2` clip
for each crawler state; the original Steve clips are shared before transformation.

| Clip | Duration | Loop mode | State-machine use |
|---|---:|---|---|
| `pose_steve` | 1.00 s | loop | Initial spawn pose |
| `walk_steve` | 1.90 s | loop | Steve walking |
| `walk_crawler` | 1.60 s | loop | Crawler walking, variant 1 |
| `transform` | 7.40 s | hold | Transformation, variant 1 |
| `idle_crawler` | 3.20 s | loop | Crawler idle, variant 1 |
| `walk_crawler_2` | 1.60 s | loop | Crawler walking, variant 2 |
| `idle_crawler_2` | 3.20 s | loop | Crawler idle, variant 2 |
| `transform_2` | 10.80 s | hold | Transformation, variant 2 |
| `run_crawler` | 0.26 s | loop | Crawler running, variant 1 |
| `run_crawler_2` | 0.26 s | loop | Crawler running, variant 2 |
| `idle_steve` | 6.00 s | loop | Steve idle |
| `steve_walk_start` | 0.30 s | hold | Steve starts walking |
| `steve_walk_stop` | 0.60 s | hold | Steve stops walking |
| `run_start` | 0.40 s | hold | Crawler starts running, variant 1 |
| `run_stop` | 0.80 s | hold | Crawler stops running, variant 1 |
| `walk_to_run` | 0.30 s | hold | Crawler accelerates from walk, variant 1 |
| `run_to_walk` | 0.40 s | hold | Crawler slows to walk, variant 1 |
| `run_start_2` | 0.40 s | hold | Crawler starts running, variant 2 |
| `run_stop_2` | 0.80 s | hold | Crawler stops running, variant 2 |
| `walk_to_run_2` | 0.30 s | hold | Crawler accelerates from walk, variant 2 |
| `run_to_walk_2` | 0.40 s | hold | Crawler slows to walk, variant 2 |
| `walk_stop` | 0.60 s | hold | Crawler stops walking, variant 1 |
| `walk_stop_2` | 0.60 s | hold | Crawler stops walking, variant 2 |
| `walk_start` | 0.40 s | hold | Crawler starts walking, variant 1 |
| `walk_start_2` | 0.40 s | hold | Crawler starts walking, variant 2 |
| `death_crawler` | 8.60 s | hold | Death animation, variant 1 |
| `death_crawler_2` | 7.80 s | hold | Death animation, variant 2 |

## State-machine flow

- Spawn: `pose_steve` → `idle_steve`.
- Steve locomotion: `steve_walk_start` → `walk_steve` → `steve_walk_stop`.
- Transformation: `transform` or `transform_2`, selected by the entity's synchronized variant.
- Death: `death_crawler` or `death_crawler_2`, selected by the same synchronized variant.
- Crawler idle/walk: `idle_crawler` → `walk_start` → `walk_crawler` → `walk_stop` → `idle_crawler`.
- Crawler run: idle uses `run_start`; walking uses `walk_to_run`; running uses `run_crawler`; deceleration uses `run_to_walk`; a full stop uses `run_stop`.
- Every crawler state selects the corresponding `_2` animation when variant 2 is active.
- Transformation completion returns to the matching crawler idle state.

## Structural validation

- Geometry contains 43 named bones and 125 cubes.
- Every bone referenced by the 25 source clips exists in the geometry.
- All 25 animation names are represented by the state machine's base states and
  variant-2 suffix selection.
- Hold clips use GeckoLib's play-and-hold behavior; looping clips use loop playback.
