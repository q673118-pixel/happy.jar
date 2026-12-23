# SteveCrawler — Fabric 1.21.11

Native Minecraft Java Edition mod targeting **Fabric 1.21.11**.

Repository: `q673118-pixel/happy.jar`

## Planned implementation

1. **Bootstrap:** Fabric project, pinned toolchain, GitHub Actions build.
2. **Model:** import the current `SteveCrawler_v23` geometry and 512×512 texture without changing its bone hierarchy.
3. **Animation:** port the Bedrock keyframes and preserve both transformation variants (`body` and `body_2`).
4. **Entity:** Mystical Steve AI — wander, notice a Survival player, stop and stare, then transform when approached.
5. **Summoning and QA:** spawn egg, multiplayer/server checks, performance checks, release JAR.

The two transformation variants are alternatives selected at random, not sequential animation stages.

## Toolchain

- Minecraft 1.21.11
- Fabric Loader 0.20.1
- Fabric API 0.141.7+1.21.11
- Fabric Loom 1.20
- Gradle 9.9.4
- Java 21 bytecode target (CI runs Gradle on JDK 25)

The versions follow the official Fabric 1.21.11 example project/toolchain. See the Fabric documentation before changing the toolchain.

## Build

GitHub Actions runs `gradle build` and uploads the remapped mod JAR from `build/libs/`.

The current bootstrap stage only verifies the Fabric project skeleton. It does not yet contain the entity, model, AI, or animations.
