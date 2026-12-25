# Porting notes

## Source of truth

The source Java/Fabric mod remains unchanged at the repository root. The port reads the
latest working implementation from branch `animation-rework-25` (not `main`).
Original GeckoLib source files are kept in `reference/geckolib/`, outside the packaged `assets/` tree.

## Existing behavior to preserve

- Entity mode states: NORMAL, WATCHING, TRANSFORMING, CRAWLER.
- Detection/follow range: 160 blocks in the current Java implementation.
- Transform is server-timed and has two variants: 208 and 236 ticks.
- After transform completes, the crawler must enter its idle clip immediately.
- Steve clips: `pose_steve`, `idle_steve`, `steve_walk_start`, `walk_steve`, `steve_walk_stop`.
- Crawler clips include idle, walk/run start/stop, walk/run cycles and walk↔run transitions.
- Variant-specific crawler clips use the `_2` suffix.
- During a hunt, movement and facing must remain controlled by the target logic; no free-running look controller may rotate the entity away from its victim.
- The Java source's numerical combat values are retained as the first port values; movement, attack and hitbox values still require in-game balance checks.

## Model and animation conversion

The generated `src/model.rs` contains Horizon `ModelPart` polygons converted from the preserved
GeckoLib geometry, including individual face UVs and the complete parent/child bone tree. All 25
source clips are packed in `src/animation_data.bin`; `src/animation_data.rs` decodes them once and
linearly interpolates their position, rotation and scale tracks. The renderer consumes the
server-authoritative mode/variant payload, switches Steve/crawler bone visibility, and plays the
Steve, crawler and transformation clips. Transform elapsed time is rebased from the server tick
clock to the client entity-age clock; tests cover the offset and non-backwards behavior.

The copied GeckoLib `.geo.json` and `.animation.json` files are preserved under
`reference/geckolib/` for conversion. They are not directly executable by
Horizon: this port must register a Horizon model layer and implement an
`EntityRenderer` using the Horizon drawing API. The renderer can use a baked
`ModelPart` hierarchy; animation must be evaluated by Rust code against the
current entity render state/animation state.

## Entity and AI architecture

The native AI uses a server-side 160-block line-of-sight watch selector, a 40-tick lost-sight grace period, and the original 10-block transformation trigger. During crawler mode, a target-selector goal chooses and retains a visible Survival player (up to 100 ticks after line of sight is lost). The custom entity copies the vanilla zombie template, so its native melee goal supplies navigation and attacks while the target-selector part supplies the victim. The pinned 26.3 public goal API does not expose the later `GoalContext::attack` helper, so a custom movement goal cannot safely replace vanilla melee and still issue its own attacks. Stalking, flanking, ambush and retreat are not implemented in the source Java branch and remain a separate extension; actual Starling play-testing is also required.

The intended entity id is `happy:mystical_steve`. The content entity type schema does not expose dimensions, so the native `entity_size` hook filters by the resolved entity type and sets width 1.0, height 2.25 and eye height 2.0. Horizon content entity types are
declared in `data/happy/horizon/entity_type/`; a living type copies a supported vanilla
mob template. A native `EntityPart` can attach custom goals to that entity type.

Do not assume Fabric, GeckoLib, Java mixins, or Minecraft Java classes exist in Starling.
Use only symbols present in the pinned `.horizon/sdk/` API. If the public API cannot
express a required behavior, document the exact gap before considering a native mixin.
