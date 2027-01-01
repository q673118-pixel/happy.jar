#!/usr/bin/env python3
"""Validate the GeckoLib assets that are packaged with Happy."""
import json
import struct
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
ASSETS = ROOT / "src/main/resources/assets/stevecrawler"
MODEL_FILES = (
    ASSETS / "geckolib/models/entity/mystical_steve.geo.json",
    ASSETS / "geckolib/models/entity/mystical_steve_death.geo.json",
)
ANIMATION_FILE = ASSETS / "geckolib/animations/entity/mystical_steve.animation.json"
TEXTURE_FILE = ASSETS / "textures/entity/mystical_steve_death.png"
REQUIRED_CLIPS = {
    "pose_steve", "idle_steve", "walk_steve", "transform",
    "idle_crawler", "walk_crawler", "run_crawler",
    "death_crawler", "death_crawler_2",
}

def read_json(path: Path) -> dict:
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        raise SystemExit(f"Invalid or unreadable JSON {path.relative_to(ROOT)}: {error}") from error

def main() -> None:
    bones = set()
    for path in MODEL_FILES:
        document = read_json(path)
        geometries = document.get("minecraft:geometry")
        if not isinstance(geometries, list) or not geometries:
            raise SystemExit(f"No minecraft:geometry entries in {path.relative_to(ROOT)}")
        for geometry in geometries:
            for bone in geometry.get("bones", []):
                name = bone.get("name")
                if isinstance(name, str):
                    bones.add(name)

    animation = read_json(ANIMATION_FILE)
    clips = animation.get("animations")
    if not isinstance(clips, dict) or not clips:
        raise SystemExit("Animation resource has no animations object")
    missing_clips = REQUIRED_CLIPS - clips.keys()
    if missing_clips:
        raise SystemExit("Required animation clips missing: " + ", ".join(sorted(missing_clips)))

    unknown = {
        (clip_name, bone_name)
        for clip_name, clip in clips.items()
        for bone_name in clip.get("bones", {})
        if bone_name not in bones
    }
    if unknown:
        sample = ", ".join(f"{clip}:{bone}" for clip, bone in sorted(unknown)[:12])
        raise SystemExit(f"Animations reference missing model bones: {sample}")

    try:
        texture = TEXTURE_FILE.read_bytes()
    except OSError as error:
        raise SystemExit(f"Cannot read shared texture: {error}") from error
    if len(texture) < 24 or texture[:8] != b"\\x89PNG\\r\\n\\x1a\\n":
        raise SystemExit("Shared entity texture is not a valid PNG")
    width, height = struct.unpack(">II", texture[16:24])
    if width <= 0 or height <= 0:
        raise SystemExit("Shared entity texture has invalid dimensions")

    print(f"Assets valid: {len(clips)} animation clips, {len(bones)} model bones, shared texture {width}x{height}.")

if __name__ == "__main__":
    main()
