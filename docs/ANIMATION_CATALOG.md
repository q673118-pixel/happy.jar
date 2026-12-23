# GeckoLib animation catalog

Source inspected: the supplied `SteveCrawler_smooth.zip` animation JSON. The file contains 25 clips. Durations below are seconds from the source JSON.

| Clip | Duration | Loop mode | State-machine use |
|---|---:|---|---|
| `pose_steve` | 1.00 | loop | Not currently selected by `SteveAnim` |
| `idle_steve` | 6.00 | loop | Steve idle |
| `walk_steve` | 1.90 | loop | Steve walk |
| `steve_walk_start` | 0.30 | hold | Steve walk start |
| `steve_walk_stop` | 0.60 | hold | Steve walk stop |
| `transform` | 10.40 | hold | Transformation variant 1 |
| `transform_2` | 11.80 | hold | Transformation variant 2 |
| `idle_crawler` | 3.20 | loop | Crawler idle, variant 1 |
| `idle_crawler_2` | 3.20 | loop | Crawler idle, variant 2 |
| `walk_crawler` | 1.60 | loop | Crawler walk, variant 1 |
| `walk_crawler_2` | 1.60 | loop | Crawler walk, variant 2 |
| `walk_start` | 0.40 | hold | Crawler walk start, variant 1 |
| `walk_start_2` | 0.40 | hold | Crawler walk start, variant 2 |
| `walk_stop` | 0.60 | hold | Crawler walk stop, variant 1 |
| `walk_stop_2` | 0.60 | hold | Crawler walk stop, variant 2 |
| `run_crawler` | 0.26 | loop | Crawler run, variant 1 |
| `run_crawler_2` | 0.26 | loop | Crawler run, variant 2 |
| `run_start` | 0.40 | hold | Run start, variant 1 |
| `run_start_2` | 0.40 | hold | Run start, variant 2 |
| `run_stop` | 0.80 | hold | Run stop, variant 1 |
| `run_stop_2` | 0.80 | hold | Run stop, variant 2 |
| `walk_to_run` | 0.30 | hold | Walk-to-run transition, variant 1 |
| `walk_to_run_2` | 0.30 | hold | Walk-to-run transition, variant 2 |
| `run_to_walk` | 0.40 | hold | Run-to-walk transition, variant 1 |
| `run_to_walk_2` | 0.40 | hold | Run-to-walk transition, variant 2 |

## Structural validation performed

- The geometry contains 40 named bones.
- Every bone name referenced by all 25 animation clips exists in the geometry.
- No unknown bone channels were found.
- The two transformation clips are distinct alternatives, not sequential stages.
- The animation state machine currently maps 24 of the 25 clips; `pose_steve` is present in the source but unused.

## Import requirement

Keep the source clip names unchanged when placing the JSON at:

`src/main/resources/assets/stevecrawler/geckolib/animations/entity/mystical_steve.animation.json`

The model and PNG must be placed at the paths listed in the README. Do not reintroduce archive extraction in Gradle.
