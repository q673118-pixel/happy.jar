# Damage visual effects — plan and design

## Goals
- Red abstract particles on damage, a death burst synced to the body fall, temporary red marks on surfaces.
- Intensity scales with entity size and damage share. Works for vanilla and third-party living entities.
- Server authoritative: the server only sends small events; all particles are client-side.
- Bounded cost: per-tick particle budget, cap on active effects and marks, automatic cleanup.

## Stages
1. Shared core: `DamageVfxHandler` (extension point), `DamageVfxRegistry`, `DamageVfxPayload` (8 fields, S2C).
2. Server: `DamageVfx` hooks Fabric `ServerLivingEntityEvents.AFTER_DAMAGE` / `AFTER_DEATH`, sends events to players in range, with a per-tick event cap.
3. Happy adapter: `HappyDamageVfxHandler` (fall time from the real death clip, scale 1.3) and one call in `MysticalSteveEntity.beginDeathSequence()`, because Happy fakes its death.
4. Client: `DamageVfxClient` (receiver, tick scheduler, budget, cleanup on disconnect), `DamageEffect` (hit burst, death fall drips + splat), `DamageVfxSettings` (`config/happy-damage-vfx.properties`).

## Design decisions
- Particles are vanilla `DUST` particles. Custom particle types and custom render pipelines would add version-specific rendering code that could not be verified here.
- "Marks" are short-lived surface points from client raycasts. They re-emit a dust particle every 6 ticks for the configured duration, so the lifetime setting works without custom rendering.
- Settings (client): `enabled`, `density` (0.1–1.0), `range` (8–128 blocks), `markSeconds` (0–60).
- Limits: 160 particles per tick at density 1.0, 24 active effects, 48 marks, 8 server events per tick, 64-block send range.
- Animations and models are not changed.

## Not verified
- Gradle build (no access to maven.fabricmc.net / services.gradle.org from this session).
- In-game look, FPS impact, and Happy's death timing with marks.
