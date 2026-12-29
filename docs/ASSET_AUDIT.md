# Happy — asset and hitbox audit

This audit is based on the supplied animation/model archive, not on an older integration archive.

## Confirmed source properties

| Property | Observed value |
|---|---:|
| Geometry bones | 43 |
| Geometry cubes | 125 |
| Animation clips | 27 |
| PNG dimensions | 512 × 512 RGBA |
| Geometry-declared texture dimensions | 128 × 128 |
| Geometry visible bounds | 10 wide × 10 high |
| Entity collision dimensions in current code | 1.0 wide × 2.25 high |

## Items that must not be silently changed

1. **Texture dimension discrepancy:** the PNG is 512×512, while the geometry declares a 128×128 texture atlas. UV coordinates in the geometry reach approximately 108. Before changing either value, compare the actual UV layout in Blockbench or render the model; blindly scaling UVs can corrupt the texture mapping.
2. **Visual bounds vs collision box:** the geometry declares visible bounds of 9×6, while the entity collision box is 1×2.25. Visible bounds are a render-culling hint, not a collision-box specification. Bone rotations and animation poses must be inspected in-game before changing entity dimensions.
3. **Animation channels:** all bone names referenced by the 27 clips were checked against the 40 geometry bones; no unknown bone names were found.
4. **Animation mapping:** the rebuilt `SteveAnim` state machine maps all 27 clips, including `pose_steve`, and selects the matching `_2` clips for transformation variant 2.

## Required runtime checks

- Confirm the model is not clipped at the normal and transformed poses.
- Compare the collision box with the body and leg reach during idle, walk and run.
- Confirm the 512×512 texture is sampled correctly with the current 128×128 geometry UV declaration.
- Confirm both transform variants end in their matching crawler idle clips.
