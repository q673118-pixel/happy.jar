# Happy

A Minecraft Java horror mod built for **Minecraft 1.21.11** using Fabric and GeckoLib.

Happy focuses on atmospheric encounters, custom entities, animation-driven presentation, and a cohesive in-game experience. The project is under active development.

## Platform

- Minecraft Java Edition **1.21.11**
- Fabric Loader **0.20.1**
- Fabric API **0.141.7+1.21.11**
- Java **25** for the current automated build

## Build

The project uses Gradle. To build locally, run:

```bash
gradle --no-daemon build
```

GitHub Actions builds the mod, remaps the resulting JAR for Fabric, and publishes it as a downloadable workflow artifact. Artifacts are available from the repository's **Actions** tab and are retained for 14 days.

## Development

The source code and resources are organized by responsibility:

- Entity logic and AI
- Client-side rendering and animation
- Item and entity registration
- GeckoLib models, textures, and animation resources
- Project documentation and asset validation

See [docs/PROJECT_STRUCTURE.md](docs/PROJECT_STRUCTURE.md) for the source tree overview.

## Assets

Runtime entity assets are stored under:

`src/main/resources/assets/stevecrawler/`

The internal resource namespace is retained for compatibility with existing registrations.

## Status

Happy is a work in progress. Builds and runtime behavior may change between versions. No release should be considered stable unless it is explicitly marked as such.
