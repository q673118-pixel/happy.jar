#!/usr/bin/env python3
"""Validate Happy's single-rig GeckoLib assets and exact animation timing contract."""
import json
import math
import struct
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
ASSETS = ROOT / "src/main/resources/assets/stevecrawler"
MODEL = ASSETS / "geckolib/models/entity/mystical_steve.geo.json"
OBSOLETE_DEATH_MODEL = ASSETS / "geckolib/models/entity/mystical_steve_death.geo.json"
ANIMATION_FILE = ASSETS / "geckolib/animations/entity/mystical_steve.animation.json"
TEXTURE_FILE = ASSETS / "textures/entity/mystical_steve_death.png"
ENTITY_SOURCE = ROOT / "src/main/java/dev/q673118/stevecrawler/entity/MysticalSteveEntity.java"
ANIMATION_SOURCE = ROOT / "src/main/java/dev/q673118/stevecrawler/entity/SteveAnim.java"

EXPECTED_TICKS = {
    "steve_pose": 20, "steve_idle": 160, "steve_walk": 38,
    "steve_walk_start": 16, "steve_walk_stop": 20,
    "steve_transform": 148, "steve_transform_2": 216,
    "crawler_idle": 128, "crawler_idle_2": 128,
    "crawler_walk": 32, "crawler_walk_2": 32,
    "crawler_walk_start": 8, "crawler_walk_start_2": 8,
    "crawler_walk_stop": 12, "crawler_walk_stop_2": 12,
    "crawler_run_start": 8, "crawler_run_start_2": 8,
    "crawler_run_stop": 16, "crawler_run_stop_2": 16,
    "crawler_walk_to_run": 6, "crawler_walk_to_run_2": 6,
    "crawler_run_to_walk": 8, "crawler_run_to_walk_2": 8,
    "crawler_run": 5.2, "crawler_run_2": 5.2,
    "crawler_death": 172, "crawler_death_2": 156,
    "crawler_corpse": 1, "crawler_corpse_2": 1,
}
REQUIRED_CLIPS = set(EXPECTED_TICKS)
LIVING_CLIPS = REQUIRED_CLIPS - {
    "crawler_death", "crawler_death_2", "crawler_corpse", "crawler_corpse_2",
}


def read_json(path):
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        raise SystemExit(f"Invalid or unreadable JSON {path}: {error}") from error


def geometry_bones(path):
    geometries = read_json(path).get("minecraft:geometry")
    if not isinstance(geometries, list) or len(geometries) != 1:
        raise SystemExit(f"Expected exactly one geometry in {path}")
    bones = geometries[0].get("bones")
    if not isinstance(bones, list):
        raise SystemExit(f"No bones array in {path}")
    names = [bone.get("name") for bone in bones]
    if any(not isinstance(name, str) for name in names) or len(names) != len(set(names)):
        raise SystemExit(f"Invalid or duplicate bone names in {path}")
    return set(names)


def main():
    if OBSOLETE_DEATH_MODEL.exists():
        raise SystemExit("Obsolete death-only geometry still exists.")
    model_bones = geometry_bones(MODEL)
    clips = read_json(ANIMATION_FILE).get("animations")
    if not isinstance(clips, dict) or set(clips) != REQUIRED_CLIPS:
        actual = set(clips or {})
        raise SystemExit(f"Clip set mismatch: missing={sorted(REQUIRED_CLIPS-actual)}, extra={sorted(actual-REQUIRED_CLIPS)}")
    for name, clip in clips.items():
        unknown = set(clip.get("bones", {})) - model_bones
        if unknown:
            raise SystemExit(f"{name} references unknown bones: {sorted(unknown)}")
        ticks = float(clip.get("animation_length", -1)) * 20.0
        if not math.isclose(ticks, EXPECTED_TICKS[name], abs_tol=0.001):
            raise SystemExit(f"{name}: {ticks:g} ticks, expected {EXPECTED_TICKS[name]}")
    for name in LIVING_CLIPS:
        bones = clips[name].get("bones", {})
        for bone in ("blood_pool", "meat_splat"):
            if bones.get(bone, {}).get("scale") != [0, 0, 0]:
                raise SystemExit(f"Living clip {name} must hide {bone}")
    loops = {"steve_pose", "steve_idle", "steve_walk", "crawler_idle", "crawler_idle_2",
             "crawler_walk", "crawler_walk_2", "crawler_run", "crawler_run_2"}
    for name, clip in clips.items():
        expected = True if name in loops else "hold_on_last_frame"
        if clip.get("loop") != expected:
            raise SystemExit(f"{name}: loop mode {clip.get('loop')!r}, expected {expected!r}")
    entity = ENTITY_SOURCE.read_text(encoding="utf-8")
    anim_source = ANIMATION_SOURCE.read_text(encoding="utf-8")
    if "blood_hide" in entity or entity.count("new AnimationController") != 1:
        raise SystemExit("Obsolete blood controller or unexpected controller count.")
    for token in ("variant == 0 ? 148 : 216", "SteveAnim.State.CORPSE.ordinal()", "setNoGravity(true)"):
        if token not in entity:
            raise SystemExit(f"Entity invariant missing: {token}")
    for token in ('"steve_transform_2"', "CORPSE(", "WALK_TO_RUN(", "RUN_TO_WALK("):
        if token not in anim_source:
            raise SystemExit(f"State mapping missing: {token}")
    for name in ("crawler_death", "crawler_death_2"):
        if set(clips[name].get("bones", {})) != model_bones:
            raise SystemExit(f"{name} must animate the complete shared rig")
    data = TEXTURE_FILE.read_bytes()
    if len(data) < 24 or data[:8] != b"\x89PNG\r\n\x1a\n":
        raise SystemExit("Shared entity texture is not a valid PNG")
    width, height = struct.unpack(">II", data[16:24])
    if width <= 0 or height <= 0:
        raise SystemExit("Invalid texture dimensions")
    print(f"Assets valid: {len(clips)} clips, {len(model_bones)} bones; timings, variants, blood visibility and corpse checks pass; texture {width}x{height}.")


if __name__ == "__main__":
    main()
