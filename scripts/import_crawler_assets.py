#!/usr/bin/env python3
"""Import reviewed Crawler assets from the repository-root ZIP archive."""
import json
import struct
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
ARCHIVE = ROOT / "фикс2 клод (вроде финальный).zip"
TARGETS = {
    "stevecrawler.geo.json": ROOT / "src/main/resources/assets/stevecrawler/geckolib/models/entity/mystical_steve.geo.json",
    "stevecrawler.png": ROOT / "src/main/resources/assets/stevecrawler/textures/entity/mystical_steve.png",
    "stevecrawler_heavy_no_jerks.json": ROOT / "src/main/resources/assets/stevecrawler/geckolib/animations/entity/mystical_steve.animation.json",
}
OBSOLETE_ROOT_FILES = (
    "final_1_animations_crawler.json",
    "mystical_steve_animation_final.json",
    "mystical_steve_animation_new.json",
    "mystical_steve_transform_REAL_final.json",
    "smooth_animation_patch.gz.b64",
)

def main() -> None:
    # The first successful import removes the source ZIP. Later workflow runs
    # must validate the committed runtime assets instead of failing on its absence.
    if not ARCHIVE.is_file():
        missing = [str(path.relative_to(ROOT)) for path in TARGETS.values() if not path.is_file()]
        if missing:
            raise SystemExit("Source archive is absent and imported runtime assets are incomplete: " + ", ".join(missing))
        geometry = json.loads(TARGETS["stevecrawler.geo.json"].read_text(encoding="utf-8"))
        animation = json.loads(TARGETS["stevecrawler_heavy_no_jerks.json"].read_text(encoding="utf-8"))
        texture = TARGETS["stevecrawler.png"].read_bytes()
        geometries = geometry.get("minecraft:geometry")
        clips = animation.get("animations")
        if not isinstance(geometries, list) or not geometries or not isinstance(clips, dict) or not clips:
            raise SystemExit("Committed runtime geometry or animation JSON is invalid")
        if not texture.startswith(b"\\x89PNG\\r\\n\\x1a\\n"):
            raise SystemExit("Committed runtime texture is not a valid PNG")
        bones = {bone["name"] for model in geometries for bone in model.get("bones", []) if isinstance(bone.get("name"), str)}
        unknown = {(clip_name, bone_name) for clip_name, clip in clips.items()
                   for bone_name in clip.get("bones", {}) if bone_name not in bones}
        if unknown:
            sample = ", ".join(f"{clip}:{bone}" for clip, bone in sorted(unknown)[:12])
            raise SystemExit(f"Committed animations reference missing geometry bones: {sample}")
        print(f"Validated committed assets: {len(clips)} clips, {len(bones)} bones; source archive was already consumed.")
        return
    extracted: dict[str, bytes] = {}
    with zipfile.ZipFile(ARCHIVE) as archive:
        for required in TARGETS:
            matches = [name for name in archive.namelist() if name.replace("\\", "/").endswith("/" + required)]
            if len(matches) != 1:
                raise SystemExit(f"Expected exactly one {required}; found {len(matches)}")
            extracted[required] = archive.read(matches[0])

    geometry = json.loads(extracted["stevecrawler.geo.json"])
    animation = json.loads(extracted["stevecrawler_heavy_no_jerks.json"])
    geometries = geometry.get("minecraft:geometry")
    clips = animation.get("animations")
    if not isinstance(geometries, list) or not geometries:
        raise SystemExit("Geometry JSON has no minecraft:geometry entries")
    if not isinstance(clips, dict) or not clips:
        raise SystemExit("Animation JSON has no animations object")
    if not extracted["stevecrawler.png"].startswith(b"\x89PNG\r\n\x1a\n"):
        raise SystemExit("Texture is not a valid PNG")

    bones = set()
    for model in geometries:
        for bone in model.get("bones", []):
            if isinstance(bone.get("name"), str):
                bones.add(bone["name"])
    unknown = {(clip_name, bone_name) for clip_name, clip in clips.items()
               for bone_name in clip.get("bones", {}) if bone_name not in bones}
    if unknown:
        sample = ", ".join(f"{clip}:{bone}" for clip, bone in sorted(unknown)[:12])
        raise SystemExit(f"Animation references missing geometry bones: {sample}")

    for source_name, destination in TARGETS.items():
        destination.parent.mkdir(parents=True, exist_ok=True)
        destination.write_bytes(extracted[source_name])

    png_width, png_height = struct.unpack(">II", extracted["stevecrawler.png"][16:24])
    cube_count = sum(len(bone.get("cubes", [])) for model in geometries for bone in model.get("bones", []))
    rows = [f"| {name} | {clip.get('animation_length', 'n/a')} s | {clip.get('loop', False)} |"
            for name, clip in sorted(clips.items())]
    (ROOT / "docs/ANIMATION_CATALOG.md").write_text(
        "# Happy — GeckoLib animation catalog\n\n"
        "Runtime source: src/main/resources/assets/stevecrawler/geckolib/animations/entity/mystical_steve.animation.json.\n\n"
        f"Imported archive animation clips: **{len(clips)}**.\n\n"
        "| Clip | Declared length | Loop |\n|---|---:|---|\n" + "\n".join(rows) + "\n",
        encoding="utf-8")
    (ROOT / "docs/ASSET_AUDIT.md").write_text(
        "# Happy — Crawler asset audit\n\n"
        "Runtime model, texture and animation resources were replaced from the repository-root Crawler archive. "
        "The source archive and obsolete root-level animation drafts are removed after successful validation.\n\n"
        "## Imported asset validation\n\n"
        f"- Geometry entries: {len(geometries)}\n- Named geometry bones: {len(bones)}\n"
        f"- Geometry cubes: {cube_count}\n- Animation clips: {len(clips)}\n"
        f"- Texture dimensions: {png_width} × {png_height}\n"
        "- Every animation bone channel resolves to a bone in the imported geometry.\n"
        "- PNG signature and both JSON documents validated before replacement.\n\n"
        "## Runtime checks still required\n\n"
        "- Check UV mapping and texture alignment in-game.\n"
        "- Check model scale, render bounds and collision-box alignment.\n"
        "- Check Steve idle/walk, both transformations, crawler idle/walk/run and death clips in-game.\n",
        encoding="utf-8")
    for name in OBSOLETE_ROOT_FILES:
        path = ROOT / name
        if path.exists():
            path.unlink()
    ARCHIVE.unlink()
    print(f"Imported {len(clips)} clips, {len(bones)} bones, {png_width}x{png_height} texture; removed archive and obsolete drafts.")

if __name__ == "__main__":
    main()
