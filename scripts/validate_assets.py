#!/usr/bin/env python3
"""Validate Happy's single-rig GeckoLib assets and Blockbench source contract."""
import json
import math
import struct
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
ASSETS = ROOT / "src/main/resources/assets/stevecrawler"
SOURCE_MODEL = ROOT / "assets/source/stevecrawler.bbmodel"
MODEL = ASSETS / "geckolib/models/entity/mystical_steve.geo.json"
OBSOLETE_DEATH_MODEL = ASSETS / "geckolib/models/entity/mystical_steve_death.geo.json"
ANIMATION_FILE = ASSETS / "geckolib/animations/entity/mystical_steve.animation.json"
TEXTURE_FILE = ASSETS / "textures/entity/mystical_steve_death.png"

REQUIRED_CLIPS = {
    "steve_pose", "steve_idle", "steve_walk", "steve_walk_start",
    "steve_walk_stop", "steve_transform", "steve_transform_2",
    "crawler_idle", "crawler_idle_2", "crawler_walk", "crawler_walk_2",
    "crawler_walk_start", "crawler_walk_start_2",
    "crawler_walk_stop", "crawler_walk_stop_2",
    "crawler_run_start", "crawler_run_start_2",
    "crawler_run_stop", "crawler_run_stop_2",
    "crawler_walk_to_run", "crawler_walk_to_run_2",
    "crawler_run_to_walk", "crawler_run_to_walk_2",
    "crawler_run", "crawler_run_2",
    "crawler_death", "crawler_death_2",
    "crawler_corpse", "crawler_corpse_2",
}
LIVING_CLIPS = REQUIRED_CLIPS - {
    "crawler_death", "crawler_death_2", "crawler_corpse", "crawler_corpse_2",
}
DEATH_CLIP_TICKS = {"crawler_death": 172, "crawler_death_2": 156}
ENTITY_SOURCE = ROOT / "src/main/java/dev/q673118/stevecrawler/entity/MysticalSteveEntity.java"
VECTOR_DEFAULT = (0.0, 0.0, 0.0)


def read_json(path: Path) -> dict:
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        raise SystemExit(
            f"Invalid or unreadable JSON {path.relative_to(ROOT)}: {error}"
        ) from error


def geometry_bones(path: Path) -> dict:
    document = read_json(path)
    geometries = document.get("minecraft:geometry")
    if not isinstance(geometries, list) or len(geometries) != 1:
        raise SystemExit(
            f"Expected exactly one minecraft:geometry entry in {path.relative_to(ROOT)}"
        )
    bones = geometries[0].get("bones")
    if not isinstance(bones, list):
        raise SystemExit(f"No bones array in {path.relative_to(ROOT)}")
    result = {}
    for bone in bones:
        name = bone.get("name")
        if not isinstance(name, str) or name in result:
            raise SystemExit(f"Invalid or duplicate bone name in {path.relative_to(ROOT)}: {name}")
        result[name] = bone
    return result


def vector_close(left, right, label: str, bone: str) -> None:
    left = left if left is not None else VECTOR_DEFAULT
    right = right if right is not None else VECTOR_DEFAULT
    if len(left) != 3 or len(right) != 3 or not all(
        math.isclose(float(a), float(b), abs_tol=0.001)
        for a, b in zip(left, right)
    ):
        raise SystemExit(
            f"Model geometry {label} mismatch for bone '{bone}': "
            f"source={left}, runtime={right}"
        )


def animation_keyframe_times(value):
    """Yield numeric time keys from nested Bedrock/GeckoLib animation tracks."""
    if isinstance(value, dict):
        for key, child in value.items():
            try:
                yield float(key)
            except (TypeError, ValueError):
                pass
            yield from animation_keyframe_times(child)
    elif isinstance(value, list):
        for child in value:
            yield from animation_keyframe_times(child)


def main() -> None:
    if OBSOLETE_DEATH_MODEL.exists():
        raise SystemExit(
            "Obsolete death-only geometry still exists; remove "
            "mystical_steve_death.geo.json. All states use mystical_steve.geo.json."
        )

    model = geometry_bones(MODEL)
    animation = read_json(ANIMATION_FILE)
    clips = animation.get("animations")
    if not isinstance(clips, dict) or not clips:
        raise SystemExit("Animation resource has no animations object")
    missing_clips = REQUIRED_CLIPS - clips.keys()
    if missing_clips:
        raise SystemExit(
            "Required animation clips missing: " + ", ".join(sorted(missing_clips))
        )

    for clip_name, clip in clips.items():
        clip_bones = clip.get("bones", {})
        unknown = sorted(set(clip_bones) - model.keys())
        if unknown:
            raise SystemExit(
                f"Animation '{clip_name}' references missing bones: {', '.join(unknown)}"
            )

    for clip_name in LIVING_CLIPS:
        clip_bones = clips[clip_name].get("bones", {})
        for bone_name in ("blood_pool", "meat_splat"):
            scale = clip_bones.get(bone_name, {}).get("scale")
            if scale != [0, 0, 0]:
                raise SystemExit(
                    f"Living animation '{clip_name}' must hide '{bone_name}' "
                    f"with scale [0, 0, 0]; got {scale!r}"
                )

    try:
        entity_source = ENTITY_SOURCE.read_text(encoding="utf-8")
    except OSError as error:
        raise SystemExit(f"Cannot read entity animation controller source: {error}") from error
    if "blood_hide" in entity_source or 'new AnimationController<>("blood"' in entity_source:
        raise SystemExit("Obsolete blood_hide animation controller is still registered")
    if entity_source.count("new AnimationController") != 1:
        raise SystemExit("MysticalSteveEntity must register exactly one animation controller")

    for clip_name, expected_ticks in DEATH_CLIP_TICKS.items():
        clip = clips[clip_name]
        expected_seconds = expected_ticks / 20.0
        actual_seconds = float(clip.get("animation_length", -1))
        if not math.isclose(actual_seconds, expected_seconds, abs_tol=0.0001):
            raise SystemExit(
                f"{clip_name} length is {actual_seconds}s; Java timer expects "
                f"{expected_seconds}s ({expected_ticks} ticks)"
            )
        if clip.get("loop") != "hold_on_last_frame":
            raise SystemExit(f"{clip_name} must use loop='hold_on_last_frame'")
        clip_bones = set(clip.get("bones", {}))
        if clip_bones != model.keys():
            raise SystemExit(
                f"{clip_name} must animate the full single rig; "
                f"missing={sorted(model.keys() - clip_bones)}, "
                f"extra={sorted(clip_bones - model.keys())}"
            )
        max_time = max(animation_keyframe_times(clip), default=0.0)
        if max_time > actual_seconds + 0.0001:
            raise SystemExit(
                f"{clip_name} has keyframes beyond animation_length: "
                f"{max_time}s > {actual_seconds}s"
            )
    try:
        texture = TEXTURE_FILE.read_bytes()
    except OSError as error:
        raise SystemExit(f"Cannot read shared texture: {error}") from error
    if len(texture) < 24 or texture[:8] != b"\x89PNG\r\n\x1a\n":
        raise SystemExit("Shared entity texture is not a valid PNG")
    width, height = struct.unpack(">II", texture[16:24])
    if width <= 0 or height <= 0:
        raise SystemExit("Shared entity texture has invalid dimensions")

    print(
        f"Assets valid: {len(clips)} animation clips, {len(model)} bones; "
        f"all states use the shared runtime geometry; "
        f"shared texture {width}x{height}."
    )


if __name__ == "__main__":
    main()
