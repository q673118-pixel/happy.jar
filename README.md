# Happy

A Minecraft Java horror mod built for **Minecraft 1.21.11**, using Fabric and GeckoLib 5.

## Requirements

- Minecraft Java Edition 1.21.11
- Fabric Loader 0.20.1
- Fabric API 0.141.7+1.21.11
- Java 25 for the automated build (bytecode target: Java 21)

## Build

Run:

```bash
gradle --no-daemon build
```

GitHub Actions validates the packaged GeckoLib resources, builds the remapped Fabric JAR, and uploads it as a workflow artifact. Open the repository's **Actions** tab to access the latest build.

## Repository map

| Path | Purpose |
|---|---|
| `src/main/java/` | Mod initialization, entity behavior, animation state machine, rendering and items |
| `src/main/resources/` | Fabric metadata and runtime game resources |
| `assets/source/` | Editable source assets, including the Blockbench project |
| `assets/archive/` | Preserved older asset drafts; not packaged in the mod |
| `docs/` | Project structure, animation catalog and asset notes |
| `scripts/validate_assets.py` | Checks model JSON, animation references and shared texture |
| `.github/workflows/build.yml` | Automated validation and build |

## Runtime resources

The internal Minecraft namespace remains `stevecrawler` for compatibility.

- Models: `src/main/resources/assets/stevecrawler/geckolib/models/entity/`
- Animation set: `src/main/resources/assets/stevecrawler/geckolib/animations/entity/mystical_steve.animation.json`
- Shared entity texture: `src/main/resources/assets/stevecrawler/textures/entity/mystical_steve_death.png`

The Java animation state machine selects clips from the single animation set. The renderer uses the shared texture for every state and selects the appropriate geometry.

## Project status

Happy is under active development. Builds and runtime behavior may change between versions.
