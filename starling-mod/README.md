# Happy — Starling native mod

This directory is a separate native Rust mod for Starling/Sunrise Minecraft Java 26.3.
The existing Fabric/Java mod at the repository root is retained as the behavior reference
and is not modified by this port.

## Pinned toolchain

The project is pinned to Sunrise build `ada3964a12395b1e0c7072c469caabe96dab4e95` (Minecraft 26.3)
and the matching native mod API.

Install the matching mod tool:

```sh
cargo install --locked --git https://github.com/sunrise-org/sunrise --rev ada3964a12395b1e0c7072c469caabe96dab4e95 cargo-sunrise-mod
```

Then, from this directory:

```sh
cargo sunrise-mod check
cargo test
cargo clippy --all-targets -- -D warnings
cargo sunrise-mod build
cargo sunrise-mod check target/sunrise-mod/happy.smod
```

The tool fetches the exact SDK into `.sunrise/sdk/`; that directory is intentionally not committed.
The resulting native package is `target/sunrise-mod/happy.smod`.

## Port status

- [x] Native Rust project scaffold and exact 26.3 Sunrise SDK pin.
- [x] Original model and animation JSON retained under `reference/geckolib/`; runtime textures copied into `assets/`.
- [x] Declare the custom living entity and custom spawn egg.
- [x] Convert the GeckoLib geometry into Sunrise `ModelPart` polygons and register a native renderer.
- [x] Pack all 25 source clips into a compact runtime animation bank and add linear keyframe interpolation.
- [x] Drive Steve idle/start/walk/stop clips from Sunrise's living render state.
- [x] Add 160-block line-of-sight player detection and the transient watching state.
- [x] Restore crawler target retention and the zombie template's native melee pursuit.
- [x] Override the living entity's size to 1.0 × 2.25 blocks and set its eye height.
- [x] Connect crawler-mode bone visibility, crawler locomotion and both transformation variants to synchronized server state.
- [ ] Port stalking, flanking, ambush and retreat states (not present in the Java source branch; requires separate AI design).
- [ ] Verify runtime behavior in Starling 0.9.x; a successful CI package build does not replace in-game testing.

See [PORTING.md](PORTING.md) for the implementation constraints and source behavior map.
