# Happy project structure

The repository separates Java behavior, packaged Minecraft resources, editable source assets, archived drafts and development documentation.

The public mod name is **Happy**. The Java package and Fabric resource namespace remain `stevecrawler` as internal compatibility identifiers.

```text
happy.jar/
├── .github/
│   └── workflows/
│       └── build.yml
├── assets/
│   ├── archive/
│   │   └── stevecrawler_death_fix2.json
│   └── source/
│       └── stevecrawler.bbmodel
├── docs/
│   ├── ANIMATION_CATALOG.md
│   ├── ASSET_AUDIT.md
│   └── PROJECT_STRUCTURE.md
├── scripts/
│   └── validate_assets.py
├── src/main/
│   ├── java/dev/q673118/stevecrawler/
│   │   ├── SteveCrawlerMod.java
│   │   ├── client/
│   │   │   ├── SteveCrawlerClient.java
│   │   │   └── MysticalSteveModel.java
│   │   ├── entity/
│   │   │   ├── ModEntities.java
│   │   │   ├── MysticalSteveEntity.java
│   │   │   └── SteveAnim.java
│   │   └── item/
│   │       └── ModItems.java
│   └── resources/
│       ├── fabric.mod.json
│       └── assets/stevecrawler/
│           ├── geckolib/
│           │   ├── animations/entity/
│           │   └── models/entity/
│           ├── items/
│           ├── lang/
│           ├── models/item/
│           └── textures/
├── build.gradle
├── gradle.properties
├── settings.gradle
├── LICENSE
└── README.md
```

## Where to make changes

| Task | File |
|---|---|
| Detection, pursuit, targeting, health and combat | `entity/MysticalSteveEntity.java` |
| Animation states, transitions and clip names | `entity/SteveAnim.java` |
| Model, texture and animation resource mapping | `client/MysticalSteveModel.java` |
| Entity registration and dimensions | `entity/ModEntities.java` |
| Spawn egg registration | `item/ModItems.java` |
| Translated names | `assets/stevecrawler/lang/` |
| Runtime models and animations | `assets/stevecrawler/geckolib/` |
| Runtime textures | `assets/stevecrawler/textures/` |
| Build configuration | `build.gradle`, `gradle.properties` |
| CI validation and build | `.github/workflows/build.yml` |

## Resource rules

- Only files under `src/main/resources` are packaged as Minecraft runtime resources.
- Keep editable Blockbench sources and historical drafts outside `src/main/resources`.
- All animation clips are loaded from `mystical_steve.animation.json`.
- The renderer uses `mystical_steve_death.png` for every animation state.
- Geometry selection remains state-dependent: normal geometry outside the death sequence, death geometry during it.
- Keep clip names in `SteveAnim.java` synchronized with the animation JSON.
- Run `python scripts/validate_assets.py` after changing model, animation or texture files.
