# Happy — runtime asset audit

## Canonical runtime files

| Purpose | Path |
|---|---|
| Normal geometry | `src/main/resources/assets/stevecrawler/geckolib/models/entity/mystical_steve.geo.json` |
| Death geometry | `src/main/resources/assets/stevecrawler/geckolib/models/entity/mystical_steve_death.geo.json` |
| All animation clips | `src/main/resources/assets/stevecrawler/geckolib/animations/entity/mystical_steve.animation.json` |
| Shared texture for all states | `src/main/resources/assets/stevecrawler/textures/entity/mystical_steve_death.png` |

The renderer always selects the shared texture and the canonical animation resource. Geometry remains conditional on the death sequence.

## Repository organization

- Editable Blockbench source is kept in `assets/source/`.
- The previous animation draft is preserved in `assets/archive/`.
- Duplicate root-level copies and unused runtime resources are removed.
- CI validates packaged resources and builds the mod. It no longer imports assets or commits changes back into the repository.

## Validation

Run:

```bash
python scripts/validate_assets.py
```

The validator checks both geometry JSON files, required animation clips, animation-to-bone references, and the shared PNG texture.

In-game checks are still required for UV alignment, render bounds, transformation transitions and death presentation.
