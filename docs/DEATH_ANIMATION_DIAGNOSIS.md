# Happy — original geometry restored for all states

## Runtime model

All entity states use the original geometry resource:

- `src/main/resources/assets/stevecrawler/geckolib/models/entity/mystical_steve.geo.json`

`MysticalSteveModel` points to this resource for Steve, transformation, Crawler movement, and death. The alternate `mystical_steve_death.geo.json` was removed. This restores the original pivots and base rotations expected by the existing non-death animation tracks.

The death animation clips and their timing remain in the shared animation resource. Their visual result must be checked in-game because they were authored against the removed death-specific geometry.

## Death animation timing

The death root rotation expressions continue to use `query.anim_time * 20`; the Java death timers remain 172 ticks and 156 ticks for the two variants. The texture remains the shared `mystical_steve_death.png` resource.

## Validation

The asset validator checks the restored model, animation bone references, required clips, death durations, keyframe bounds, and PNG validity. In-game verification is still required for the death poses.
