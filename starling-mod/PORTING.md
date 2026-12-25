# Porting notes

## Source of truth

The source Java/Fabric mod remains unchanged at the repository root. The port reads the
latest working implementation from branch `animation-rework-25`.

## Existing behavior to preserve

- Entity mode states: NORMAL, WATCHING, TRANSFORMING, CRAWLER.
- Detection/follow range: 160 blocks in the current Java implementation.
- Transform is server-timed and has two variants: 208 and 236 ticks.
- After transform completes, the crawler must enter its idle clip immediately.
- Steve clips: `pose_steve`, `idle_steve`, `steve_walk_start`, `walk_steve`, `steve_walk_stop`.
- Crawler clips include idle, walk/run start/stop, walk/run cycles and walk↔run transitions.
- Variant-specific crawler clips use the `_2` suffix.
- During a hunt, movement and facing must remain controlled by the target logic; no free-running look controller may rotate the entity away from its victim.
- The Java source's old numerical combat values are reference values only and must be checked against the Starling implementation and play-tested.

## Model and animation conversion

The generated `src/model.rs` contains Horizon `ModelPart` polygons converted from the preserved
GeckoLib geometry, including individual face UVs and the complete parent/child bone tree. The first
renderer pass draws the Steve pose and applies a basic walk swing from `LivingRenderState`; crawler
bone switching and clip-driven transforms are still pending.

The copied GeckoLib `.geo.json` and `.animation.json` files are preserved under
`assets/happy/reference/geckolib/` for conversion. They are not directly executable by
Horizon: this port must register a Horizon model layer and implement an
`EntityRenderer` using the Horizon drawing API. The renderer can use a baked
`ModelPart` hierarchy; animation must be evaluated by Rust code against the
current entity render state/animation state.

## Entity and AI architecture

The native AI currently has a target-selector goal that picks the nearest non-creative,
non-spectator online player within 150 blocks, plus a MOVE+LOOK pursuit goal that owns facing
and navigation while the target is farther than melee range. This is a first targeting pass;
line-of-sight policy, stalk/flank/ambush/retreat states and actual Starling play-testing remain.

The intended entity id is `happy:mystical_steve`. Horizon content entity types are
declared in `data/happy/horizon/entity_type/`; a living type copies a supported vanilla
mob template. A native `EntityPart` can attach custom goals to that entity type.

Do not assume Fabric, GeckoLib, Java mixins, or Minecraft Java classes exist in Starling.
Use only symbols present in the pinned `.horizon/sdk/` API. If the public API cannot
express a required behavior, document the exact gap before considering a native mixin.
