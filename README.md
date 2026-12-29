# Happy — Fabric 1.21.11

**Happy** is a horror entity mod for Minecraft Java 1.21.11. The project separates server-side AI, client rendering, animation state, item registration, and GeckoLib resources.

## Build

| Component | Version |
|---|---|
| Minecraft | 1.21.11 |
| Fabric Loader | 0.20.1 |
| Fabric API | 0.141.7+1.21.11 |
| Fabric Loom | 1.20.1 |
| Java | 21 |
| GeckoLib | 5.4.7 (bundled) |

Run `gradle build`. GitHub Actions builds the remapped JAR and uploads it as an artifact named `Happy-<run number>`.

## Entity behavior

- Mystical Steve wanders until it sees a visible player in Survival mode.
- It stops and watches the player.
- At 10 blocks or closer, it randomly selects one of two transformation variants.
- Transformation durations are 7.4 and 10.8 seconds.
- After transformation, the animation state machine switches to the matching crawler idle clip.
- The crawler detects visible Survival players up to 160 blocks away using an extended block ray test (vanilla line-of-sight checks stop at 128 blocks).
- It uses vanilla path navigation, periodically recalculates its route, and searches the last visible player position after losing sight.
- It pursues at full movement speed and attacks when its expanded melee hitbox overlaps a visible player, with a 10-tick cooldown.
- It has 500 health and remains damageable in Survival.
- The spawn egg is registered in the creative inventory.
- Russian and English item names are provided.

## Project layout

See [docs/PROJECT_STRUCTURE.md](docs/PROJECT_STRUCTURE.md) for the folder map and the responsibility of each package.

## GeckoLib assets

Expected resource paths:

- Model: `src/main/resources/assets/stevecrawler/geckolib/models/entity/mystical_steve.geo.json`
- Animations: `src/main/resources/assets/stevecrawler/geckolib/animations/entity/mystical_steve.animation.json`
- Texture: `src/main/resources/assets/stevecrawler/textures/entity/mystical_steve.png`

The committed GeckoLib resources contain one 43-bone model, a 512×512 RGBA texture, and exactly 27 animation clips. The state machine uses all 27 clips, including both crawler variants, walk/run transitions, and both death clips. The model, animation JSON, and texture are committed at the resource paths above.

## Technical compatibility note

The public mod name and built JAR use **Happy**. The internal Fabric mod ID and Java package remain `stevecrawler` for now, so existing resource identifiers and registry references are not changed by this branding update.
