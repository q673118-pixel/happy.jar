# Happy — death animation diagnosis

## Verified source relationship

The editable source is `assets/source/stevecrawler.bbmodel`.

- The source contains 43 named groups.
- `mystical_steve_death.geo.json` contains the same 43 bone names.
- All 43 death-model pivots and base rotations match the corresponding Blockbench groups (tolerance 0.001).
- The normal and death models have the same bone names and parent hierarchy, but 27 bones have different pivots and/or base rotations.

This means the death geometry is the authored Blockbench rig. It must not be replaced with the normal geometry merely because the two runtime geometries differ. The model split in `MysticalSteveModel` is intentional: normal geometry for ordinary states, death geometry during the death sequence.

## Death clips

| Clip | Length | Java duration | Playback |
|---|---:|---:|---|
| `death_crawler` | 8.6 s | 172 ticks | Hold last frame |
| `death_crawler_2` | 7.8 s | 156 ticks | Hold last frame |

Both clips reference all 43 death-rig bones. Their lengths match the server-side death timers.

## Important difference between variants

`death_crawler_2` sets the scale of these bones to zero:

- `body`
- `right_arm`, `right_forearm`
- `left_arm`, `left_forearm`
- `right_leg`, `right_shin`
- `left_leg`, `left_shin`

This hides those model parts for the entire clip. It is a confirmed property of the current animation JSON, not a GeckoLib rendering guess. Whether that disappearance is intentional is a design decision; do not silently replace those values without checking the intended second death variant in-game.

## Curved reference from TBS 2.0

TBS 2.0's Curved death animation uses a different skeleton and animation runtime (Brokencore). Its bone names and hierarchy do not match Happy's rig, so the clip cannot be copied directly into Happy. Useful transferable references are timing, movement rhythm, easing, and the use of a separate floor-effect bone.

## What this audit rules out

- The death geometry is not an unrelated skeleton.
- The Java death timers do not disagree with the two clip lengths.
- The death clips do not reference missing bones.
- A blanket switch to the normal geometry would be an unsupported fix and could reintroduce the pivot mismatch.

## Remaining in-game verification

The repository validator can prove resource structure and source-rig consistency, but cannot prove the rendered pose. The remaining checks are visual:

1. Confirm the selected death variant is the one expected.
2. Check whether the second variant is supposed to hide the body and limbs.
3. Compare the final pose and limb placement in-game with the Blockbench source.
4. Check the same corpse after leaving render distance and returning.

## Runtime transition correction

The death model is switched in as soon as the death sequence starts. The previous animation controller state could still be crossfaded for 2 ticks onto the newly selected death rig. Since 27 bones have different pivots and/or base rotations between the normal and death geometries, that crossfade could apply a locomotion pose to the wrong rig during the transition.

The state-to-frame mapping now uses a 0-tick blend for `DEATH` (as it already did for `TRANSFORM`). This keeps the death geometry and death clip switching atomically instead of blending a walk/run pose across the rig swap.
