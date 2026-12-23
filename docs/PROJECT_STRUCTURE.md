# Project structure

This repository keeps runtime code grouped by responsibility. Keep game logic out of render classes and keep asset files under the standard Minecraft resource tree.

```text
happy.jar/
├── .github/
│   └── workflows/
│       └── build.yml             # CI build and JAR artifact upload
├── docs/
│   └── PROJECT_STRUCTURE.md      # This folder map
├── src/
│   └── main/
│       ├── java/dev/q673118/stevecrawler/
│       │   ├── SteveCrawlerMod.java       # Mod entry point and common initialization
│       │   ├── client/
│       │   │   ├── SteveCrawlerClient.java # Client renderer registration
│       │   │   └── MysticalSteveModel.java # GeckoLib model/texture/animation IDs
│       │   ├── entity/
│       │   │   ├── ModEntities.java        # Entity type and attributes registration
│       │   │   ├── MysticalSteveEntity.java# Server AI, transformation and combat
│       │   │   └── SteveAnim.java          # Client animation state machine
│       │   └── item/
│       │       └── ModItems.java           # Spawn egg registration
│       └── resources/
│           ├── fabric.mod.json
│           └── assets/stevecrawler/
│               ├── geckolib/
│               │   ├── models/entity/
│               │   │   └── mystical_steve.geo.json
│               │   └── animations/entity/
│               │       └── mystical_steve.animation.json
│               ├── textures/entity/
│               │   └── mystical_steve.png
│               ├── textures/item/
│               │   └── mystical_steve_spawn_egg.png
│               ├── models/item/
│               │   └── mystical_steve_spawn_egg.json
│               └── lang/
│                   ├── en_us.json
│                   └── ru_ru.json
├── build.gradle
├── gradle.properties
└── README.md
```

## Where to change things

| Task | Location |
|---|---|
| Detection, pursuit, target selection | `entity/MysticalSteveEntity.java` |
| Health, speed, attack damage | `entity/MysticalSteveEntity.java` → `createAttributes()` |
| Transform timing and random variant | `entity/MysticalSteveEntity.java` → `beginTransformation()` |
| Animation names, transitions and state flow | `entity/SteveAnim.java` |
| Model/texture/animation resource identifiers | `client/MysticalSteveModel.java` |
| Entity dimensions and client tracking | `entity/ModEntities.java` |
| Spawn egg | `item/ModItems.java` and `assets/stevecrawler/models/item/` |
| Display names | `assets/stevecrawler/lang/` |
| Build dependencies and resource processing | `build.gradle` |

## Resource rules

- Keep model, animation and texture files as ordinary files in `src/main/resources`.
- Do not add a Gradle task that extracts runtime assets from an archive.
- Keep GeckoLib animation identifiers in `SteveAnim.java` exactly synchronized with keys in the animation JSON.
- The two crawler variants use the `_2` suffix for the corresponding animation clips.
- The transformation clip must finish into `idle_crawler` or `idle_crawler_2`, not directly into a movement clip.
- Before release, inspect the built JAR and confirm all three GeckoLib assets are present at the paths listed in the README.
