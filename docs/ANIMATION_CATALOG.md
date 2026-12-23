# GeckoLib animation catalog

Source: the committed `mystical_steve.animation.json` on `main`.

The file contains **21 animation clips**. Durations are seconds from the JSON.

| Clip | Duration | Loop mode | State-machine use |
|---|---:|---|---|
| `pose_steve` | 1.00 | loop | Steve pose |
| `walk_steve` | 1.90 | loop | Steve walk |
| `walk_crawler` | 1.60 | loop | Crawler walk |
| `transform` | 10.40 | hold | Transformation variant 1 |
| `idle_crawler` | 3.20 | loop | Crawler idle, variant 1 |
| `walk_crawler_2` | 1.60 | loop | Crawler walk, variant 2 |
| `idle_crawler_2` | 3.20 | loop | Crawler idle, variant 2 |
| `transform_2` | 11.80 | hold | Transformation variant 2 |
| `run_crawler` | 0.26 | loop | Crawler run, variant 1 |
| `run_crawler_2` | 0.26 | loop | Crawler run, variant 2 |
| `idle_steve` | 3.00 | loop | Steve idle |
| `steve_walk_start` | 0.30 | hold | Steve walk start |
| `steve_walk_stop` | 0.30 | hold | Steve walk stop |
| `run_start` | 0.40 | hold | Run start, variant 1 |
| `run_stop` | 0.50 | hold | Run stop, variant 1 |
| `walk_to_run` | 0.30 | hold | Walk-to-run transition, variant 1 |
| `run_to_walk` | 0.40 | hold | Run-to-walk transition, variant 1 |
| `run_start_2` | 0.40 | hold | Run start, variant 2 |
| `run_stop_2` | 0.50 | hold | Run stop, variant 2 |
| `walk_to_run_2` | 0.30 | hold | Walk-to-run transition, variant 2 |
| `run_to_walk_2` | 0.40 | hold | Run-to-walk transition, variant 2 |

## Structural validation

- Geometry contains 40 named bones and 93 cubes.
- All bone names referenced by the animation clips exist in the geometry.
- The JSON does not define `walk_start`, `walk_stop`, `walk_start_2`, or `walk_stop_2`; the state machine does not reference them.
- `pose_steve` exists but is not selected by the current state machine.
- Transformation variants are separate alternatives and finish in the matching crawler idle animation.

## Resource location

`src/main/resources/assets/stevecrawler/geckolib/animations/entity/mystical_steve.animation.json`
