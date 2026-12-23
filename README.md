# SteveCrawler — Fabric 1.21.11

A Fabric horror entity mod for Minecraft Java 1.21.11.

## Build

- Minecraft: 1.21.11
- Fabric Loader: 0.20.1
- Fabric API: 0.141.7+1.21.11
- Fabric Loom: 1.20.1
- Java bytecode target: 21
- Gradle runtime: 25 / Gradle 9.9.4
- GeckoLib: 5.4.7 (bundled)

Run `gradle build`. GitHub Actions also builds the remapped JAR and uploads it as an artifact.

## Current implementation

- Mystical Steve entity registration and default attributes.
- Wandering AI; watches a visible Survival player and stops moving.
- Starts one of two transformation variants when the player approaches.
- Transformation timing follows the source animations: 10.4 s and 11.8 s.
- GeckoLib animation state machine for Steve idle/walk, both transformations, and both crawler idle/walk variants.
- Mystical Steve spawn egg, creative tab registration, client renderer, and RU/EN names.

## Importing the v23 source assets

The original model and animation files are not checked into this repository yet. Upload the exact `SteveCrawler_v23.zip` archive to the repository root (same level as this README). The Gradle task `unpackSteveCrawlerAssets` automatically copies and renames these three files into GeckoLib's resource locations during `processResources`:

- `stevecrawler.geo.json` → `assets/stevecrawler/geckolib/models/entity/mystical_steve.geo.json`
- `stevecrawler.animation.json` → `assets/stevecrawler/geckolib/animations/entity/mystical_steve.animation.json`
- `stevecrawler.png` → `assets/stevecrawler/textures/entity/mystical_steve.png`

The archive's bone hierarchy and animation keyframes are not rewritten by this import step. If the archive is absent, the task is skipped; the project can compile, but the entity will not have its final model/animation resources at runtime.

## Stages

1. Project bootstrap and Fabric build configuration.
2. Source geometry and texture import.
3. GeckoLib animation integration and entity AI.
4. Spawn egg, resource validation, and in-game QA.

The source assets and an in-game client test are still required before calling the port complete.
