# Happy project structure

This repository keeps runtime code grouped by responsibility. Keep game logic out of render classes and keep asset files under the standard Minecraft resource tree.

The public mod name is **Happy**. The Java package and Fabric resource namespace remain `stevecrawler` as internal compatibility identifiers.

```text
happy.jar/
├── .github/
│   └── workflows/
│       └── build.yml
├── docs/
│   ├── ANIMATION_CATALOG.md
│   ├── ASSET_AUDIT.md
│   └── PROJECT_STRUCTURE.md
├── src/
│   └── main/
│       ├── java/dev/q673118/stevecrawler/
│       │   ├── SteveCrawlerMod.java
│       │   ├── client/
│       │   │   ├── SteveCrawlerClient.java
│       │   │   └── MysticalSteveModel.java
│       │   ├── entity/
│       │   │   ├── ModEntities.java
│       │   │   ├── MysticalSteveEntity.java
│       │   │   └── SteveAnim.java
│       │   └── item/
│       │       └── ModItems.java
│       └── resources/
│           ├── fabric.mod.json
│           └── assets/stevecrawler/
│               ├── geckolib/
│               ├── textures/
│               ├── models/item/
│               └── lang/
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
