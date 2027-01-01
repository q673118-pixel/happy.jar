#!/usr/bin/env python3
"""Validate Happy's single-rig GeckoLib assets and Blockbench source contract."""
import json
import math
import struct
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
ASSETS = ROOT / "src/main/resources/assets/stevecrawler"
SOURCE_MODEL = ROOT / "assets/source/stevecrawler.bbmodel"
DEATH_MODEL = ASSETS / "geckolib/models/entity/mystical_steve_death.geo.json"
OBSOLETE_NORMAL_MODEL = ASSETS / "geckolib/models/entity/mystical_steve.geo.json"
ANIMATION_FILE = ASSETS / "geckolib/animations/entity/mystical_steve.animation.json"
TEXTURE_FILE = ASSETS / "textures/entity/mystical_steve_death.png"

REQUIRED_CLIPS = {
    "pose_steve", "idle_steve", "walk_steve", "transform",
    "idle_crawler", "walk_crawler", "run_crawler",
    "death_crawler", "death_crawler_2",
}
DEATH_CLIP_TICKS = {"death_crawler": 172, "death_crawler_2": 156}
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
            f"Death geometry {label} mismatch for bone '{bone}': "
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
    if OBSOLETE_NORMAL_MODEL.exists():
        raise SystemExit(
            "Obsolete second geometry still exists; all states must use "
            "mystical_steve_death.geo.json"
        )

    death = geometry_bones(DEATH_MODEL)
    source = read_json(SOURCE_MODEL)
    source_groups = source.get("groups")
    if not isinstance(source_groups, list):
        raise SystemExit("Blockbench source has no groups array")
    source_by_name = {group.get("name"): group for group in source_groups}
    if source_by_name.keys() != death.keys():
        raise SystemExit(
            "Blockbench source groups do not match the single runtime model bone names"
        )

    for name, group in source_by_name.items():
        bone = death[name]
        vector_close(group.get("origin"), bone.get("pivot"), "pivot", name)
        vector_close(group.get("rotation"), bone.get("rotation"), "rotation", name)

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
        unknown = sorted(set(clip_bones) - death.keys())
        if unknown:
            raise SystemExit(
                f"Animation '{clip_name}' references missing bones: {', '.join(unknown)}"
            )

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
        if clip_bones != death.keys():
            raise SystemExit(
                f"{clip_name} must animate the full single rig; "
                f"missing={sorted(death.keys() - clip_bones)}, "
                f"extra={sorted(clip_bones - death.keys())}"
            )
        max_time = max(animation_keyframe_times(clip), default=0.0)
        if max_time > actual_seconds + 0.0001:
            raise SystemExit(
                f"{clip_name} has keyframes beyond animation_length: "
                f"{max_time}s > {actual_seconds}s"
            )
        root_rotation = clip.get("bones", {}).get("root", {}).get("rotation", [])
        if (
            not isinstance(root_rotation, list)
            or len(root_rotation) != 3
            or "query.anim_time" not in str(root_rotation[2])
            or "query.death_ticks" in str(root_rotation[2])
        ):
            raise SystemExit(
                f"{clip_name} root rotation must use query.anim_time, not death_ticks"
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
        f"Assets valid: {len(clips)} animation clips, {len(death)} bones; "
        f"single death rig matches Blockbench source; death root timers use query.anim_time; "
        f"shared texture {width}x{height}."
    )


if __name__ == "__main__":
    main()
