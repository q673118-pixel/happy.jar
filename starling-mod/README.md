# Happy — Starling port

This directory is a separate native Rust mod for Starling/Horizon Minecraft Java 26.3.
The existing Fabric/Java mod at the repository root is retained as the behavior reference
and is not modified by this port.

## Pinned toolchain

The project is pinned to Horizon build `c666da0ce8ba97d5542e9d321d40f9df10455e29`
(Minecraft 26.3) and the matching native mod API.

Install the matching mod tool:

```sh
cargo install --locked --git https://github.com/horizon-rust/horizon --rev c666da0ce8ba97d5542e9d321d40f9df10455e29 cargo-horizon-mod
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
- [x] Original model, animation JSON and textures copied as source references/assets.
- [x] Declare the custom living entity and custom spawn egg.
- [x] Convert the GeckoLib geometry into Horizon `ModelPart` polygons and register a native renderer.
- [x] Port a first Steve walk-cycle pose using Horizon's living render state.
- [x] Add a 150-block player acquisition goal and target-locked pursuit goal.
- [ ] Port crawler-mode bone visibility, crawler locomotion and both transformation variants.
- [ ] Port stalking, flanking, ambush and retreat states.
- [ ] Verify runtime behavior in Starling 0.9.x.

See [PORTING.md](PORTING.md) for the implementation constraints and source behavior map.
