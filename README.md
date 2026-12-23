# SteveCrawler — Fabric 1.21.11

Horror entity mod for Minecraft Java 1.21.11. The project separates server-side AI, client rendering, animation state, item registration, and GeckoLib resources.

## Build

| Component | Version |
|---|---|
| Minecraft | 1.21.11 |
| Fabric Loader | 0.20.1 |
| Fabric API | 0.141.7+1.21.11 |
| Fabric Loom | 1.20.1 |
| Java | 21 |
| GeckoLib | 5.4.7 (bundled) |

Run `gradle build`. GitHub Actions builds the remapped JAR and uploads it as an artifact.

## Entity behavior

- Mystical Steve wanders until it sees a visible player in Survival mode.
- It stops and watches the player.
- At 2.5 blocks or closer, it randomly selects one of two transformation variants.
- Transformation durations are 10.4 and 11.8 seconds.
- After transformation, the animation state machine switches to the matching crawler idle clip.
- The crawler detects visible Survival players up to 160 blocks away.
- It uses vanilla path navigation, periodically recalculates its route, and searches the last visible player position after losing sight.
- It pursues at full movement speed and attacks within 4.5 blocks, with a 20-tick cooldown.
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

The latest supplied animation archive was inspected: it contains one 40-bone model, a 512×512 RGBA texture, and 25 animation clips. The ZIP extraction dependency has been removed from Gradle. The three binary/JSON assets still need to be committed at the resource paths above before the JAR is self-contained; this is tracked as unfinished work rather than described as complete.
