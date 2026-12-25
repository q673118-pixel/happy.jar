# Happy — Starling port

This directory is a separate native Rust mod for Starling/Horizon Minecraft Java 26.3.
The existing Fabric/Java mod at the repository root is retained as the behavior reference
and is not modified by this port.

## Pinned toolchain

The project is pinned to Horizon build `0a875da91dbb0fdcb7ba8c42c11341aa229af51a`
(Minecraft 26.3) and the matching native mod API.

Install the matching mod tool:

```sh
cargo install --locked --git https://github.com/horizon-rust/horizon --rev 0a875da91dbb0fdcb7ba8c42c11341aa229af51a cargo-horizon-mod
```

Then, from this directory:

```sh
cargo horizon-mod check
cargo test
cargo clippy --all-targets -- -D warnings
cargo horizon-mod build
cargo horizon-mod check target/horizon-mod/happy.hmod
```

The tool fetches the exact SDK into `.horizon/sdk/`; that directory is intentionally not committed.

## Port status

- [x] Native Rust project scaffold and exact 26.3 SDK pin.
- [x] Original model and animation JSON retained under `reference/geckolib/`; runtime textures copied into `assets/`.
- [x] Declare the custom living entity and custom spawn egg.
- [x] Convert the GeckoLib geometry into Horizon `ModelPart` polygons and register a native renderer.
- [x] Pack all 25 source clips into a compact runtime animation bank and add linear keyframe interpolation.
- [x] Drive Steve idle/start/walk/stop clips from Horizon's living render state.
- [x] Add 160-block line-of-sight player detection and the transient watching state.
- [x] Restore crawler target retention and the zombie template's native melee pursuit.
- [x] Override the living entity's size to 1.0 × 2.25 blocks and set its eye height.
- [x] Connect crawler-mode bone visibility, crawler locomotion and both transformation variants to synchronized server state.
- [ ] Port stalking, flanking, ambush and retreat states (not present in the Java source branch; requires separate AI design).
- [ ] Verify runtime behavior in Starling 0.9.x; a successful CI package build does not replace in-game testing.

See [PORTING.md](PORTING.md) for the implementation constraints and source behavior map.
