# Happy — GeckoLib animation catalog

Runtime source: `src/main/resources/assets/stevecrawler/geckolib/animations/entity/mystical_steve.animation.json`.

Runtime animation clips: **29**. The clip names below match the current `crawler_animations.json` source.

| Clip | Declared length | Loop |
|---|---:|---|
| crawler_corpse | 0.05 s | hold_on_last_frame |
| crawler_corpse_2 | 0.05 s | hold_on_last_frame |
| crawler_death | 8.6 s | hold_on_last_frame |
| crawler_death_2 | 7.8 s | hold_on_last_frame |
| crawler_idle | 6.4 s | True |
| crawler_idle_2 | 6.4 s | True |
| crawler_run | 0.26 s | True |
| crawler_run_2 | 0.26 s | True |
| crawler_run_start | 0.4 s | hold_on_last_frame |
| crawler_run_start_2 | 0.4 s | hold_on_last_frame |
| crawler_run_stop | 0.8 s | hold_on_last_frame |
| crawler_run_stop_2 | 0.8 s | hold_on_last_frame |
| crawler_run_to_walk | 0.4 s | hold_on_last_frame |
| crawler_run_to_walk_2 | 0.4 s | hold_on_last_frame |
| crawler_walk | 1.6 s | True |
| crawler_walk_2 | 1.6 s | True |
| crawler_walk_start | 0.4 s | hold_on_last_frame |
| crawler_walk_start_2 | 0.4 s | hold_on_last_frame |
| crawler_walk_stop | 0.6 s | hold_on_last_frame |
| crawler_walk_stop_2 | 0.6 s | hold_on_last_frame |
| crawler_walk_to_run | 0.3 s | hold_on_last_frame |
| crawler_walk_to_run_2 | 0.3 s | hold_on_last_frame |
| steve_idle | 8.0 s | True |
| steve_pose | 1.0 s | True |
| steve_transform | 7.4 s | hold_on_last_frame |
| steve_transform_2 | 10.8 s | hold_on_last_frame |
| steve_walk | 1.9 s | True |
| steve_walk_start | 0.8 s | hold_on_last_frame |
| steve_walk_stop | 1.0 s | hold_on_last_frame |

All living clips explicitly scale `blood_pool` and `meat_splat` to zero. The death clips animate the blood pool; the corpse clips hold the final corpse pose. The entity uses one always-active animation controller, so there is no separate `blood_hide` controller.
