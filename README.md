# SteveCrawler — Fabric 1.21.11

Fabric horror entity mod for Minecraft Java 1.21.11.

## Build

- Minecraft 1.21.11
- Fabric Loader 0.20.1
- Fabric API 0.141.7+1.21.11
- Fabric Loom 1.20.1
- Java target 21
- GeckoLib 5.4.7 (bundled)

Run `gradle build`. GitHub Actions builds the remapped JAR and uploads it as an artifact.

## Entity behavior

- Mystical Steve wanders until it sees a visible player in Survival mode.
- It stops and watches the player.
- When the player approaches within 2.5 blocks, one of two transformation variants is selected at random.
- The transformation durations are 10.4 and 11.8 seconds.
- The crawler detects visible Survival players up to 50 blocks away and uses vanilla path navigation to route around obstacles, periodically recalculating its route.
- The crawler keeps pursuing at close range and attacks within 4.5 blocks, with a 20-tick attack cooldown.
- The crawler has 500 health (250 hearts) and is damageable and killable in Survival.
- The spawn egg is registered in the creative inventory.
- RU/EN names are provided.

## Model conversion

The authoritative converted source is `mystical_steve_geckolib5.zip`. Its model contains 40 bones and 93 cubes; its animation file contains 21 animations. Both transformation variants are alternatives, not sequential phases.

GeckoLib 5 expects model and animation resources under `assets/<modid>/geckolib/`, and the entity texture under `assets/<modid>/textures/entity/`.

The conversion is not considered complete until the model, animation and texture files are packaged in the mod and the in-game renderer is tested.
