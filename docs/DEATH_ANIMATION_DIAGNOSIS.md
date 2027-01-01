# Happy — single-rig animation correction

## Canonical model

All entity states now use exactly one runtime geometry:

- `src/main/resources/assets/stevecrawler/geckolib/models/entity/mystical_steve_death.geo.json`

The former `mystical_steve.geo.json` runtime geometry is removed. `MysticalSteveModel` always returns the death geometry, regardless of whether the entity is Steve, transforming, pursuing, or in its death sequence. This removes runtime geometry swapping and prevents a locomotion pose from being crossfaded onto a different set of bone pivots/base rotations.

The single geometry contains 43 bones and matches the editable Blockbench source groups, including pivots and base rotations within 0.001.

## Death animation clock

Both death clips previously calculated the root fall rotation from `query.death_ticks`. Happy holds the entity at one health while the death animation plays, so the vanilla death-tick query does not represent this custom animation's elapsed time.

Both root expressions now use `query.anim_time * 20`, converting GeckoLib's animation time in seconds to ticks while preserving the original curve and timing. The server still synchronizes the controller position through `setAnimationTime` using the authoritative death-start timestamp.

GeckoLib documents `query.anim_time` as the current animation's elapsed time in seconds. The project uses GeckoLib 5.4.7 for Fabric 1.21.11.

## Death clips and variants

| Clip | Length | Java duration | Playback |
|---|---:|---:|---|
| `death_crawler` | 8.6 s | 172 ticks | Hold last frame |
| `death_crawler_2` | 7.8 s | 156 ticks | Hold last frame |

Both death clips animate all 43 bones and retain their existing authored poses. Variant 2 intentionally scales the human torso and limbs to zero; this remains a distinct crawler-focused death variant, not a geometry-resource swap.

## Transition behavior

The death state uses a zero-tick transition blend. The controller no longer crossfades the previous locomotion pose onto a different geometry because the geometry no longer changes at death.

## Validation

`scripts/validate_assets.py` now checks:

- only the canonical death geometry exists as a runtime model;
- all 43 geometry bones match the Blockbench source groups, pivots, and rotations;
- every animation references existing bones;
- required animation clips and death durations match Java timers;
- both death clips animate the complete rig;
- death root rotation expressions use `query.anim_time` and do not use `query.death_ticks`;
- the shared PNG texture is valid.

The validator and Gradle build can verify source structure and compilation. The final rendered pose still requires in-game verification for both death variants, Steve states, transformation, and re-entry after leaving render distance.
