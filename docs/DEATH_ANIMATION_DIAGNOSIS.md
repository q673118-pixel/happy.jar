# Happy — original geometry restored for all states

## Runtime model

All entity states use the original geometry resource:

- `src/main/resources/assets/stevecrawler/geckolib/models/entity/mystical_steve.geo.json`

`MysticalSteveModel` points to this resource for Steve, transformation, Crawler movement, and death. The alternate `mystical_steve_death.geo.json` was removed. This restores the original pivots and base rotations expected by the existing non-death animation tracks.

The death clips use the original crawler tracks from commit `d4ddd87`, which pose correctly on this geometry. Their visual result still needs an in-game check.

## Death animation timing

The Java death timers remain 172 ticks and 156 ticks for the two variants. The `root` bone is not rotated by the death clips. The texture remains the shared `mystical_steve_death.png` resource.

## Validation

The asset validator checks the restored model, animation bone references, required clips, death durations, full-rig coverage, keyframe bounds, and PNG validity. In-game verification is still required for the death poses.
