//! Generated from the preserved GeckoLib geometry. Coordinates and pivots are
//! converted from Bedrock +Y-up into Horizon ModelPart +Y-down texels.
//! Face UVs are retained individually; this is not a vanilla box-UV approximation.

use mod_api::{ModelPart, ModelPolygon, ModelVertex, PartPose};

pub fn create_model() -> ModelPart {
    let mut root = bone_root();
    if let Some(head) = find_part_mut(&mut root, "head") {
        let _ = head;
    }
    if let Some(part) = find_part_mut(&mut root, "eyes_rolled") { part.visible = false; }
    if let Some(part) = find_part_mut(&mut root, "eyes_dead") { part.visible = false; }
    root
}

pub fn find_part_mut<'a>(part: &'a mut ModelPart, name: &str) -> Option<&'a mut ModelPart> {
    if part.get_child_mut(name).is_some() {
        return part.get_child_mut(name);
    }
    for (_, child) in part.children_mut() {
        if let Some(found) = find_part_mut(child, name) {
            return Some(found);
        }
    }
    None
}

fn bone_root() -> ModelPart {
    ModelPart::new(
        vec![],
        vec![("crawler_anchor".to_owned(), bone_crawler_anchor())],
        PartPose::offset_and_rotation(0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32)
    )
}

fn bone_crawler_anchor() -> ModelPart {
    ModelPart::new(
        vec![],
        vec![("head".to_owned(), bone_head()),
        ("neck_core".to_owned(), bone_neck_core()),
        ("body".to_owned(), bone_body())],
        PartPose::offset_and_rotation(0.0f32, -38.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32)
    )
}

fn bone_head() -> ModelPart {
    ModelPart::new(
        vec![ModelPolygon::new([ModelVertex::new([-4.0f32, -4.0f32, -4.0f32], 0.0625f32, 0.0625f32), ModelVertex::new([-4.0f32, 4.0f32, -4.0f32], 0.0625f32, 0.125f32), ModelVertex::new([4.0f32, 4.0f32, -4.0f32], 0.125f32, 0.125f32), ModelVertex::new([4.0f32, -4.0f32, -4.0f32], 0.125f32, 0.0625f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-4.0f32, -4.0f32, 4.0f32], 0.1875f32, 0.0625f32), ModelVertex::new([4.0f32, -4.0f32, 4.0f32], 0.25f32, 0.0625f32), ModelVertex::new([4.0f32, 4.0f32, 4.0f32], 0.25f32, 0.125f32), ModelVertex::new([-4.0f32, 4.0f32, 4.0f32], 0.1875f32, 0.125f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([4.0f32, -4.0f32, -4.0f32], 0.0f32, 0.0625f32), ModelVertex::new([4.0f32, 4.0f32, -4.0f32], 0.0f32, 0.125f32), ModelVertex::new([4.0f32, 4.0f32, 4.0f32], 0.0625f32, 0.125f32), ModelVertex::new([4.0f32, -4.0f32, 4.0f32], 0.0625f32, 0.0625f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-4.0f32, -4.0f32, -4.0f32], 0.125f32, 0.0625f32), ModelVertex::new([-4.0f32, -4.0f32, 4.0f32], 0.1875f32, 0.0625f32), ModelVertex::new([-4.0f32, 4.0f32, 4.0f32], 0.1875f32, 0.125f32), ModelVertex::new([-4.0f32, 4.0f32, -4.0f32], 0.125f32, 0.125f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-4.0f32, -4.0f32, -4.0f32], 0.0625f32, 0.0f32), ModelVertex::new([4.0f32, -4.0f32, -4.0f32], 0.125f32, 0.0f32), ModelVertex::new([4.0f32, -4.0f32, 4.0f32], 0.125f32, 0.0625f32), ModelVertex::new([-4.0f32, -4.0f32, 4.0f32], 0.0625f32, 0.0625f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-4.0f32, 4.0f32, -4.0f32], 0.125f32, 0.0625f32), ModelVertex::new([-4.0f32, 4.0f32, 4.0f32], 0.125f32, 0.0f32), ModelVertex::new([4.0f32, 4.0f32, 4.0f32], 0.1875f32, 0.0f32), ModelVertex::new([4.0f32, 4.0f32, -4.0f32], 0.1875f32, 0.0625f32)], [0.0f32, 1.0f32, 0.0f32])],
        vec![("head_wounds".to_owned(), bone_head_wounds()),
        ("spine_1".to_owned(), bone_spine_1()),
        ("eyes_up".to_owned(), bone_eyes_up()),
        ("eyes_rolled".to_owned(), bone_eyes_rolled()),
        ("eyes_dead".to_owned(), bone_eyes_dead())],
        PartPose::offset_and_rotation(0.0f32, 0.0f32, 0.0f32, -0.34907f32, 0.0f32, -0.17453f32)
    )
}

fn bone_head_wounds() -> ModelPart {
    ModelPart::new(
        vec![ModelPolygon::new([ModelVertex::new([-4.04f32, -4.04f32, -4.04f32], 0.5f32, 0.5f32), ModelVertex::new([-4.04f32, 4.04f32, -4.04f32], 0.5f32, 0.5625f32), ModelVertex::new([4.04f32, 4.04f32, -4.04f32], 0.5625f32, 0.5625f32), ModelVertex::new([4.04f32, -4.04f32, -4.04f32], 0.5625f32, 0.5f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-4.04f32, -4.04f32, 4.04f32], 0.5625f32, 0.5f32), ModelVertex::new([4.04f32, -4.04f32, 4.04f32], 0.625f32, 0.5f32), ModelVertex::new([4.04f32, 4.04f32, 4.04f32], 0.625f32, 0.5625f32), ModelVertex::new([-4.04f32, 4.04f32, 4.04f32], 0.5625f32, 0.5625f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([4.04f32, -4.04f32, -4.04f32], 0.625f32, 0.5f32), ModelVertex::new([4.04f32, 4.04f32, -4.04f32], 0.625f32, 0.5625f32), ModelVertex::new([4.04f32, 4.04f32, 4.04f32], 0.6875f32, 0.5625f32), ModelVertex::new([4.04f32, -4.04f32, 4.04f32], 0.6875f32, 0.5f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-4.04f32, -4.04f32, -4.04f32], 0.6875f32, 0.5f32), ModelVertex::new([-4.04f32, -4.04f32, 4.04f32], 0.75f32, 0.5f32), ModelVertex::new([-4.04f32, 4.04f32, 4.04f32], 0.75f32, 0.5625f32), ModelVertex::new([-4.04f32, 4.04f32, -4.04f32], 0.6875f32, 0.5625f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-4.04f32, -4.04f32, -4.04f32], 0.8125f32, 0.5625f32), ModelVertex::new([4.04f32, -4.04f32, -4.04f32], 0.75f32, 0.5625f32), ModelVertex::new([4.04f32, -4.04f32, 4.04f32], 0.75f32, 0.5f32), ModelVertex::new([-4.04f32, -4.04f32, 4.04f32], 0.8125f32, 0.5f32)], [0.0f32, -1.0f32, 0.0f32])],
        vec![("head_wounds_cube_1".to_owned(), bone_head_wounds_cube_1()),
        ("head_wounds_cube_2".to_owned(), bone_head_wounds_cube_2()),
        ("head_wounds_cube_3".to_owned(), bone_head_wounds_cube_3()),
        ("head_wounds_cube_4".to_owned(), bone_head_wounds_cube_4()),
        ("head_wounds_cube_5".to_owned(), bone_head_wounds_cube_5()),
        ("head_wounds_cube_6".to_owned(), bone_head_wounds_cube_6()),
        ("head_wounds_cube_7".to_owned(), bone_head_wounds_cube_7()),
        ("head_wounds_cube_8".to_owned(), bone_head_wounds_cube_8()),
        ("head_wounds_cube_9".to_owned(), bone_head_wounds_cube_9()),
        ("head_wounds_cube_10".to_owned(), bone_head_wounds_cube_10()),
        ("head_wounds_cube_11".to_owned(), bone_head_wounds_cube_11()),
        ("head_wounds_cube_12".to_owned(), bone_head_wounds_cube_12()),
        ("head_wounds_cube_13".to_owned(), bone_head_wounds_cube_13())],
        PartPose::offset_and_rotation(0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32)
    )
}

fn bone_head_wounds_cube_1() -> ModelPart {
    ModelPart::new(
        vec![ModelPolygon::new([ModelVertex::new([-1.259f32, -0.15f32, -1.299f32], 0.25f32, 0.0f32), ModelVertex::new([-1.259f32, 0.15f32, -1.299f32], 0.25f32, 0.0625f32), ModelVertex::new([0.775f32, 0.15f32, -1.299f32], 0.3125f32, 0.0625f32), ModelVertex::new([0.775f32, -0.15f32, -1.299f32], 0.3125f32, 0.0f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.259f32, -0.15f32, 0.201f32], 0.25f32, 0.0f32), ModelVertex::new([0.775f32, -0.15f32, 0.201f32], 0.3125f32, 0.0f32), ModelVertex::new([0.775f32, 0.15f32, 0.201f32], 0.3125f32, 0.0625f32), ModelVertex::new([-1.259f32, 0.15f32, 0.201f32], 0.25f32, 0.0625f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([0.775f32, -0.15f32, -1.299f32], 0.25f32, 0.0f32), ModelVertex::new([0.775f32, 0.15f32, -1.299f32], 0.25f32, 0.0625f32), ModelVertex::new([0.775f32, 0.15f32, 0.201f32], 0.3125f32, 0.0625f32), ModelVertex::new([0.775f32, -0.15f32, 0.201f32], 0.3125f32, 0.0f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.259f32, -0.15f32, -1.299f32], 0.25f32, 0.0f32), ModelVertex::new([-1.259f32, -0.15f32, 0.201f32], 0.3125f32, 0.0f32), ModelVertex::new([-1.259f32, 0.15f32, 0.201f32], 0.3125f32, 0.0625f32), ModelVertex::new([-1.259f32, 0.15f32, -1.299f32], 0.25f32, 0.0625f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.259f32, -0.15f32, -1.299f32], 0.25f32, 0.0f32), ModelVertex::new([0.775f32, -0.15f32, -1.299f32], 0.3125f32, 0.0f32), ModelVertex::new([0.775f32, -0.15f32, 0.201f32], 0.3125f32, 0.0625f32), ModelVertex::new([-1.259f32, -0.15f32, 0.201f32], 0.25f32, 0.0625f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.259f32, 0.15f32, -1.299f32], 0.25f32, 0.0f32), ModelVertex::new([-1.259f32, 0.15f32, 0.201f32], 0.25f32, 0.0625f32), ModelVertex::new([0.775f32, 0.15f32, 0.201f32], 0.3125f32, 0.0625f32), ModelVertex::new([0.775f32, 0.15f32, -1.299f32], 0.3125f32, 0.0f32)], [0.0f32, 1.0f32, 0.0f32])],
        vec![],
        PartPose::offset_and_rotation(1.636f32, -4.15f32, -2.881f32, -0.61785f32, 0.0f32, 0.0f32)
    )
}

fn bone_head_wounds_cube_2() -> ModelPart {
    ModelPart::new(
        vec![ModelPolygon::new([ModelVertex::new([-1.24f32, -0.15f32, -0.661f32], 0.25f32, 0.0f32), ModelVertex::new([-1.24f32, 0.15f32, -0.661f32], 0.25f32, 0.0625f32), ModelVertex::new([0.26f32, 0.15f32, -0.661f32], 0.3125f32, 0.0625f32), ModelVertex::new([0.26f32, -0.15f32, -0.661f32], 0.3125f32, 0.0f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.24f32, -0.15f32, 1.353f32], 0.25f32, 0.0f32), ModelVertex::new([0.26f32, -0.15f32, 1.353f32], 0.3125f32, 0.0f32), ModelVertex::new([0.26f32, 0.15f32, 1.353f32], 0.3125f32, 0.0625f32), ModelVertex::new([-1.24f32, 0.15f32, 1.353f32], 0.25f32, 0.0625f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([0.26f32, -0.15f32, -0.661f32], 0.25f32, 0.0f32), ModelVertex::new([0.26f32, 0.15f32, -0.661f32], 0.25f32, 0.0625f32), ModelVertex::new([0.26f32, 0.15f32, 1.353f32], 0.3125f32, 0.0625f32), ModelVertex::new([0.26f32, -0.15f32, 1.353f32], 0.3125f32, 0.0f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.24f32, -0.15f32, -0.661f32], 0.25f32, 0.0f32), ModelVertex::new([-1.24f32, -0.15f32, 1.353f32], 0.3125f32, 0.0f32), ModelVertex::new([-1.24f32, 0.15f32, 1.353f32], 0.3125f32, 0.0625f32), ModelVertex::new([-1.24f32, 0.15f32, -0.661f32], 0.25f32, 0.0625f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.24f32, -0.15f32, -0.661f32], 0.25f32, 0.0f32), ModelVertex::new([0.26f32, -0.15f32, -0.661f32], 0.3125f32, 0.0f32), ModelVertex::new([0.26f32, -0.15f32, 1.353f32], 0.3125f32, 0.0625f32), ModelVertex::new([-1.24f32, -0.15f32, 1.353f32], 0.25f32, 0.0625f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.24f32, 0.15f32, -0.661f32], 0.25f32, 0.0f32), ModelVertex::new([-1.24f32, 0.15f32, 1.353f32], 0.25f32, 0.0625f32), ModelVertex::new([0.26f32, 0.15f32, 1.353f32], 0.3125f32, 0.0625f32), ModelVertex::new([0.26f32, 0.15f32, -0.661f32], 0.3125f32, 0.0f32)], [0.0f32, 1.0f32, 0.0f32])],
        vec![],
        PartPose::offset_and_rotation(-3.11f32, -4.15f32, -0.793f32, 0.0f32, 0.0f32, -0.64752f32)
    )
}

fn bone_head_wounds_cube_3() -> ModelPart {
    ModelPart::new(
        vec![ModelPolygon::new([ModelVertex::new([-0.706f32, -0.15f32, -0.201f32], 0.25f32, 0.0f32), ModelVertex::new([-0.706f32, 0.15f32, -0.201f32], 0.25f32, 0.0625f32), ModelVertex::new([1.19f32, 0.15f32, -0.201f32], 0.3125f32, 0.0625f32), ModelVertex::new([1.19f32, -0.15f32, -0.201f32], 0.3125f32, 0.0f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.706f32, -0.15f32, 1.299f32], 0.25f32, 0.0f32), ModelVertex::new([1.19f32, -0.15f32, 1.299f32], 0.3125f32, 0.0f32), ModelVertex::new([1.19f32, 0.15f32, 1.299f32], 0.3125f32, 0.0625f32), ModelVertex::new([-0.706f32, 0.15f32, 1.299f32], 0.25f32, 0.0625f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([1.19f32, -0.15f32, -0.201f32], 0.25f32, 0.0f32), ModelVertex::new([1.19f32, 0.15f32, -0.201f32], 0.25f32, 0.0625f32), ModelVertex::new([1.19f32, 0.15f32, 1.299f32], 0.3125f32, 0.0625f32), ModelVertex::new([1.19f32, -0.15f32, 1.299f32], 0.3125f32, 0.0f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.706f32, -0.15f32, -0.201f32], 0.25f32, 0.0f32), ModelVertex::new([-0.706f32, -0.15f32, 1.299f32], 0.3125f32, 0.0f32), ModelVertex::new([-0.706f32, 0.15f32, 1.299f32], 0.3125f32, 0.0625f32), ModelVertex::new([-0.706f32, 0.15f32, -0.201f32], 0.25f32, 0.0625f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.706f32, -0.15f32, -0.201f32], 0.25f32, 0.0f32), ModelVertex::new([1.19f32, -0.15f32, -0.201f32], 0.3125f32, 0.0f32), ModelVertex::new([1.19f32, -0.15f32, 1.299f32], 0.3125f32, 0.0625f32), ModelVertex::new([-0.706f32, -0.15f32, 1.299f32], 0.25f32, 0.0625f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.706f32, 0.15f32, -0.201f32], 0.25f32, 0.0f32), ModelVertex::new([-0.706f32, 0.15f32, 1.299f32], 0.25f32, 0.0625f32), ModelVertex::new([1.19f32, 0.15f32, 1.299f32], 0.3125f32, 0.0625f32), ModelVertex::new([1.19f32, 0.15f32, -0.201f32], 0.3125f32, 0.0f32)], [0.0f32, 1.0f32, 0.0f32])],
        vec![],
        PartPose::offset_and_rotation(-1.636f32, -4.15f32, 3.051f32, 0.64926f32, 0.0f32, 0.0f32)
    )
}

fn bone_head_wounds_cube_4() -> ModelPart {
    ModelPart::new(
        vec![ModelPolygon::new([ModelVertex::new([-0.26f32, -0.15f32, -1.172f32], 0.25f32, 0.0f32), ModelVertex::new([-0.26f32, 0.15f32, -1.172f32], 0.25f32, 0.0625f32), ModelVertex::new([1.24f32, 0.15f32, -1.172f32], 0.3125f32, 0.0625f32), ModelVertex::new([1.24f32, -0.15f32, -1.172f32], 0.3125f32, 0.0f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.26f32, -0.15f32, 0.48f32], 0.25f32, 0.0f32), ModelVertex::new([1.24f32, -0.15f32, 0.48f32], 0.3125f32, 0.0f32), ModelVertex::new([1.24f32, 0.15f32, 0.48f32], 0.3125f32, 0.0625f32), ModelVertex::new([-0.26f32, 0.15f32, 0.48f32], 0.25f32, 0.0625f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([1.24f32, -0.15f32, -1.172f32], 0.25f32, 0.0f32), ModelVertex::new([1.24f32, 0.15f32, -1.172f32], 0.25f32, 0.0625f32), ModelVertex::new([1.24f32, 0.15f32, 0.48f32], 0.3125f32, 0.0625f32), ModelVertex::new([1.24f32, -0.15f32, 0.48f32], 0.3125f32, 0.0f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.26f32, -0.15f32, -1.172f32], 0.25f32, 0.0f32), ModelVertex::new([-0.26f32, -0.15f32, 0.48f32], 0.3125f32, 0.0f32), ModelVertex::new([-0.26f32, 0.15f32, 0.48f32], 0.3125f32, 0.0625f32), ModelVertex::new([-0.26f32, 0.15f32, -1.172f32], 0.25f32, 0.0625f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.26f32, -0.15f32, -1.172f32], 0.25f32, 0.0f32), ModelVertex::new([1.24f32, -0.15f32, -1.172f32], 0.3125f32, 0.0f32), ModelVertex::new([1.24f32, -0.15f32, 0.48f32], 0.3125f32, 0.0625f32), ModelVertex::new([-0.26f32, -0.15f32, 0.48f32], 0.25f32, 0.0625f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.26f32, 0.15f32, -1.172f32], 0.25f32, 0.0f32), ModelVertex::new([-0.26f32, 0.15f32, 0.48f32], 0.25f32, 0.0625f32), ModelVertex::new([1.24f32, 0.15f32, 0.48f32], 0.3125f32, 0.0625f32), ModelVertex::new([1.24f32, 0.15f32, -1.172f32], 0.3125f32, 0.0f32)], [0.0f32, 1.0f32, 0.0f32])],
        vec![],
        PartPose::offset_and_rotation(3.11f32, -4.15f32, 1.193f32, 0.0f32, 0.0f32, 0.44506f32)
    )
}

fn bone_head_wounds_cube_5() -> ModelPart {
    ModelPart::new(
        vec![ModelPolygon::new([ModelVertex::new([-0.486f32, -0.225f32, -0.654f32], 0.3125f32, 0.0f32), ModelVertex::new([-0.486f32, 0.225f32, -0.654f32], 0.3125f32, 0.0625f32), ModelVertex::new([1.414f32, 0.225f32, -0.654f32], 0.375f32, 0.0625f32), ModelVertex::new([1.414f32, -0.225f32, -0.654f32], 0.375f32, 0.0f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.486f32, -0.225f32, -0.104f32], 0.3125f32, 0.0f32), ModelVertex::new([1.414f32, -0.225f32, -0.104f32], 0.375f32, 0.0f32), ModelVertex::new([1.414f32, 0.225f32, -0.104f32], 0.375f32, 0.0625f32), ModelVertex::new([-0.486f32, 0.225f32, -0.104f32], 0.3125f32, 0.0625f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([1.414f32, -0.225f32, -0.654f32], 0.3125f32, 0.0f32), ModelVertex::new([1.414f32, 0.225f32, -0.654f32], 0.3125f32, 0.0625f32), ModelVertex::new([1.414f32, 0.225f32, -0.104f32], 0.375f32, 0.0625f32), ModelVertex::new([1.414f32, -0.225f32, -0.104f32], 0.375f32, 0.0f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.486f32, -0.225f32, -0.654f32], 0.3125f32, 0.0f32), ModelVertex::new([-0.486f32, -0.225f32, -0.104f32], 0.375f32, 0.0f32), ModelVertex::new([-0.486f32, 0.225f32, -0.104f32], 0.375f32, 0.0625f32), ModelVertex::new([-0.486f32, 0.225f32, -0.654f32], 0.3125f32, 0.0625f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.486f32, -0.225f32, -0.654f32], 0.3125f32, 0.0f32), ModelVertex::new([1.414f32, -0.225f32, -0.654f32], 0.375f32, 0.0f32), ModelVertex::new([1.414f32, -0.225f32, -0.104f32], 0.375f32, 0.0625f32), ModelVertex::new([-0.486f32, -0.225f32, -0.104f32], 0.3125f32, 0.0625f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.486f32, 0.225f32, -0.654f32], 0.3125f32, 0.0f32), ModelVertex::new([-0.486f32, 0.225f32, -0.104f32], 0.3125f32, 0.0625f32), ModelVertex::new([1.414f32, 0.225f32, -0.104f32], 0.375f32, 0.0625f32), ModelVertex::new([1.414f32, 0.225f32, -0.654f32], 0.375f32, 0.0f32)], [0.0f32, 1.0f32, 0.0f32])],
        vec![],
        PartPose::offset_and_rotation(3.136f32, -4.15f32, -2.487f32, 0.0f32, 0.0f32, 1.02102f32)
    )
}

fn bone_head_wounds_cube_6() -> ModelPart {
    ModelPart::new(
        vec![ModelPolygon::new([ModelVertex::new([-1.414f32, -0.225f32, -0.654f32], 0.3125f32, 0.0f32), ModelVertex::new([-1.414f32, 0.225f32, -0.654f32], 0.3125f32, 0.0625f32), ModelVertex::new([0.486f32, 0.225f32, -0.654f32], 0.375f32, 0.0625f32), ModelVertex::new([0.486f32, -0.225f32, -0.654f32], 0.375f32, 0.0f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.414f32, -0.225f32, -0.104f32], 0.3125f32, 0.0f32), ModelVertex::new([0.486f32, -0.225f32, -0.104f32], 0.375f32, 0.0f32), ModelVertex::new([0.486f32, 0.225f32, -0.104f32], 0.375f32, 0.0625f32), ModelVertex::new([-1.414f32, 0.225f32, -0.104f32], 0.3125f32, 0.0625f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([0.486f32, -0.225f32, -0.654f32], 0.3125f32, 0.0f32), ModelVertex::new([0.486f32, 0.225f32, -0.654f32], 0.3125f32, 0.0625f32), ModelVertex::new([0.486f32, 0.225f32, -0.104f32], 0.375f32, 0.0625f32), ModelVertex::new([0.486f32, -0.225f32, -0.104f32], 0.375f32, 0.0f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.414f32, -0.225f32, -0.654f32], 0.3125f32, 0.0f32), ModelVertex::new([-1.414f32, -0.225f32, -0.104f32], 0.375f32, 0.0f32), ModelVertex::new([-1.414f32, 0.225f32, -0.104f32], 0.375f32, 0.0625f32), ModelVertex::new([-1.414f32, 0.225f32, -0.654f32], 0.3125f32, 0.0625f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.414f32, -0.225f32, -0.654f32], 0.3125f32, 0.0f32), ModelVertex::new([0.486f32, -0.225f32, -0.654f32], 0.375f32, 0.0f32), ModelVertex::new([0.486f32, -0.225f32, -0.104f32], 0.375f32, 0.0625f32), ModelVertex::new([-1.414f32, -0.225f32, -0.104f32], 0.3125f32, 0.0625f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.414f32, 0.225f32, -0.654f32], 0.3125f32, 0.0f32), ModelVertex::new([-1.414f32, 0.225f32, -0.104f32], 0.3125f32, 0.0625f32), ModelVertex::new([0.486f32, 0.225f32, -0.104f32], 0.375f32, 0.0625f32), ModelVertex::new([0.486f32, 0.225f32, -0.654f32], 0.375f32, 0.0f32)], [0.0f32, 1.0f32, 0.0f32])],
        vec![],
        PartPose::offset_and_rotation(-3.136f32, -4.15f32, -2.487f32, 0.0f32, 0.0f32, -0.93899f32)
    )
}

fn bone_head_wounds_cube_7() -> ModelPart {
    ModelPart::new(
        vec![ModelPolygon::new([ModelVertex::new([-1.414f32, -0.225f32, 0.104f32], 0.3125f32, 0.0f32), ModelVertex::new([-1.414f32, 0.225f32, 0.104f32], 0.3125f32, 0.0625f32), ModelVertex::new([0.486f32, 0.225f32, 0.104f32], 0.375f32, 0.0625f32), ModelVertex::new([0.486f32, -0.225f32, 0.104f32], 0.375f32, 0.0f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.414f32, -0.225f32, 0.654f32], 0.3125f32, 0.0f32), ModelVertex::new([0.486f32, -0.225f32, 0.654f32], 0.375f32, 0.0f32), ModelVertex::new([0.486f32, 0.225f32, 0.654f32], 0.375f32, 0.0625f32), ModelVertex::new([-1.414f32, 0.225f32, 0.654f32], 0.3125f32, 0.0625f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([0.486f32, -0.225f32, 0.104f32], 0.3125f32, 0.0f32), ModelVertex::new([0.486f32, 0.225f32, 0.104f32], 0.3125f32, 0.0625f32), ModelVertex::new([0.486f32, 0.225f32, 0.654f32], 0.375f32, 0.0625f32), ModelVertex::new([0.486f32, -0.225f32, 0.654f32], 0.375f32, 0.0f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.414f32, -0.225f32, 0.104f32], 0.3125f32, 0.0f32), ModelVertex::new([-1.414f32, -0.225f32, 0.654f32], 0.375f32, 0.0f32), ModelVertex::new([-1.414f32, 0.225f32, 0.654f32], 0.375f32, 0.0625f32), ModelVertex::new([-1.414f32, 0.225f32, 0.104f32], 0.3125f32, 0.0625f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.414f32, -0.225f32, 0.104f32], 0.3125f32, 0.0f32), ModelVertex::new([0.486f32, -0.225f32, 0.104f32], 0.375f32, 0.0f32), ModelVertex::new([0.486f32, -0.225f32, 0.654f32], 0.375f32, 0.0625f32), ModelVertex::new([-1.414f32, -0.225f32, 0.654f32], 0.3125f32, 0.0625f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.414f32, 0.225f32, 0.104f32], 0.3125f32, 0.0f32), ModelVertex::new([-1.414f32, 0.225f32, 0.654f32], 0.3125f32, 0.0625f32), ModelVertex::new([0.486f32, 0.225f32, 0.654f32], 0.375f32, 0.0625f32), ModelVertex::new([0.486f32, 0.225f32, 0.104f32], 0.375f32, 0.0f32)], [0.0f32, 1.0f32, 0.0f32])],
        vec![],
        PartPose::offset_and_rotation(-3.136f32, -4.15f32, 2.887f32, 0.0f32, 0.0f32, -1.09258f32)
    )
}

fn bone_head_wounds_cube_8() -> ModelPart {
    ModelPart::new(
        vec![ModelPolygon::new([ModelVertex::new([-0.486f32, -0.225f32, 0.104f32], 0.3125f32, 0.0f32), ModelVertex::new([-0.486f32, 0.225f32, 0.104f32], 0.3125f32, 0.0625f32), ModelVertex::new([1.414f32, 0.225f32, 0.104f32], 0.375f32, 0.0625f32), ModelVertex::new([1.414f32, -0.225f32, 0.104f32], 0.375f32, 0.0f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.486f32, -0.225f32, 0.654f32], 0.3125f32, 0.0f32), ModelVertex::new([1.414f32, -0.225f32, 0.654f32], 0.375f32, 0.0f32), ModelVertex::new([1.414f32, 0.225f32, 0.654f32], 0.375f32, 0.0625f32), ModelVertex::new([-0.486f32, 0.225f32, 0.654f32], 0.3125f32, 0.0625f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([1.414f32, -0.225f32, 0.104f32], 0.3125f32, 0.0f32), ModelVertex::new([1.414f32, 0.225f32, 0.104f32], 0.3125f32, 0.0625f32), ModelVertex::new([1.414f32, 0.225f32, 0.654f32], 0.375f32, 0.0625f32), ModelVertex::new([1.414f32, -0.225f32, 0.654f32], 0.375f32, 0.0f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.486f32, -0.225f32, 0.104f32], 0.3125f32, 0.0f32), ModelVertex::new([-0.486f32, -0.225f32, 0.654f32], 0.375f32, 0.0f32), ModelVertex::new([-0.486f32, 0.225f32, 0.654f32], 0.375f32, 0.0625f32), ModelVertex::new([-0.486f32, 0.225f32, 0.104f32], 0.3125f32, 0.0625f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.486f32, -0.225f32, 0.104f32], 0.3125f32, 0.0f32), ModelVertex::new([1.414f32, -0.225f32, 0.104f32], 0.375f32, 0.0f32), ModelVertex::new([1.414f32, -0.225f32, 0.654f32], 0.375f32, 0.0625f32), ModelVertex::new([-0.486f32, -0.225f32, 0.654f32], 0.3125f32, 0.0625f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.486f32, 0.225f32, 0.104f32], 0.3125f32, 0.0f32), ModelVertex::new([-0.486f32, 0.225f32, 0.654f32], 0.3125f32, 0.0625f32), ModelVertex::new([1.414f32, 0.225f32, 0.654f32], 0.375f32, 0.0625f32), ModelVertex::new([1.414f32, 0.225f32, 0.104f32], 0.375f32, 0.0f32)], [0.0f32, 1.0f32, 0.0f32])],
        vec![],
        PartPose::offset_and_rotation(3.136f32, -4.15f32, 2.887f32, 0.0f32, 0.0f32, 1.06116f32)
    )
}

fn bone_head_wounds_cube_9() -> ModelPart {
    ModelPart::new(
        vec![ModelPolygon::new([ModelVertex::new([-0.26f32, -0.15f32, -0.611f32], 0.25f32, 0.0f32), ModelVertex::new([-0.26f32, 0.15f32, -0.611f32], 0.25f32, 0.0625f32), ModelVertex::new([1.24f32, 0.15f32, -0.611f32], 0.3125f32, 0.0625f32), ModelVertex::new([1.24f32, -0.15f32, -0.611f32], 0.3125f32, 0.0f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.26f32, -0.15f32, 1.303f32], 0.25f32, 0.0f32), ModelVertex::new([1.24f32, -0.15f32, 1.303f32], 0.3125f32, 0.0f32), ModelVertex::new([1.24f32, 0.15f32, 1.303f32], 0.3125f32, 0.0625f32), ModelVertex::new([-0.26f32, 0.15f32, 1.303f32], 0.25f32, 0.0625f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([1.24f32, -0.15f32, -0.611f32], 0.25f32, 0.0f32), ModelVertex::new([1.24f32, 0.15f32, -0.611f32], 0.25f32, 0.0625f32), ModelVertex::new([1.24f32, 0.15f32, 1.303f32], 0.3125f32, 0.0625f32), ModelVertex::new([1.24f32, -0.15f32, 1.303f32], 0.3125f32, 0.0f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.26f32, -0.15f32, -0.611f32], 0.25f32, 0.0f32), ModelVertex::new([-0.26f32, -0.15f32, 1.303f32], 0.3125f32, 0.0f32), ModelVertex::new([-0.26f32, 0.15f32, 1.303f32], 0.3125f32, 0.0625f32), ModelVertex::new([-0.26f32, 0.15f32, -0.611f32], 0.25f32, 0.0625f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.26f32, -0.15f32, -0.611f32], 0.25f32, 0.0f32), ModelVertex::new([1.24f32, -0.15f32, -0.611f32], 0.3125f32, 0.0f32), ModelVertex::new([1.24f32, -0.15f32, 1.303f32], 0.3125f32, 0.0625f32), ModelVertex::new([-0.26f32, -0.15f32, 1.303f32], 0.25f32, 0.0625f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.26f32, 0.15f32, -0.611f32], 0.25f32, 0.0f32), ModelVertex::new([-0.26f32, 0.15f32, 1.303f32], 0.25f32, 0.0625f32), ModelVertex::new([1.24f32, 0.15f32, 1.303f32], 0.3125f32, 0.0625f32), ModelVertex::new([1.24f32, 0.15f32, -0.611f32], 0.3125f32, 0.0f32)], [0.0f32, 1.0f32, 0.0f32])],
        vec![],
        PartPose::offset_and_rotation(3.11f32, -4.15f32, -0.793f32, 0.0f32, 0.0f32, 0.61959f32)
    )
}

fn bone_head_wounds_cube_10() -> ModelPart {
    ModelPart::new(
        vec![ModelPolygon::new([ModelVertex::new([-0.726f32, -0.15f32, -1.299f32], 0.25f32, 0.0f32), ModelVertex::new([-0.726f32, 0.15f32, -1.299f32], 0.25f32, 0.0625f32), ModelVertex::new([1.21f32, 0.15f32, -1.299f32], 0.3125f32, 0.0625f32), ModelVertex::new([1.21f32, -0.15f32, -1.299f32], 0.3125f32, 0.0f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.726f32, -0.15f32, 0.201f32], 0.25f32, 0.0f32), ModelVertex::new([1.21f32, -0.15f32, 0.201f32], 0.3125f32, 0.0f32), ModelVertex::new([1.21f32, 0.15f32, 0.201f32], 0.3125f32, 0.0625f32), ModelVertex::new([-0.726f32, 0.15f32, 0.201f32], 0.25f32, 0.0625f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([1.21f32, -0.15f32, -1.299f32], 0.25f32, 0.0f32), ModelVertex::new([1.21f32, 0.15f32, -1.299f32], 0.25f32, 0.0625f32), ModelVertex::new([1.21f32, 0.15f32, 0.201f32], 0.3125f32, 0.0625f32), ModelVertex::new([1.21f32, -0.15f32, 0.201f32], 0.3125f32, 0.0f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.726f32, -0.15f32, -1.299f32], 0.25f32, 0.0f32), ModelVertex::new([-0.726f32, -0.15f32, 0.201f32], 0.3125f32, 0.0f32), ModelVertex::new([-0.726f32, 0.15f32, 0.201f32], 0.3125f32, 0.0625f32), ModelVertex::new([-0.726f32, 0.15f32, -1.299f32], 0.25f32, 0.0625f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.726f32, -0.15f32, -1.299f32], 0.25f32, 0.0f32), ModelVertex::new([1.21f32, -0.15f32, -1.299f32], 0.3125f32, 0.0f32), ModelVertex::new([1.21f32, -0.15f32, 0.201f32], 0.3125f32, 0.0625f32), ModelVertex::new([-0.726f32, -0.15f32, 0.201f32], 0.25f32, 0.0625f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.726f32, 0.15f32, -1.299f32], 0.25f32, 0.0f32), ModelVertex::new([-0.726f32, 0.15f32, 0.201f32], 0.25f32, 0.0625f32), ModelVertex::new([1.21f32, 0.15f32, 0.201f32], 0.3125f32, 0.0625f32), ModelVertex::new([1.21f32, 0.15f32, -1.299f32], 0.3125f32, 0.0f32)], [0.0f32, 1.0f32, 0.0f32])],
        vec![],
        PartPose::offset_and_rotation(-1.636f32, -4.15f32, -2.881f32, -0.47124f32, 0.0f32, 0.0f32)
    )
}

fn bone_head_wounds_cube_11() -> ModelPart {
    ModelPart::new(
        vec![ModelPolygon::new([ModelVertex::new([-1.24f32, -0.15f32, -1.26f32], 0.25f32, 0.0f32), ModelVertex::new([-1.24f32, 0.15f32, -1.26f32], 0.25f32, 0.0625f32), ModelVertex::new([0.26f32, 0.15f32, -1.26f32], 0.3125f32, 0.0625f32), ModelVertex::new([0.26f32, -0.15f32, -1.26f32], 0.3125f32, 0.0f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.24f32, -0.15f32, 0.569f32], 0.25f32, 0.0f32), ModelVertex::new([0.26f32, -0.15f32, 0.569f32], 0.3125f32, 0.0f32), ModelVertex::new([0.26f32, 0.15f32, 0.569f32], 0.3125f32, 0.0625f32), ModelVertex::new([-1.24f32, 0.15f32, 0.569f32], 0.25f32, 0.0625f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([0.26f32, -0.15f32, -1.26f32], 0.25f32, 0.0f32), ModelVertex::new([0.26f32, 0.15f32, -1.26f32], 0.25f32, 0.0625f32), ModelVertex::new([0.26f32, 0.15f32, 0.569f32], 0.3125f32, 0.0625f32), ModelVertex::new([0.26f32, -0.15f32, 0.569f32], 0.3125f32, 0.0f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.24f32, -0.15f32, -1.26f32], 0.25f32, 0.0f32), ModelVertex::new([-1.24f32, -0.15f32, 0.569f32], 0.3125f32, 0.0f32), ModelVertex::new([-1.24f32, 0.15f32, 0.569f32], 0.3125f32, 0.0625f32), ModelVertex::new([-1.24f32, 0.15f32, -1.26f32], 0.25f32, 0.0625f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.24f32, -0.15f32, -1.26f32], 0.25f32, 0.0f32), ModelVertex::new([0.26f32, -0.15f32, -1.26f32], 0.3125f32, 0.0f32), ModelVertex::new([0.26f32, -0.15f32, 0.569f32], 0.3125f32, 0.0625f32), ModelVertex::new([-1.24f32, -0.15f32, 0.569f32], 0.25f32, 0.0625f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.24f32, 0.15f32, -1.26f32], 0.25f32, 0.0f32), ModelVertex::new([-1.24f32, 0.15f32, 0.569f32], 0.25f32, 0.0625f32), ModelVertex::new([0.26f32, 0.15f32, 0.569f32], 0.3125f32, 0.0625f32), ModelVertex::new([0.26f32, 0.15f32, -1.26f32], 0.3125f32, 0.0f32)], [0.0f32, 1.0f32, 0.0f32])],
        vec![],
        PartPose::offset_and_rotation(-3.11f32, -4.15f32, 1.193f32, 0.0f32, 0.0f32, -0.61959f32)
    )
}

fn bone_head_wounds_cube_12() -> ModelPart {
    ModelPart::new(
        vec![ModelPolygon::new([ModelVertex::new([-1.312f32, -0.15f32, -0.201f32], 0.25f32, 0.0f32), ModelVertex::new([-1.312f32, 0.15f32, -0.201f32], 0.25f32, 0.0625f32), ModelVertex::new([0.828f32, 0.15f32, -0.201f32], 0.3125f32, 0.0625f32), ModelVertex::new([0.828f32, -0.15f32, -0.201f32], 0.3125f32, 0.0f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.312f32, -0.15f32, 1.299f32], 0.25f32, 0.0f32), ModelVertex::new([0.828f32, -0.15f32, 1.299f32], 0.3125f32, 0.0f32), ModelVertex::new([0.828f32, 0.15f32, 1.299f32], 0.3125f32, 0.0625f32), ModelVertex::new([-1.312f32, 0.15f32, 1.299f32], 0.25f32, 0.0625f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([0.828f32, -0.15f32, -0.201f32], 0.25f32, 0.0f32), ModelVertex::new([0.828f32, 0.15f32, -0.201f32], 0.25f32, 0.0625f32), ModelVertex::new([0.828f32, 0.15f32, 1.299f32], 0.3125f32, 0.0625f32), ModelVertex::new([0.828f32, -0.15f32, 1.299f32], 0.3125f32, 0.0f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.312f32, -0.15f32, -0.201f32], 0.25f32, 0.0f32), ModelVertex::new([-1.312f32, -0.15f32, 1.299f32], 0.3125f32, 0.0f32), ModelVertex::new([-1.312f32, 0.15f32, 1.299f32], 0.3125f32, 0.0625f32), ModelVertex::new([-1.312f32, 0.15f32, -0.201f32], 0.25f32, 0.0625f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.312f32, -0.15f32, -0.201f32], 0.25f32, 0.0f32), ModelVertex::new([0.828f32, -0.15f32, -0.201f32], 0.3125f32, 0.0f32), ModelVertex::new([0.828f32, -0.15f32, 1.299f32], 0.3125f32, 0.0625f32), ModelVertex::new([-1.312f32, -0.15f32, 1.299f32], 0.25f32, 0.0625f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.312f32, 0.15f32, -0.201f32], 0.25f32, 0.0f32), ModelVertex::new([-1.312f32, 0.15f32, 1.299f32], 0.25f32, 0.0625f32), ModelVertex::new([0.828f32, 0.15f32, 1.299f32], 0.3125f32, 0.0625f32), ModelVertex::new([0.828f32, 0.15f32, -0.201f32], 0.3125f32, 0.0f32)], [0.0f32, 1.0f32, 0.0f32])],
        vec![],
        PartPose::offset_and_rotation(1.636f32, -4.15f32, 3.051f32, 0.44157f32, 0.0f32, 0.0f32)
    )
}

fn bone_head_wounds_cube_13() -> ModelPart {
    ModelPart::new(
        vec![ModelPolygon::new([ModelVertex::new([-1.414f32, -0.225f32, 0.105f32], 0.3125f32, 0.0f32), ModelVertex::new([-1.414f32, 0.225f32, 0.105f32], 0.3125f32, 0.0625f32), ModelVertex::new([0.486f32, 0.225f32, 0.105f32], 0.375f32, 0.0625f32), ModelVertex::new([0.486f32, -0.225f32, 0.105f32], 0.375f32, 0.0f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.414f32, -0.225f32, 0.655f32], 0.3125f32, 0.0f32), ModelVertex::new([0.486f32, -0.225f32, 0.655f32], 0.375f32, 0.0f32), ModelVertex::new([0.486f32, 0.225f32, 0.655f32], 0.375f32, 0.0625f32), ModelVertex::new([-1.414f32, 0.225f32, 0.655f32], 0.3125f32, 0.0625f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([0.486f32, -0.225f32, 0.105f32], 0.3125f32, 0.0f32), ModelVertex::new([0.486f32, 0.225f32, 0.105f32], 0.3125f32, 0.0625f32), ModelVertex::new([0.486f32, 0.225f32, 0.655f32], 0.375f32, 0.0625f32), ModelVertex::new([0.486f32, -0.225f32, 0.655f32], 0.375f32, 0.0f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.414f32, -0.225f32, 0.105f32], 0.3125f32, 0.0f32), ModelVertex::new([-1.414f32, -0.225f32, 0.655f32], 0.375f32, 0.0f32), ModelVertex::new([-1.414f32, 0.225f32, 0.655f32], 0.375f32, 0.0625f32), ModelVertex::new([-1.414f32, 0.225f32, 0.105f32], 0.3125f32, 0.0625f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.414f32, -0.225f32, 0.105f32], 0.3125f32, 0.0f32), ModelVertex::new([0.486f32, -0.225f32, 0.105f32], 0.375f32, 0.0f32), ModelVertex::new([0.486f32, -0.225f32, 0.655f32], 0.375f32, 0.0625f32), ModelVertex::new([-1.414f32, -0.225f32, 0.655f32], 0.3125f32, 0.0625f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.414f32, 0.225f32, 0.105f32], 0.3125f32, 0.0f32), ModelVertex::new([-1.414f32, 0.225f32, 0.655f32], 0.3125f32, 0.0625f32), ModelVertex::new([0.486f32, 0.225f32, 0.655f32], 0.375f32, 0.0625f32), ModelVertex::new([0.486f32, 0.225f32, 0.105f32], 0.375f32, 0.0f32)], [0.0f32, 1.0f32, 0.0f32])],
        vec![],
        PartPose::offset_and_rotation(0.464f32, -4.2f32, -0.18f32, 0.0f32, 0.0f32, -1.13446f32)
    )
}

fn bone_neck_core() -> ModelPart {
    ModelPart::new(
        vec![],
        vec![("front_left_seg1".to_owned(), bone_front_left_seg1()),
        ("front_right_seg1".to_owned(), bone_front_right_seg1()),
        ("back_left_seg1".to_owned(), bone_back_left_seg1()),
        ("back_right_seg1".to_owned(), bone_back_right_seg1())],
        PartPose::offset_and_rotation(0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32)
    )
}

fn bone_front_left_seg1() -> ModelPart {
    ModelPart::new(
        vec![ModelPolygon::new([ModelVertex::new([-2.1f32, -2.8f32, -2.1f32], 0.5f32, 0.0f32), ModelVertex::new([-2.1f32, 21.0f32, -2.1f32], 0.5f32, 0.16406f32), ModelVertex::new([2.1f32, 21.0f32, -2.1f32], 0.53125f32, 0.16406f32), ModelVertex::new([2.1f32, -2.8f32, -2.1f32], 0.53125f32, 0.0f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.1f32, -2.8f32, 2.1f32], 0.5f32, 0.0f32), ModelVertex::new([2.1f32, -2.8f32, 2.1f32], 0.53125f32, 0.0f32), ModelVertex::new([2.1f32, 21.0f32, 2.1f32], 0.53125f32, 0.16406f32), ModelVertex::new([-2.1f32, 21.0f32, 2.1f32], 0.5f32, 0.16406f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([2.1f32, -2.8f32, -2.1f32], 0.5f32, 0.0f32), ModelVertex::new([2.1f32, 21.0f32, -2.1f32], 0.5f32, 0.16406f32), ModelVertex::new([2.1f32, 21.0f32, 2.1f32], 0.53125f32, 0.16406f32), ModelVertex::new([2.1f32, -2.8f32, 2.1f32], 0.53125f32, 0.0f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.1f32, -2.8f32, -2.1f32], 0.5f32, 0.0f32), ModelVertex::new([-2.1f32, -2.8f32, 2.1f32], 0.53125f32, 0.0f32), ModelVertex::new([-2.1f32, 21.0f32, 2.1f32], 0.53125f32, 0.16406f32), ModelVertex::new([-2.1f32, 21.0f32, -2.1f32], 0.5f32, 0.16406f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.1f32, -2.8f32, -2.1f32], 0.5f32, 0.0f32), ModelVertex::new([2.1f32, -2.8f32, -2.1f32], 0.53125f32, 0.0f32), ModelVertex::new([2.1f32, -2.8f32, 2.1f32], 0.53125f32, 0.03125f32), ModelVertex::new([-2.1f32, -2.8f32, 2.1f32], 0.5f32, 0.03125f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.1f32, 21.0f32, -2.1f32], 0.5f32, 0.03125f32), ModelVertex::new([-2.1f32, 21.0f32, 2.1f32], 0.5f32, 0.0f32), ModelVertex::new([2.1f32, 21.0f32, 2.1f32], 0.53125f32, 0.0f32), ModelVertex::new([2.1f32, 21.0f32, -2.1f32], 0.53125f32, 0.03125f32)], [0.0f32, 1.0f32, 0.0f32])],
        vec![("front_left_seg2".to_owned(), bone_front_left_seg2())],
        PartPose::offset_and_rotation(1.102f32, 0.596f32, -0.401f32, 2.40855f32, -0.48869f32, 0.0f32)
    )
}

fn bone_front_left_seg2() -> ModelPart {
    ModelPart::new(
        vec![ModelPolygon::new([ModelVertex::new([-1.85f32, 0.0f32, -1.85f32], 0.54688f32, 0.0f32), ModelVertex::new([-1.85f32, 27.0f32, -1.85f32], 0.54688f32, 0.21094f32), ModelVertex::new([1.85f32, 27.0f32, -1.85f32], 0.57813f32, 0.21094f32), ModelVertex::new([1.85f32, 0.0f32, -1.85f32], 0.57813f32, 0.0f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.85f32, 0.0f32, 1.85f32], 0.54688f32, 0.0f32), ModelVertex::new([1.85f32, 0.0f32, 1.85f32], 0.57813f32, 0.0f32), ModelVertex::new([1.85f32, 27.0f32, 1.85f32], 0.57813f32, 0.21094f32), ModelVertex::new([-1.85f32, 27.0f32, 1.85f32], 0.54688f32, 0.21094f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([1.85f32, 0.0f32, -1.85f32], 0.54688f32, 0.0f32), ModelVertex::new([1.85f32, 27.0f32, -1.85f32], 0.54688f32, 0.21094f32), ModelVertex::new([1.85f32, 27.0f32, 1.85f32], 0.57813f32, 0.21094f32), ModelVertex::new([1.85f32, 0.0f32, 1.85f32], 0.57813f32, 0.0f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.85f32, 0.0f32, -1.85f32], 0.54688f32, 0.0f32), ModelVertex::new([-1.85f32, 0.0f32, 1.85f32], 0.57813f32, 0.0f32), ModelVertex::new([-1.85f32, 27.0f32, 1.85f32], 0.57813f32, 0.21094f32), ModelVertex::new([-1.85f32, 27.0f32, -1.85f32], 0.54688f32, 0.21094f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.85f32, 0.0f32, -1.85f32], 0.54688f32, 0.0f32), ModelVertex::new([1.85f32, 0.0f32, -1.85f32], 0.57813f32, 0.0f32), ModelVertex::new([1.85f32, 0.0f32, 1.85f32], 0.57813f32, 0.03125f32), ModelVertex::new([-1.85f32, 0.0f32, 1.85f32], 0.54688f32, 0.03125f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.85f32, 27.0f32, -1.85f32], 0.54688f32, 0.03125f32), ModelVertex::new([-1.85f32, 27.0f32, 1.85f32], 0.54688f32, 0.0f32), ModelVertex::new([1.85f32, 27.0f32, 1.85f32], 0.57813f32, 0.0f32), ModelVertex::new([1.85f32, 27.0f32, -1.85f32], 0.57813f32, 0.03125f32)], [0.0f32, 1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.3f32, -2.3f32, -2.3f32], 0.75f32, 0.0f32), ModelVertex::new([-2.3f32, 2.3f32, -2.3f32], 0.75f32, 0.03906f32), ModelVertex::new([2.3f32, 2.3f32, -2.3f32], 0.78906f32, 0.03906f32), ModelVertex::new([2.3f32, -2.3f32, -2.3f32], 0.78906f32, 0.0f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.3f32, -2.3f32, 2.3f32], 0.75f32, 0.0f32), ModelVertex::new([2.3f32, -2.3f32, 2.3f32], 0.78906f32, 0.0f32), ModelVertex::new([2.3f32, 2.3f32, 2.3f32], 0.78906f32, 0.03906f32), ModelVertex::new([-2.3f32, 2.3f32, 2.3f32], 0.75f32, 0.03906f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([2.3f32, -2.3f32, -2.3f32], 0.75f32, 0.0f32), ModelVertex::new([2.3f32, 2.3f32, -2.3f32], 0.75f32, 0.03906f32), ModelVertex::new([2.3f32, 2.3f32, 2.3f32], 0.78906f32, 0.03906f32), ModelVertex::new([2.3f32, -2.3f32, 2.3f32], 0.78906f32, 0.0f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.3f32, -2.3f32, -2.3f32], 0.75f32, 0.0f32), ModelVertex::new([-2.3f32, -2.3f32, 2.3f32], 0.78906f32, 0.0f32), ModelVertex::new([-2.3f32, 2.3f32, 2.3f32], 0.78906f32, 0.03906f32), ModelVertex::new([-2.3f32, 2.3f32, -2.3f32], 0.75f32, 0.03906f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.3f32, -2.3f32, -2.3f32], 0.75f32, 0.0f32), ModelVertex::new([2.3f32, -2.3f32, -2.3f32], 0.78906f32, 0.0f32), ModelVertex::new([2.3f32, -2.3f32, 2.3f32], 0.78906f32, 0.03906f32), ModelVertex::new([-2.3f32, -2.3f32, 2.3f32], 0.75f32, 0.03906f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.3f32, 2.3f32, -2.3f32], 0.75f32, 0.03906f32), ModelVertex::new([-2.3f32, 2.3f32, 2.3f32], 0.75f32, 0.0f32), ModelVertex::new([2.3f32, 2.3f32, 2.3f32], 0.78906f32, 0.0f32), ModelVertex::new([2.3f32, 2.3f32, -2.3f32], 0.78906f32, 0.03906f32)], [0.0f32, 1.0f32, 0.0f32])],
        vec![("front_left_seg3".to_owned(), bone_front_left_seg3())],
        PartPose::offset_and_rotation(0.0f32, 21.0f32, 0.0f32, -1.78024f32, 0.0f32, 0.0f32)
    )
}

fn bone_front_left_seg3() -> ModelPart {
    ModelPart::new(
        vec![ModelPolygon::new([ModelVertex::new([-1.5f32, 0.0f32, -1.5f32], 0.59375f32, 0.0f32), ModelVertex::new([-1.5f32, 26.401f32, -1.5f32], 0.59375f32, 0.20313f32), ModelVertex::new([1.5f32, 26.401f32, -1.5f32], 0.61719f32, 0.20313f32), ModelVertex::new([1.5f32, 0.0f32, -1.5f32], 0.61719f32, 0.0f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.5f32, 0.0f32, 1.5f32], 0.59375f32, 0.0f32), ModelVertex::new([1.5f32, 0.0f32, 1.5f32], 0.61719f32, 0.0f32), ModelVertex::new([1.5f32, 26.401f32, 1.5f32], 0.61719f32, 0.20313f32), ModelVertex::new([-1.5f32, 26.401f32, 1.5f32], 0.59375f32, 0.20313f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([1.5f32, 0.0f32, -1.5f32], 0.59375f32, 0.0f32), ModelVertex::new([1.5f32, 26.401f32, -1.5f32], 0.59375f32, 0.20313f32), ModelVertex::new([1.5f32, 26.401f32, 1.5f32], 0.61719f32, 0.20313f32), ModelVertex::new([1.5f32, 0.0f32, 1.5f32], 0.61719f32, 0.0f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.5f32, 0.0f32, -1.5f32], 0.59375f32, 0.0f32), ModelVertex::new([-1.5f32, 0.0f32, 1.5f32], 0.61719f32, 0.0f32), ModelVertex::new([-1.5f32, 26.401f32, 1.5f32], 0.61719f32, 0.20313f32), ModelVertex::new([-1.5f32, 26.401f32, -1.5f32], 0.59375f32, 0.20313f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.5f32, 0.0f32, -1.5f32], 0.59375f32, 0.0f32), ModelVertex::new([1.5f32, 0.0f32, -1.5f32], 0.61719f32, 0.0f32), ModelVertex::new([1.5f32, 0.0f32, 1.5f32], 0.61719f32, 0.02344f32), ModelVertex::new([-1.5f32, 0.0f32, 1.5f32], 0.59375f32, 0.02344f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.5f32, 26.401f32, -1.5f32], 0.59375f32, 0.02344f32), ModelVertex::new([-1.5f32, 26.401f32, 1.5f32], 0.59375f32, 0.0f32), ModelVertex::new([1.5f32, 26.401f32, 1.5f32], 0.61719f32, 0.0f32), ModelVertex::new([1.5f32, 26.401f32, -1.5f32], 0.61719f32, 0.02344f32)], [0.0f32, 1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.95f32, -1.95f32, -1.95f32], 0.75f32, 0.0f32), ModelVertex::new([-1.95f32, 1.95f32, -1.95f32], 0.75f32, 0.03906f32), ModelVertex::new([1.95f32, 1.95f32, -1.95f32], 0.78906f32, 0.03906f32), ModelVertex::new([1.95f32, -1.95f32, -1.95f32], 0.78906f32, 0.0f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.95f32, -1.95f32, 1.95f32], 0.75f32, 0.0f32), ModelVertex::new([1.95f32, -1.95f32, 1.95f32], 0.78906f32, 0.0f32), ModelVertex::new([1.95f32, 1.95f32, 1.95f32], 0.78906f32, 0.03906f32), ModelVertex::new([-1.95f32, 1.95f32, 1.95f32], 0.75f32, 0.03906f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([1.95f32, -1.95f32, -1.95f32], 0.75f32, 0.0f32), ModelVertex::new([1.95f32, 1.95f32, -1.95f32], 0.75f32, 0.03906f32), ModelVertex::new([1.95f32, 1.95f32, 1.95f32], 0.78906f32, 0.03906f32), ModelVertex::new([1.95f32, -1.95f32, 1.95f32], 0.78906f32, 0.0f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.95f32, -1.95f32, -1.95f32], 0.75f32, 0.0f32), ModelVertex::new([-1.95f32, -1.95f32, 1.95f32], 0.78906f32, 0.0f32), ModelVertex::new([-1.95f32, 1.95f32, 1.95f32], 0.78906f32, 0.03906f32), ModelVertex::new([-1.95f32, 1.95f32, -1.95f32], 0.75f32, 0.03906f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.95f32, -1.95f32, -1.95f32], 0.75f32, 0.0f32), ModelVertex::new([1.95f32, -1.95f32, -1.95f32], 0.78906f32, 0.0f32), ModelVertex::new([1.95f32, -1.95f32, 1.95f32], 0.78906f32, 0.03906f32), ModelVertex::new([-1.95f32, -1.95f32, 1.95f32], 0.75f32, 0.03906f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.95f32, 1.95f32, -1.95f32], 0.75f32, 0.03906f32), ModelVertex::new([-1.95f32, 1.95f32, 1.95f32], 0.75f32, 0.0f32), ModelVertex::new([1.95f32, 1.95f32, 1.95f32], 0.78906f32, 0.0f32), ModelVertex::new([1.95f32, 1.95f32, -1.95f32], 0.78906f32, 0.03906f32)], [0.0f32, 1.0f32, 0.0f32])],
        vec![("front_left_tip".to_owned(), bone_front_left_tip())],
        PartPose::offset_and_rotation(0.0f32, 27.0f32, 0.0f32, -0.50615f32, 0.0f32, 0.0f32)
    )
}

fn bone_front_left_tip() -> ModelPart {
    ModelPart::new(
        vec![ModelPolygon::new([ModelVertex::new([-1.3f32, -0.2f32, -1.3f32], 0.64063f32, 0.0625f32), ModelVertex::new([-1.3f32, 2.6f32, -1.3f32], 0.64063f32, 0.08594f32), ModelVertex::new([1.3f32, 2.6f32, -1.3f32], 0.66406f32, 0.08594f32), ModelVertex::new([1.3f32, -0.2f32, -1.3f32], 0.66406f32, 0.0625f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.3f32, -0.2f32, 1.3f32], 0.64063f32, 0.0625f32), ModelVertex::new([1.3f32, -0.2f32, 1.3f32], 0.66406f32, 0.0625f32), ModelVertex::new([1.3f32, 2.6f32, 1.3f32], 0.66406f32, 0.08594f32), ModelVertex::new([-1.3f32, 2.6f32, 1.3f32], 0.64063f32, 0.08594f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([1.3f32, -0.2f32, -1.3f32], 0.64063f32, 0.0625f32), ModelVertex::new([1.3f32, 2.6f32, -1.3f32], 0.64063f32, 0.08594f32), ModelVertex::new([1.3f32, 2.6f32, 1.3f32], 0.66406f32, 0.08594f32), ModelVertex::new([1.3f32, -0.2f32, 1.3f32], 0.66406f32, 0.0625f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.3f32, -0.2f32, -1.3f32], 0.64063f32, 0.0625f32), ModelVertex::new([-1.3f32, -0.2f32, 1.3f32], 0.66406f32, 0.0625f32), ModelVertex::new([-1.3f32, 2.6f32, 1.3f32], 0.66406f32, 0.08594f32), ModelVertex::new([-1.3f32, 2.6f32, -1.3f32], 0.64063f32, 0.08594f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.3f32, -0.2f32, -1.3f32], 0.64063f32, 0.0625f32), ModelVertex::new([1.3f32, -0.2f32, -1.3f32], 0.66406f32, 0.0625f32), ModelVertex::new([1.3f32, -0.2f32, 1.3f32], 0.66406f32, 0.08594f32), ModelVertex::new([-1.3f32, -0.2f32, 1.3f32], 0.64063f32, 0.08594f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.3f32, 2.6f32, -1.3f32], 0.64063f32, 0.08594f32), ModelVertex::new([-1.3f32, 2.6f32, 1.3f32], 0.64063f32, 0.0625f32), ModelVertex::new([1.3f32, 2.6f32, 1.3f32], 0.66406f32, 0.0625f32), ModelVertex::new([1.3f32, 2.6f32, -1.3f32], 0.66406f32, 0.08594f32)], [0.0f32, 1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.6f32, 2.4f32, -0.6f32], 0.6875f32, 0.09375f32), ModelVertex::new([-0.6f32, 5.0f32, -0.6f32], 0.6875f32, 0.11719f32), ModelVertex::new([0.6f32, 5.0f32, -0.6f32], 0.69531f32, 0.11719f32), ModelVertex::new([0.6f32, 2.4f32, -0.6f32], 0.69531f32, 0.09375f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.6f32, 2.4f32, 0.6f32], 0.6875f32, 0.09375f32), ModelVertex::new([0.6f32, 2.4f32, 0.6f32], 0.69531f32, 0.09375f32), ModelVertex::new([0.6f32, 5.0f32, 0.6f32], 0.69531f32, 0.11719f32), ModelVertex::new([-0.6f32, 5.0f32, 0.6f32], 0.6875f32, 0.11719f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([0.6f32, 2.4f32, -0.6f32], 0.6875f32, 0.09375f32), ModelVertex::new([0.6f32, 5.0f32, -0.6f32], 0.6875f32, 0.11719f32), ModelVertex::new([0.6f32, 5.0f32, 0.6f32], 0.69531f32, 0.11719f32), ModelVertex::new([0.6f32, 2.4f32, 0.6f32], 0.69531f32, 0.09375f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.6f32, 2.4f32, -0.6f32], 0.6875f32, 0.09375f32), ModelVertex::new([-0.6f32, 2.4f32, 0.6f32], 0.69531f32, 0.09375f32), ModelVertex::new([-0.6f32, 5.0f32, 0.6f32], 0.69531f32, 0.11719f32), ModelVertex::new([-0.6f32, 5.0f32, -0.6f32], 0.6875f32, 0.11719f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.6f32, 2.4f32, -0.6f32], 0.6875f32, 0.09375f32), ModelVertex::new([0.6f32, 2.4f32, -0.6f32], 0.69531f32, 0.09375f32), ModelVertex::new([0.6f32, 2.4f32, 0.6f32], 0.69531f32, 0.10156f32), ModelVertex::new([-0.6f32, 2.4f32, 0.6f32], 0.6875f32, 0.10156f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.6f32, 5.0f32, -0.6f32], 0.6875f32, 0.10156f32), ModelVertex::new([-0.6f32, 5.0f32, 0.6f32], 0.6875f32, 0.09375f32), ModelVertex::new([0.6f32, 5.0f32, 0.6f32], 0.69531f32, 0.09375f32), ModelVertex::new([0.6f32, 5.0f32, -0.6f32], 0.69531f32, 0.10156f32)], [0.0f32, 1.0f32, 0.0f32])],
        vec![],
        PartPose::offset_and_rotation(0.0f32, 26.401f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32)
    )
}

fn bone_front_right_seg1() -> ModelPart {
    ModelPart::new(
        vec![ModelPolygon::new([ModelVertex::new([-2.1f32, -4.0f32, -2.1f32], 0.5f32, 0.0f32), ModelVertex::new([-2.1f32, 17.0f32, -2.1f32], 0.5f32, 0.13281f32), ModelVertex::new([2.1f32, 17.0f32, -2.1f32], 0.53125f32, 0.13281f32), ModelVertex::new([2.1f32, -4.0f32, -2.1f32], 0.53125f32, 0.0f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.1f32, -4.0f32, 2.1f32], 0.5f32, 0.0f32), ModelVertex::new([2.1f32, -4.0f32, 2.1f32], 0.53125f32, 0.0f32), ModelVertex::new([2.1f32, 17.0f32, 2.1f32], 0.53125f32, 0.13281f32), ModelVertex::new([-2.1f32, 17.0f32, 2.1f32], 0.5f32, 0.13281f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([2.1f32, -4.0f32, -2.1f32], 0.5f32, 0.0f32), ModelVertex::new([2.1f32, 17.0f32, -2.1f32], 0.5f32, 0.13281f32), ModelVertex::new([2.1f32, 17.0f32, 2.1f32], 0.53125f32, 0.13281f32), ModelVertex::new([2.1f32, -4.0f32, 2.1f32], 0.53125f32, 0.0f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.1f32, -4.0f32, -2.1f32], 0.5f32, 0.0f32), ModelVertex::new([-2.1f32, -4.0f32, 2.1f32], 0.53125f32, 0.0f32), ModelVertex::new([-2.1f32, 17.0f32, 2.1f32], 0.53125f32, 0.13281f32), ModelVertex::new([-2.1f32, 17.0f32, -2.1f32], 0.5f32, 0.13281f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.1f32, -4.0f32, -2.1f32], 0.5f32, 0.0f32), ModelVertex::new([2.1f32, -4.0f32, -2.1f32], 0.53125f32, 0.0f32), ModelVertex::new([2.1f32, -4.0f32, 2.1f32], 0.53125f32, 0.03125f32), ModelVertex::new([-2.1f32, -4.0f32, 2.1f32], 0.5f32, 0.03125f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.1f32, 17.0f32, -2.1f32], 0.5f32, 0.03125f32), ModelVertex::new([-2.1f32, 17.0f32, 2.1f32], 0.5f32, 0.0f32), ModelVertex::new([2.1f32, 17.0f32, 2.1f32], 0.53125f32, 0.0f32), ModelVertex::new([2.1f32, 17.0f32, -2.1f32], 0.53125f32, 0.03125f32)], [0.0f32, 1.0f32, 0.0f32])],
        vec![("front_right_seg2".to_owned(), bone_front_right_seg2())],
        PartPose::offset_and_rotation(0.465f32, -0.843f32, -0.449f32, 1.95477f32, 1.36136f32, 0.0f32)
    )
}

fn bone_front_right_seg2() -> ModelPart {
    ModelPart::new(
        vec![ModelPolygon::new([ModelVertex::new([-1.85f32, 0.0f32, -1.85f32], 0.54688f32, 0.0f32), ModelVertex::new([-1.85f32, 30.0f32, -1.85f32], 0.54688f32, 0.23438f32), ModelVertex::new([1.85f32, 30.0f32, -1.85f32], 0.57813f32, 0.23438f32), ModelVertex::new([1.85f32, 0.0f32, -1.85f32], 0.57813f32, 0.0f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.85f32, 0.0f32, 1.85f32], 0.54688f32, 0.0f32), ModelVertex::new([1.85f32, 0.0f32, 1.85f32], 0.57813f32, 0.0f32), ModelVertex::new([1.85f32, 30.0f32, 1.85f32], 0.57813f32, 0.23438f32), ModelVertex::new([-1.85f32, 30.0f32, 1.85f32], 0.54688f32, 0.23438f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([1.85f32, 0.0f32, -1.85f32], 0.54688f32, 0.0f32), ModelVertex::new([1.85f32, 30.0f32, -1.85f32], 0.54688f32, 0.23438f32), ModelVertex::new([1.85f32, 30.0f32, 1.85f32], 0.57813f32, 0.23438f32), ModelVertex::new([1.85f32, 0.0f32, 1.85f32], 0.57813f32, 0.0f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.85f32, 0.0f32, -1.85f32], 0.54688f32, 0.0f32), ModelVertex::new([-1.85f32, 0.0f32, 1.85f32], 0.57813f32, 0.0f32), ModelVertex::new([-1.85f32, 30.0f32, 1.85f32], 0.57813f32, 0.23438f32), ModelVertex::new([-1.85f32, 30.0f32, -1.85f32], 0.54688f32, 0.23438f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.85f32, 0.0f32, -1.85f32], 0.54688f32, 0.0f32), ModelVertex::new([1.85f32, 0.0f32, -1.85f32], 0.57813f32, 0.0f32), ModelVertex::new([1.85f32, 0.0f32, 1.85f32], 0.57813f32, 0.03125f32), ModelVertex::new([-1.85f32, 0.0f32, 1.85f32], 0.54688f32, 0.03125f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.85f32, 30.0f32, -1.85f32], 0.54688f32, 0.03125f32), ModelVertex::new([-1.85f32, 30.0f32, 1.85f32], 0.54688f32, 0.0f32), ModelVertex::new([1.85f32, 30.0f32, 1.85f32], 0.57813f32, 0.0f32), ModelVertex::new([1.85f32, 30.0f32, -1.85f32], 0.57813f32, 0.03125f32)], [0.0f32, 1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.3f32, -2.3f32, -2.3f32], 0.75f32, 0.0f32), ModelVertex::new([-2.3f32, 2.3f32, -2.3f32], 0.75f32, 0.03906f32), ModelVertex::new([2.3f32, 2.3f32, -2.3f32], 0.78906f32, 0.03906f32), ModelVertex::new([2.3f32, -2.3f32, -2.3f32], 0.78906f32, 0.0f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.3f32, -2.3f32, 2.3f32], 0.75f32, 0.0f32), ModelVertex::new([2.3f32, -2.3f32, 2.3f32], 0.78906f32, 0.0f32), ModelVertex::new([2.3f32, 2.3f32, 2.3f32], 0.78906f32, 0.03906f32), ModelVertex::new([-2.3f32, 2.3f32, 2.3f32], 0.75f32, 0.03906f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([2.3f32, -2.3f32, -2.3f32], 0.75f32, 0.0f32), ModelVertex::new([2.3f32, 2.3f32, -2.3f32], 0.75f32, 0.03906f32), ModelVertex::new([2.3f32, 2.3f32, 2.3f32], 0.78906f32, 0.03906f32), ModelVertex::new([2.3f32, -2.3f32, 2.3f32], 0.78906f32, 0.0f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.3f32, -2.3f32, -2.3f32], 0.75f32, 0.0f32), ModelVertex::new([-2.3f32, -2.3f32, 2.3f32], 0.78906f32, 0.0f32), ModelVertex::new([-2.3f32, 2.3f32, 2.3f32], 0.78906f32, 0.03906f32), ModelVertex::new([-2.3f32, 2.3f32, -2.3f32], 0.75f32, 0.03906f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.3f32, -2.3f32, -2.3f32], 0.75f32, 0.0f32), ModelVertex::new([2.3f32, -2.3f32, -2.3f32], 0.78906f32, 0.0f32), ModelVertex::new([2.3f32, -2.3f32, 2.3f32], 0.78906f32, 0.03906f32), ModelVertex::new([-2.3f32, -2.3f32, 2.3f32], 0.75f32, 0.03906f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.3f32, 2.3f32, -2.3f32], 0.75f32, 0.03906f32), ModelVertex::new([-2.3f32, 2.3f32, 2.3f32], 0.75f32, 0.0f32), ModelVertex::new([2.3f32, 2.3f32, 2.3f32], 0.78906f32, 0.0f32), ModelVertex::new([2.3f32, 2.3f32, -2.3f32], 0.78906f32, 0.03906f32)], [0.0f32, 1.0f32, 0.0f32])],
        vec![("front_right_seg3".to_owned(), bone_front_right_seg3())],
        PartPose::offset_and_rotation(0.0f32, 17.0f32, 0.0f32, -1.18682f32, 0.0f32, 0.0f32)
    )
}

fn bone_front_right_seg3() -> ModelPart {
    ModelPart::new(
        vec![ModelPolygon::new([ModelVertex::new([-1.5f32, 0.0f32, -1.5f32], 0.59375f32, 0.0f32), ModelVertex::new([-1.5f32, 18.664f32, -1.5f32], 0.59375f32, 0.14844f32), ModelVertex::new([1.5f32, 18.664f32, -1.5f32], 0.61719f32, 0.14844f32), ModelVertex::new([1.5f32, 0.0f32, -1.5f32], 0.61719f32, 0.0f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.5f32, 0.0f32, 1.5f32], 0.59375f32, 0.0f32), ModelVertex::new([1.5f32, 0.0f32, 1.5f32], 0.61719f32, 0.0f32), ModelVertex::new([1.5f32, 18.664f32, 1.5f32], 0.61719f32, 0.14844f32), ModelVertex::new([-1.5f32, 18.664f32, 1.5f32], 0.59375f32, 0.14844f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([1.5f32, 0.0f32, -1.5f32], 0.59375f32, 0.0f32), ModelVertex::new([1.5f32, 18.664f32, -1.5f32], 0.59375f32, 0.14844f32), ModelVertex::new([1.5f32, 18.664f32, 1.5f32], 0.61719f32, 0.14844f32), ModelVertex::new([1.5f32, 0.0f32, 1.5f32], 0.61719f32, 0.0f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.5f32, 0.0f32, -1.5f32], 0.59375f32, 0.0f32), ModelVertex::new([-1.5f32, 0.0f32, 1.5f32], 0.61719f32, 0.0f32), ModelVertex::new([-1.5f32, 18.664f32, 1.5f32], 0.61719f32, 0.14844f32), ModelVertex::new([-1.5f32, 18.664f32, -1.5f32], 0.59375f32, 0.14844f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.5f32, 0.0f32, -1.5f32], 0.59375f32, 0.0f32), ModelVertex::new([1.5f32, 0.0f32, -1.5f32], 0.61719f32, 0.0f32), ModelVertex::new([1.5f32, 0.0f32, 1.5f32], 0.61719f32, 0.02344f32), ModelVertex::new([-1.5f32, 0.0f32, 1.5f32], 0.59375f32, 0.02344f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.5f32, 18.664f32, -1.5f32], 0.59375f32, 0.02344f32), ModelVertex::new([-1.5f32, 18.664f32, 1.5f32], 0.59375f32, 0.0f32), ModelVertex::new([1.5f32, 18.664f32, 1.5f32], 0.61719f32, 0.0f32), ModelVertex::new([1.5f32, 18.664f32, -1.5f32], 0.61719f32, 0.02344f32)], [0.0f32, 1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.95f32, -1.95f32, -1.95f32], 0.75f32, 0.0f32), ModelVertex::new([-1.95f32, 1.95f32, -1.95f32], 0.75f32, 0.03906f32), ModelVertex::new([1.95f32, 1.95f32, -1.95f32], 0.78906f32, 0.03906f32), ModelVertex::new([1.95f32, -1.95f32, -1.95f32], 0.78906f32, 0.0f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.95f32, -1.95f32, 1.95f32], 0.75f32, 0.0f32), ModelVertex::new([1.95f32, -1.95f32, 1.95f32], 0.78906f32, 0.0f32), ModelVertex::new([1.95f32, 1.95f32, 1.95f32], 0.78906f32, 0.03906f32), ModelVertex::new([-1.95f32, 1.95f32, 1.95f32], 0.75f32, 0.03906f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([1.95f32, -1.95f32, -1.95f32], 0.75f32, 0.0f32), ModelVertex::new([1.95f32, 1.95f32, -1.95f32], 0.75f32, 0.03906f32), ModelVertex::new([1.95f32, 1.95f32, 1.95f32], 0.78906f32, 0.03906f32), ModelVertex::new([1.95f32, -1.95f32, 1.95f32], 0.78906f32, 0.0f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.95f32, -1.95f32, -1.95f32], 0.75f32, 0.0f32), ModelVertex::new([-1.95f32, -1.95f32, 1.95f32], 0.78906f32, 0.0f32), ModelVertex::new([-1.95f32, 1.95f32, 1.95f32], 0.78906f32, 0.03906f32), ModelVertex::new([-1.95f32, 1.95f32, -1.95f32], 0.75f32, 0.03906f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.95f32, -1.95f32, -1.95f32], 0.75f32, 0.0f32), ModelVertex::new([1.95f32, -1.95f32, -1.95f32], 0.78906f32, 0.0f32), ModelVertex::new([1.95f32, -1.95f32, 1.95f32], 0.78906f32, 0.03906f32), ModelVertex::new([-1.95f32, -1.95f32, 1.95f32], 0.75f32, 0.03906f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.95f32, 1.95f32, -1.95f32], 0.75f32, 0.03906f32), ModelVertex::new([-1.95f32, 1.95f32, 1.95f32], 0.75f32, 0.0f32), ModelVertex::new([1.95f32, 1.95f32, 1.95f32], 0.78906f32, 0.0f32), ModelVertex::new([1.95f32, 1.95f32, -1.95f32], 0.78906f32, 0.03906f32)], [0.0f32, 1.0f32, 0.0f32])],
        vec![("front_right_tip".to_owned(), bone_front_right_tip())],
        PartPose::offset_and_rotation(0.0f32, 30.0f32, 0.0f32, -0.8203f32, 0.0f32, 0.0f32)
    )
}

fn bone_front_right_tip() -> ModelPart {
    ModelPart::new(
        vec![ModelPolygon::new([ModelVertex::new([-1.3f32, -0.2f32, -1.3f32], 0.64063f32, 0.0625f32), ModelVertex::new([-1.3f32, 2.6f32, -1.3f32], 0.64063f32, 0.08594f32), ModelVertex::new([1.3f32, 2.6f32, -1.3f32], 0.66406f32, 0.08594f32), ModelVertex::new([1.3f32, -0.2f32, -1.3f32], 0.66406f32, 0.0625f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.3f32, -0.2f32, 1.3f32], 0.64063f32, 0.0625f32), ModelVertex::new([1.3f32, -0.2f32, 1.3f32], 0.66406f32, 0.0625f32), ModelVertex::new([1.3f32, 2.6f32, 1.3f32], 0.66406f32, 0.08594f32), ModelVertex::new([-1.3f32, 2.6f32, 1.3f32], 0.64063f32, 0.08594f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([1.3f32, -0.2f32, -1.3f32], 0.64063f32, 0.0625f32), ModelVertex::new([1.3f32, 2.6f32, -1.3f32], 0.64063f32, 0.08594f32), ModelVertex::new([1.3f32, 2.6f32, 1.3f32], 0.66406f32, 0.08594f32), ModelVertex::new([1.3f32, -0.2f32, 1.3f32], 0.66406f32, 0.0625f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.3f32, -0.2f32, -1.3f32], 0.64063f32, 0.0625f32), ModelVertex::new([-1.3f32, -0.2f32, 1.3f32], 0.66406f32, 0.0625f32), ModelVertex::new([-1.3f32, 2.6f32, 1.3f32], 0.66406f32, 0.08594f32), ModelVertex::new([-1.3f32, 2.6f32, -1.3f32], 0.64063f32, 0.08594f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.3f32, -0.2f32, -1.3f32], 0.64063f32, 0.0625f32), ModelVertex::new([1.3f32, -0.2f32, -1.3f32], 0.66406f32, 0.0625f32), ModelVertex::new([1.3f32, -0.2f32, 1.3f32], 0.66406f32, 0.08594f32), ModelVertex::new([-1.3f32, -0.2f32, 1.3f32], 0.64063f32, 0.08594f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.3f32, 2.6f32, -1.3f32], 0.64063f32, 0.08594f32), ModelVertex::new([-1.3f32, 2.6f32, 1.3f32], 0.64063f32, 0.0625f32), ModelVertex::new([1.3f32, 2.6f32, 1.3f32], 0.66406f32, 0.0625f32), ModelVertex::new([1.3f32, 2.6f32, -1.3f32], 0.66406f32, 0.08594f32)], [0.0f32, 1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.6f32, 2.4f32, -0.6f32], 0.6875f32, 0.09375f32), ModelVertex::new([-0.6f32, 5.0f32, -0.6f32], 0.6875f32, 0.11719f32), ModelVertex::new([0.6f32, 5.0f32, -0.6f32], 0.69531f32, 0.11719f32), ModelVertex::new([0.6f32, 2.4f32, -0.6f32], 0.69531f32, 0.09375f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.6f32, 2.4f32, 0.6f32], 0.6875f32, 0.09375f32), ModelVertex::new([0.6f32, 2.4f32, 0.6f32], 0.69531f32, 0.09375f32), ModelVertex::new([0.6f32, 5.0f32, 0.6f32], 0.69531f32, 0.11719f32), ModelVertex::new([-0.6f32, 5.0f32, 0.6f32], 0.6875f32, 0.11719f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([0.6f32, 2.4f32, -0.6f32], 0.6875f32, 0.09375f32), ModelVertex::new([0.6f32, 5.0f32, -0.6f32], 0.6875f32, 0.11719f32), ModelVertex::new([0.6f32, 5.0f32, 0.6f32], 0.69531f32, 0.11719f32), ModelVertex::new([0.6f32, 2.4f32, 0.6f32], 0.69531f32, 0.09375f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.6f32, 2.4f32, -0.6f32], 0.6875f32, 0.09375f32), ModelVertex::new([-0.6f32, 2.4f32, 0.6f32], 0.69531f32, 0.09375f32), ModelVertex::new([-0.6f32, 5.0f32, 0.6f32], 0.69531f32, 0.11719f32), ModelVertex::new([-0.6f32, 5.0f32, -0.6f32], 0.6875f32, 0.11719f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.6f32, 2.4f32, -0.6f32], 0.6875f32, 0.09375f32), ModelVertex::new([0.6f32, 2.4f32, -0.6f32], 0.69531f32, 0.09375f32), ModelVertex::new([0.6f32, 2.4f32, 0.6f32], 0.69531f32, 0.10156f32), ModelVertex::new([-0.6f32, 2.4f32, 0.6f32], 0.6875f32, 0.10156f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.6f32, 5.0f32, -0.6f32], 0.6875f32, 0.10156f32), ModelVertex::new([-0.6f32, 5.0f32, 0.6f32], 0.6875f32, 0.09375f32), ModelVertex::new([0.6f32, 5.0f32, 0.6f32], 0.69531f32, 0.09375f32), ModelVertex::new([0.6f32, 5.0f32, -0.6f32], 0.69531f32, 0.10156f32)], [0.0f32, 1.0f32, 0.0f32])],
        vec![],
        PartPose::offset_and_rotation(0.0f32, 18.664f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32)
    )
}

fn bone_back_left_seg1() -> ModelPart {
    ModelPart::new(
        vec![ModelPolygon::new([ModelVertex::new([-2.1f32, -2.8f32, -2.1f32], 0.5f32, 0.0f32), ModelVertex::new([-2.1f32, 23.0f32, -2.1f32], 0.5f32, 0.17969f32), ModelVertex::new([2.1f32, 23.0f32, -2.1f32], 0.53125f32, 0.17969f32), ModelVertex::new([2.1f32, -2.8f32, -2.1f32], 0.53125f32, 0.0f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.1f32, -2.8f32, 2.1f32], 0.5f32, 0.0f32), ModelVertex::new([2.1f32, -2.8f32, 2.1f32], 0.53125f32, 0.0f32), ModelVertex::new([2.1f32, 23.0f32, 2.1f32], 0.53125f32, 0.17969f32), ModelVertex::new([-2.1f32, 23.0f32, 2.1f32], 0.5f32, 0.17969f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([2.1f32, -2.8f32, -2.1f32], 0.5f32, 0.0f32), ModelVertex::new([2.1f32, 23.0f32, -2.1f32], 0.5f32, 0.17969f32), ModelVertex::new([2.1f32, 23.0f32, 2.1f32], 0.53125f32, 0.17969f32), ModelVertex::new([2.1f32, -2.8f32, 2.1f32], 0.53125f32, 0.0f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.1f32, -2.8f32, -2.1f32], 0.5f32, 0.0f32), ModelVertex::new([-2.1f32, -2.8f32, 2.1f32], 0.53125f32, 0.0f32), ModelVertex::new([-2.1f32, 23.0f32, 2.1f32], 0.53125f32, 0.17969f32), ModelVertex::new([-2.1f32, 23.0f32, -2.1f32], 0.5f32, 0.17969f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.1f32, -2.8f32, -2.1f32], 0.5f32, 0.0f32), ModelVertex::new([2.1f32, -2.8f32, -2.1f32], 0.53125f32, 0.0f32), ModelVertex::new([2.1f32, -2.8f32, 2.1f32], 0.53125f32, 0.03125f32), ModelVertex::new([-2.1f32, -2.8f32, 2.1f32], 0.5f32, 0.03125f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.1f32, 23.0f32, -2.1f32], 0.5f32, 0.03125f32), ModelVertex::new([-2.1f32, 23.0f32, 2.1f32], 0.5f32, 0.0f32), ModelVertex::new([2.1f32, 23.0f32, 2.1f32], 0.53125f32, 0.0f32), ModelVertex::new([2.1f32, 23.0f32, -2.1f32], 0.53125f32, 0.03125f32)], [0.0f32, 1.0f32, 0.0f32])],
        vec![("back_left_seg2".to_owned(), bone_back_left_seg2())],
        PartPose::offset_and_rotation(1.491f32, 1.498f32, -0.888f32, 2.33874f32, -2.05949f32, 0.0f32)
    )
}

fn bone_back_left_seg2() -> ModelPart {
    ModelPart::new(
        vec![ModelPolygon::new([ModelVertex::new([-1.85f32, 0.0f32, -1.85f32], 0.54688f32, 0.0f32), ModelVertex::new([-1.85f32, 25.0f32, -1.85f32], 0.54688f32, 0.19531f32), ModelVertex::new([1.85f32, 25.0f32, -1.85f32], 0.57813f32, 0.19531f32), ModelVertex::new([1.85f32, 0.0f32, -1.85f32], 0.57813f32, 0.0f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.85f32, 0.0f32, 1.85f32], 0.54688f32, 0.0f32), ModelVertex::new([1.85f32, 0.0f32, 1.85f32], 0.57813f32, 0.0f32), ModelVertex::new([1.85f32, 25.0f32, 1.85f32], 0.57813f32, 0.19531f32), ModelVertex::new([-1.85f32, 25.0f32, 1.85f32], 0.54688f32, 0.19531f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([1.85f32, 0.0f32, -1.85f32], 0.54688f32, 0.0f32), ModelVertex::new([1.85f32, 25.0f32, -1.85f32], 0.54688f32, 0.19531f32), ModelVertex::new([1.85f32, 25.0f32, 1.85f32], 0.57813f32, 0.19531f32), ModelVertex::new([1.85f32, 0.0f32, 1.85f32], 0.57813f32, 0.0f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.85f32, 0.0f32, -1.85f32], 0.54688f32, 0.0f32), ModelVertex::new([-1.85f32, 0.0f32, 1.85f32], 0.57813f32, 0.0f32), ModelVertex::new([-1.85f32, 25.0f32, 1.85f32], 0.57813f32, 0.19531f32), ModelVertex::new([-1.85f32, 25.0f32, -1.85f32], 0.54688f32, 0.19531f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.85f32, 0.0f32, -1.85f32], 0.54688f32, 0.0f32), ModelVertex::new([1.85f32, 0.0f32, -1.85f32], 0.57813f32, 0.0f32), ModelVertex::new([1.85f32, 0.0f32, 1.85f32], 0.57813f32, 0.03125f32), ModelVertex::new([-1.85f32, 0.0f32, 1.85f32], 0.54688f32, 0.03125f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.85f32, 25.0f32, -1.85f32], 0.54688f32, 0.03125f32), ModelVertex::new([-1.85f32, 25.0f32, 1.85f32], 0.54688f32, 0.0f32), ModelVertex::new([1.85f32, 25.0f32, 1.85f32], 0.57813f32, 0.0f32), ModelVertex::new([1.85f32, 25.0f32, -1.85f32], 0.57813f32, 0.03125f32)], [0.0f32, 1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.3f32, -2.3f32, -2.3f32], 0.75f32, 0.0f32), ModelVertex::new([-2.3f32, 2.3f32, -2.3f32], 0.75f32, 0.03906f32), ModelVertex::new([2.3f32, 2.3f32, -2.3f32], 0.78906f32, 0.03906f32), ModelVertex::new([2.3f32, -2.3f32, -2.3f32], 0.78906f32, 0.0f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.3f32, -2.3f32, 2.3f32], 0.75f32, 0.0f32), ModelVertex::new([2.3f32, -2.3f32, 2.3f32], 0.78906f32, 0.0f32), ModelVertex::new([2.3f32, 2.3f32, 2.3f32], 0.78906f32, 0.03906f32), ModelVertex::new([-2.3f32, 2.3f32, 2.3f32], 0.75f32, 0.03906f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([2.3f32, -2.3f32, -2.3f32], 0.75f32, 0.0f32), ModelVertex::new([2.3f32, 2.3f32, -2.3f32], 0.75f32, 0.03906f32), ModelVertex::new([2.3f32, 2.3f32, 2.3f32], 0.78906f32, 0.03906f32), ModelVertex::new([2.3f32, -2.3f32, 2.3f32], 0.78906f32, 0.0f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.3f32, -2.3f32, -2.3f32], 0.75f32, 0.0f32), ModelVertex::new([-2.3f32, -2.3f32, 2.3f32], 0.78906f32, 0.0f32), ModelVertex::new([-2.3f32, 2.3f32, 2.3f32], 0.78906f32, 0.03906f32), ModelVertex::new([-2.3f32, 2.3f32, -2.3f32], 0.75f32, 0.03906f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.3f32, -2.3f32, -2.3f32], 0.75f32, 0.0f32), ModelVertex::new([2.3f32, -2.3f32, -2.3f32], 0.78906f32, 0.0f32), ModelVertex::new([2.3f32, -2.3f32, 2.3f32], 0.78906f32, 0.03906f32), ModelVertex::new([-2.3f32, -2.3f32, 2.3f32], 0.75f32, 0.03906f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.3f32, 2.3f32, -2.3f32], 0.75f32, 0.03906f32), ModelVertex::new([-2.3f32, 2.3f32, 2.3f32], 0.75f32, 0.0f32), ModelVertex::new([2.3f32, 2.3f32, 2.3f32], 0.78906f32, 0.0f32), ModelVertex::new([2.3f32, 2.3f32, -2.3f32], 0.78906f32, 0.03906f32)], [0.0f32, 1.0f32, 0.0f32])],
        vec![("back_left_seg3".to_owned(), bone_back_left_seg3())],
        PartPose::offset_and_rotation(0.0f32, 23.0f32, 0.0f32, -1.8675f32, 0.0f32, 0.0f32)
    )
}

fn bone_back_left_seg3() -> ModelPart {
    ModelPart::new(
        vec![ModelPolygon::new([ModelVertex::new([-1.5f32, 0.0f32, -1.5f32], 0.59375f32, 0.0f32), ModelVertex::new([-1.5f32, 25.769f32, -1.5f32], 0.59375f32, 0.20313f32), ModelVertex::new([1.5f32, 25.769f32, -1.5f32], 0.61719f32, 0.20313f32), ModelVertex::new([1.5f32, 0.0f32, -1.5f32], 0.61719f32, 0.0f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.5f32, 0.0f32, 1.5f32], 0.59375f32, 0.0f32), ModelVertex::new([1.5f32, 0.0f32, 1.5f32], 0.61719f32, 0.0f32), ModelVertex::new([1.5f32, 25.769f32, 1.5f32], 0.61719f32, 0.20313f32), ModelVertex::new([-1.5f32, 25.769f32, 1.5f32], 0.59375f32, 0.20313f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([1.5f32, 0.0f32, -1.5f32], 0.59375f32, 0.0f32), ModelVertex::new([1.5f32, 25.769f32, -1.5f32], 0.59375f32, 0.20313f32), ModelVertex::new([1.5f32, 25.769f32, 1.5f32], 0.61719f32, 0.20313f32), ModelVertex::new([1.5f32, 0.0f32, 1.5f32], 0.61719f32, 0.0f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.5f32, 0.0f32, -1.5f32], 0.59375f32, 0.0f32), ModelVertex::new([-1.5f32, 0.0f32, 1.5f32], 0.61719f32, 0.0f32), ModelVertex::new([-1.5f32, 25.769f32, 1.5f32], 0.61719f32, 0.20313f32), ModelVertex::new([-1.5f32, 25.769f32, -1.5f32], 0.59375f32, 0.20313f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.5f32, 0.0f32, -1.5f32], 0.59375f32, 0.0f32), ModelVertex::new([1.5f32, 0.0f32, -1.5f32], 0.61719f32, 0.0f32), ModelVertex::new([1.5f32, 0.0f32, 1.5f32], 0.61719f32, 0.02344f32), ModelVertex::new([-1.5f32, 0.0f32, 1.5f32], 0.59375f32, 0.02344f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.5f32, 25.769f32, -1.5f32], 0.59375f32, 0.02344f32), ModelVertex::new([-1.5f32, 25.769f32, 1.5f32], 0.59375f32, 0.0f32), ModelVertex::new([1.5f32, 25.769f32, 1.5f32], 0.61719f32, 0.0f32), ModelVertex::new([1.5f32, 25.769f32, -1.5f32], 0.61719f32, 0.02344f32)], [0.0f32, 1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.95f32, -1.95f32, -1.95f32], 0.75f32, 0.0f32), ModelVertex::new([-1.95f32, 1.95f32, -1.95f32], 0.75f32, 0.03906f32), ModelVertex::new([1.95f32, 1.95f32, -1.95f32], 0.78906f32, 0.03906f32), ModelVertex::new([1.95f32, -1.95f32, -1.95f32], 0.78906f32, 0.0f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.95f32, -1.95f32, 1.95f32], 0.75f32, 0.0f32), ModelVertex::new([1.95f32, -1.95f32, 1.95f32], 0.78906f32, 0.0f32), ModelVertex::new([1.95f32, 1.95f32, 1.95f32], 0.78906f32, 0.03906f32), ModelVertex::new([-1.95f32, 1.95f32, 1.95f32], 0.75f32, 0.03906f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([1.95f32, -1.95f32, -1.95f32], 0.75f32, 0.0f32), ModelVertex::new([1.95f32, 1.95f32, -1.95f32], 0.75f32, 0.03906f32), ModelVertex::new([1.95f32, 1.95f32, 1.95f32], 0.78906f32, 0.03906f32), ModelVertex::new([1.95f32, -1.95f32, 1.95f32], 0.78906f32, 0.0f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.95f32, -1.95f32, -1.95f32], 0.75f32, 0.0f32), ModelVertex::new([-1.95f32, -1.95f32, 1.95f32], 0.78906f32, 0.0f32), ModelVertex::new([-1.95f32, 1.95f32, 1.95f32], 0.78906f32, 0.03906f32), ModelVertex::new([-1.95f32, 1.95f32, -1.95f32], 0.75f32, 0.03906f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.95f32, -1.95f32, -1.95f32], 0.75f32, 0.0f32), ModelVertex::new([1.95f32, -1.95f32, -1.95f32], 0.78906f32, 0.0f32), ModelVertex::new([1.95f32, -1.95f32, 1.95f32], 0.78906f32, 0.03906f32), ModelVertex::new([-1.95f32, -1.95f32, 1.95f32], 0.75f32, 0.03906f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.95f32, 1.95f32, -1.95f32], 0.75f32, 0.03906f32), ModelVertex::new([-1.95f32, 1.95f32, 1.95f32], 0.75f32, 0.0f32), ModelVertex::new([1.95f32, 1.95f32, 1.95f32], 0.78906f32, 0.0f32), ModelVertex::new([1.95f32, 1.95f32, -1.95f32], 0.78906f32, 0.03906f32)], [0.0f32, 1.0f32, 0.0f32])],
        vec![("back_left_tip".to_owned(), bone_back_left_tip())],
        PartPose::offset_and_rotation(0.0f32, 25.0f32, 0.0f32, -0.27925f32, 0.0f32, 0.0f32)
    )
}

fn bone_back_left_tip() -> ModelPart {
    ModelPart::new(
        vec![ModelPolygon::new([ModelVertex::new([-1.3f32, -0.2f32, -1.3f32], 0.64063f32, 0.0625f32), ModelVertex::new([-1.3f32, 2.6f32, -1.3f32], 0.64063f32, 0.08594f32), ModelVertex::new([1.3f32, 2.6f32, -1.3f32], 0.66406f32, 0.08594f32), ModelVertex::new([1.3f32, -0.2f32, -1.3f32], 0.66406f32, 0.0625f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.3f32, -0.2f32, 1.3f32], 0.64063f32, 0.0625f32), ModelVertex::new([1.3f32, -0.2f32, 1.3f32], 0.66406f32, 0.0625f32), ModelVertex::new([1.3f32, 2.6f32, 1.3f32], 0.66406f32, 0.08594f32), ModelVertex::new([-1.3f32, 2.6f32, 1.3f32], 0.64063f32, 0.08594f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([1.3f32, -0.2f32, -1.3f32], 0.64063f32, 0.0625f32), ModelVertex::new([1.3f32, 2.6f32, -1.3f32], 0.64063f32, 0.08594f32), ModelVertex::new([1.3f32, 2.6f32, 1.3f32], 0.66406f32, 0.08594f32), ModelVertex::new([1.3f32, -0.2f32, 1.3f32], 0.66406f32, 0.0625f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.3f32, -0.2f32, -1.3f32], 0.64063f32, 0.0625f32), ModelVertex::new([-1.3f32, -0.2f32, 1.3f32], 0.66406f32, 0.0625f32), ModelVertex::new([-1.3f32, 2.6f32, 1.3f32], 0.66406f32, 0.08594f32), ModelVertex::new([-1.3f32, 2.6f32, -1.3f32], 0.64063f32, 0.08594f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.3f32, -0.2f32, -1.3f32], 0.64063f32, 0.0625f32), ModelVertex::new([1.3f32, -0.2f32, -1.3f32], 0.66406f32, 0.0625f32), ModelVertex::new([1.3f32, -0.2f32, 1.3f32], 0.66406f32, 0.08594f32), ModelVertex::new([-1.3f32, -0.2f32, 1.3f32], 0.64063f32, 0.08594f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.3f32, 2.6f32, -1.3f32], 0.64063f32, 0.08594f32), ModelVertex::new([-1.3f32, 2.6f32, 1.3f32], 0.64063f32, 0.0625f32), ModelVertex::new([1.3f32, 2.6f32, 1.3f32], 0.66406f32, 0.0625f32), ModelVertex::new([1.3f32, 2.6f32, -1.3f32], 0.66406f32, 0.08594f32)], [0.0f32, 1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.6f32, 2.4f32, -0.6f32], 0.6875f32, 0.09375f32), ModelVertex::new([-0.6f32, 5.0f32, -0.6f32], 0.6875f32, 0.11719f32), ModelVertex::new([0.6f32, 5.0f32, -0.6f32], 0.69531f32, 0.11719f32), ModelVertex::new([0.6f32, 2.4f32, -0.6f32], 0.69531f32, 0.09375f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.6f32, 2.4f32, 0.6f32], 0.6875f32, 0.09375f32), ModelVertex::new([0.6f32, 2.4f32, 0.6f32], 0.69531f32, 0.09375f32), ModelVertex::new([0.6f32, 5.0f32, 0.6f32], 0.69531f32, 0.11719f32), ModelVertex::new([-0.6f32, 5.0f32, 0.6f32], 0.6875f32, 0.11719f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([0.6f32, 2.4f32, -0.6f32], 0.6875f32, 0.09375f32), ModelVertex::new([0.6f32, 5.0f32, -0.6f32], 0.6875f32, 0.11719f32), ModelVertex::new([0.6f32, 5.0f32, 0.6f32], 0.69531f32, 0.11719f32), ModelVertex::new([0.6f32, 2.4f32, 0.6f32], 0.69531f32, 0.09375f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.6f32, 2.4f32, -0.6f32], 0.6875f32, 0.09375f32), ModelVertex::new([-0.6f32, 2.4f32, 0.6f32], 0.69531f32, 0.09375f32), ModelVertex::new([-0.6f32, 5.0f32, 0.6f32], 0.69531f32, 0.11719f32), ModelVertex::new([-0.6f32, 5.0f32, -0.6f32], 0.6875f32, 0.11719f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.6f32, 2.4f32, -0.6f32], 0.6875f32, 0.09375f32), ModelVertex::new([0.6f32, 2.4f32, -0.6f32], 0.69531f32, 0.09375f32), ModelVertex::new([0.6f32, 2.4f32, 0.6f32], 0.69531f32, 0.10156f32), ModelVertex::new([-0.6f32, 2.4f32, 0.6f32], 0.6875f32, 0.10156f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.6f32, 5.0f32, -0.6f32], 0.6875f32, 0.10156f32), ModelVertex::new([-0.6f32, 5.0f32, 0.6f32], 0.6875f32, 0.09375f32), ModelVertex::new([0.6f32, 5.0f32, 0.6f32], 0.69531f32, 0.09375f32), ModelVertex::new([0.6f32, 5.0f32, -0.6f32], 0.69531f32, 0.10156f32)], [0.0f32, 1.0f32, 0.0f32])],
        vec![],
        PartPose::offset_and_rotation(0.0f32, 25.769f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32)
    )
}

fn bone_back_right_seg1() -> ModelPart {
    ModelPart::new(
        vec![ModelPolygon::new([ModelVertex::new([-2.1f32, -2.8f32, -2.1f32], 0.5f32, 0.0f32), ModelVertex::new([-2.1f32, 18.0f32, -2.1f32], 0.5f32, 0.14063f32), ModelVertex::new([2.1f32, 18.0f32, -2.1f32], 0.53125f32, 0.14063f32), ModelVertex::new([2.1f32, -2.8f32, -2.1f32], 0.53125f32, 0.0f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.1f32, -2.8f32, 2.1f32], 0.5f32, 0.0f32), ModelVertex::new([2.1f32, -2.8f32, 2.1f32], 0.53125f32, 0.0f32), ModelVertex::new([2.1f32, 18.0f32, 2.1f32], 0.53125f32, 0.14063f32), ModelVertex::new([-2.1f32, 18.0f32, 2.1f32], 0.5f32, 0.14063f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([2.1f32, -2.8f32, -2.1f32], 0.5f32, 0.0f32), ModelVertex::new([2.1f32, 18.0f32, -2.1f32], 0.5f32, 0.14063f32), ModelVertex::new([2.1f32, 18.0f32, 2.1f32], 0.53125f32, 0.14063f32), ModelVertex::new([2.1f32, -2.8f32, 2.1f32], 0.53125f32, 0.0f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.1f32, -2.8f32, -2.1f32], 0.5f32, 0.0f32), ModelVertex::new([-2.1f32, -2.8f32, 2.1f32], 0.53125f32, 0.0f32), ModelVertex::new([-2.1f32, 18.0f32, 2.1f32], 0.53125f32, 0.14063f32), ModelVertex::new([-2.1f32, 18.0f32, -2.1f32], 0.5f32, 0.14063f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.1f32, -2.8f32, -2.1f32], 0.5f32, 0.0f32), ModelVertex::new([2.1f32, -2.8f32, -2.1f32], 0.53125f32, 0.0f32), ModelVertex::new([2.1f32, -2.8f32, 2.1f32], 0.53125f32, 0.03125f32), ModelVertex::new([-2.1f32, -2.8f32, 2.1f32], 0.5f32, 0.03125f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.1f32, 18.0f32, -2.1f32], 0.5f32, 0.03125f32), ModelVertex::new([-2.1f32, 18.0f32, 2.1f32], 0.5f32, 0.0f32), ModelVertex::new([2.1f32, 18.0f32, 2.1f32], 0.53125f32, 0.0f32), ModelVertex::new([2.1f32, 18.0f32, -2.1f32], 0.53125f32, 0.03125f32)], [0.0f32, 1.0f32, 0.0f32])],
        vec![("back_right_seg2".to_owned(), bone_back_right_seg2())],
        PartPose::offset_and_rotation(0.621f32, -0.994f32, -0.729f32, 2.02458f32, 2.9147f32, 0.0f32)
    )
}

fn bone_back_right_seg2() -> ModelPart {
    ModelPart::new(
        vec![ModelPolygon::new([ModelVertex::new([-1.85f32, 0.0f32, -1.85f32], 0.54688f32, 0.0f32), ModelVertex::new([-1.85f32, 28.0f32, -1.85f32], 0.54688f32, 0.21875f32), ModelVertex::new([1.85f32, 28.0f32, -1.85f32], 0.57813f32, 0.21875f32), ModelVertex::new([1.85f32, 0.0f32, -1.85f32], 0.57813f32, 0.0f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.85f32, 0.0f32, 1.85f32], 0.54688f32, 0.0f32), ModelVertex::new([1.85f32, 0.0f32, 1.85f32], 0.57813f32, 0.0f32), ModelVertex::new([1.85f32, 28.0f32, 1.85f32], 0.57813f32, 0.21875f32), ModelVertex::new([-1.85f32, 28.0f32, 1.85f32], 0.54688f32, 0.21875f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([1.85f32, 0.0f32, -1.85f32], 0.54688f32, 0.0f32), ModelVertex::new([1.85f32, 28.0f32, -1.85f32], 0.54688f32, 0.21875f32), ModelVertex::new([1.85f32, 28.0f32, 1.85f32], 0.57813f32, 0.21875f32), ModelVertex::new([1.85f32, 0.0f32, 1.85f32], 0.57813f32, 0.0f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.85f32, 0.0f32, -1.85f32], 0.54688f32, 0.0f32), ModelVertex::new([-1.85f32, 0.0f32, 1.85f32], 0.57813f32, 0.0f32), ModelVertex::new([-1.85f32, 28.0f32, 1.85f32], 0.57813f32, 0.21875f32), ModelVertex::new([-1.85f32, 28.0f32, -1.85f32], 0.54688f32, 0.21875f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.85f32, 0.0f32, -1.85f32], 0.54688f32, 0.0f32), ModelVertex::new([1.85f32, 0.0f32, -1.85f32], 0.57813f32, 0.0f32), ModelVertex::new([1.85f32, 0.0f32, 1.85f32], 0.57813f32, 0.03125f32), ModelVertex::new([-1.85f32, 0.0f32, 1.85f32], 0.54688f32, 0.03125f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.85f32, 28.0f32, -1.85f32], 0.54688f32, 0.03125f32), ModelVertex::new([-1.85f32, 28.0f32, 1.85f32], 0.54688f32, 0.0f32), ModelVertex::new([1.85f32, 28.0f32, 1.85f32], 0.57813f32, 0.0f32), ModelVertex::new([1.85f32, 28.0f32, -1.85f32], 0.57813f32, 0.03125f32)], [0.0f32, 1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.3f32, -2.3f32, -2.3f32], 0.75f32, 0.0f32), ModelVertex::new([-2.3f32, 2.3f32, -2.3f32], 0.75f32, 0.03906f32), ModelVertex::new([2.3f32, 2.3f32, -2.3f32], 0.78906f32, 0.03906f32), ModelVertex::new([2.3f32, -2.3f32, -2.3f32], 0.78906f32, 0.0f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.3f32, -2.3f32, 2.3f32], 0.75f32, 0.0f32), ModelVertex::new([2.3f32, -2.3f32, 2.3f32], 0.78906f32, 0.0f32), ModelVertex::new([2.3f32, 2.3f32, 2.3f32], 0.78906f32, 0.03906f32), ModelVertex::new([-2.3f32, 2.3f32, 2.3f32], 0.75f32, 0.03906f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([2.3f32, -2.3f32, -2.3f32], 0.75f32, 0.0f32), ModelVertex::new([2.3f32, 2.3f32, -2.3f32], 0.75f32, 0.03906f32), ModelVertex::new([2.3f32, 2.3f32, 2.3f32], 0.78906f32, 0.03906f32), ModelVertex::new([2.3f32, -2.3f32, 2.3f32], 0.78906f32, 0.0f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.3f32, -2.3f32, -2.3f32], 0.75f32, 0.0f32), ModelVertex::new([-2.3f32, -2.3f32, 2.3f32], 0.78906f32, 0.0f32), ModelVertex::new([-2.3f32, 2.3f32, 2.3f32], 0.78906f32, 0.03906f32), ModelVertex::new([-2.3f32, 2.3f32, -2.3f32], 0.75f32, 0.03906f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.3f32, -2.3f32, -2.3f32], 0.75f32, 0.0f32), ModelVertex::new([2.3f32, -2.3f32, -2.3f32], 0.78906f32, 0.0f32), ModelVertex::new([2.3f32, -2.3f32, 2.3f32], 0.78906f32, 0.03906f32), ModelVertex::new([-2.3f32, -2.3f32, 2.3f32], 0.75f32, 0.03906f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.3f32, 2.3f32, -2.3f32], 0.75f32, 0.03906f32), ModelVertex::new([-2.3f32, 2.3f32, 2.3f32], 0.75f32, 0.0f32), ModelVertex::new([2.3f32, 2.3f32, 2.3f32], 0.78906f32, 0.0f32), ModelVertex::new([2.3f32, 2.3f32, -2.3f32], 0.78906f32, 0.03906f32)], [0.0f32, 1.0f32, 0.0f32])],
        vec![("back_right_seg3".to_owned(), bone_back_right_seg3())],
        PartPose::offset_and_rotation(0.0f32, 18.0f32, 0.0f32, -1.3439f32, 0.0f32, 0.0f32)
    )
}

fn bone_back_right_seg3() -> ModelPart {
    ModelPart::new(
        vec![ModelPolygon::new([ModelVertex::new([-1.5f32, 0.0f32, -1.5f32], 0.59375f32, 0.0f32), ModelVertex::new([-1.5f32, 20.159f32, -1.5f32], 0.59375f32, 0.15625f32), ModelVertex::new([1.5f32, 20.159f32, -1.5f32], 0.61719f32, 0.15625f32), ModelVertex::new([1.5f32, 0.0f32, -1.5f32], 0.61719f32, 0.0f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.5f32, 0.0f32, 1.5f32], 0.59375f32, 0.0f32), ModelVertex::new([1.5f32, 0.0f32, 1.5f32], 0.61719f32, 0.0f32), ModelVertex::new([1.5f32, 20.159f32, 1.5f32], 0.61719f32, 0.15625f32), ModelVertex::new([-1.5f32, 20.159f32, 1.5f32], 0.59375f32, 0.15625f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([1.5f32, 0.0f32, -1.5f32], 0.59375f32, 0.0f32), ModelVertex::new([1.5f32, 20.159f32, -1.5f32], 0.59375f32, 0.15625f32), ModelVertex::new([1.5f32, 20.159f32, 1.5f32], 0.61719f32, 0.15625f32), ModelVertex::new([1.5f32, 0.0f32, 1.5f32], 0.61719f32, 0.0f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.5f32, 0.0f32, -1.5f32], 0.59375f32, 0.0f32), ModelVertex::new([-1.5f32, 0.0f32, 1.5f32], 0.61719f32, 0.0f32), ModelVertex::new([-1.5f32, 20.159f32, 1.5f32], 0.61719f32, 0.15625f32), ModelVertex::new([-1.5f32, 20.159f32, -1.5f32], 0.59375f32, 0.15625f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.5f32, 0.0f32, -1.5f32], 0.59375f32, 0.0f32), ModelVertex::new([1.5f32, 0.0f32, -1.5f32], 0.61719f32, 0.0f32), ModelVertex::new([1.5f32, 0.0f32, 1.5f32], 0.61719f32, 0.02344f32), ModelVertex::new([-1.5f32, 0.0f32, 1.5f32], 0.59375f32, 0.02344f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.5f32, 20.159f32, -1.5f32], 0.59375f32, 0.02344f32), ModelVertex::new([-1.5f32, 20.159f32, 1.5f32], 0.59375f32, 0.0f32), ModelVertex::new([1.5f32, 20.159f32, 1.5f32], 0.61719f32, 0.0f32), ModelVertex::new([1.5f32, 20.159f32, -1.5f32], 0.61719f32, 0.02344f32)], [0.0f32, 1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.95f32, -1.95f32, -1.95f32], 0.75f32, 0.0f32), ModelVertex::new([-1.95f32, 1.95f32, -1.95f32], 0.75f32, 0.03906f32), ModelVertex::new([1.95f32, 1.95f32, -1.95f32], 0.78906f32, 0.03906f32), ModelVertex::new([1.95f32, -1.95f32, -1.95f32], 0.78906f32, 0.0f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.95f32, -1.95f32, 1.95f32], 0.75f32, 0.0f32), ModelVertex::new([1.95f32, -1.95f32, 1.95f32], 0.78906f32, 0.0f32), ModelVertex::new([1.95f32, 1.95f32, 1.95f32], 0.78906f32, 0.03906f32), ModelVertex::new([-1.95f32, 1.95f32, 1.95f32], 0.75f32, 0.03906f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([1.95f32, -1.95f32, -1.95f32], 0.75f32, 0.0f32), ModelVertex::new([1.95f32, 1.95f32, -1.95f32], 0.75f32, 0.03906f32), ModelVertex::new([1.95f32, 1.95f32, 1.95f32], 0.78906f32, 0.03906f32), ModelVertex::new([1.95f32, -1.95f32, 1.95f32], 0.78906f32, 0.0f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.95f32, -1.95f32, -1.95f32], 0.75f32, 0.0f32), ModelVertex::new([-1.95f32, -1.95f32, 1.95f32], 0.78906f32, 0.0f32), ModelVertex::new([-1.95f32, 1.95f32, 1.95f32], 0.78906f32, 0.03906f32), ModelVertex::new([-1.95f32, 1.95f32, -1.95f32], 0.75f32, 0.03906f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.95f32, -1.95f32, -1.95f32], 0.75f32, 0.0f32), ModelVertex::new([1.95f32, -1.95f32, -1.95f32], 0.78906f32, 0.0f32), ModelVertex::new([1.95f32, -1.95f32, 1.95f32], 0.78906f32, 0.03906f32), ModelVertex::new([-1.95f32, -1.95f32, 1.95f32], 0.75f32, 0.03906f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.95f32, 1.95f32, -1.95f32], 0.75f32, 0.03906f32), ModelVertex::new([-1.95f32, 1.95f32, 1.95f32], 0.75f32, 0.0f32), ModelVertex::new([1.95f32, 1.95f32, 1.95f32], 0.78906f32, 0.0f32), ModelVertex::new([1.95f32, 1.95f32, -1.95f32], 0.78906f32, 0.03906f32)], [0.0f32, 1.0f32, 0.0f32])],
        vec![("back_right_tip".to_owned(), bone_back_right_tip())],
        PartPose::offset_and_rotation(0.0f32, 28.0f32, 0.0f32, -0.62832f32, 0.0f32, 0.0f32)
    )
}

fn bone_back_right_tip() -> ModelPart {
    ModelPart::new(
        vec![ModelPolygon::new([ModelVertex::new([-1.3f32, -0.2f32, -1.3f32], 0.64063f32, 0.0625f32), ModelVertex::new([-1.3f32, 2.6f32, -1.3f32], 0.64063f32, 0.08594f32), ModelVertex::new([1.3f32, 2.6f32, -1.3f32], 0.66406f32, 0.08594f32), ModelVertex::new([1.3f32, -0.2f32, -1.3f32], 0.66406f32, 0.0625f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.3f32, -0.2f32, 1.3f32], 0.64063f32, 0.0625f32), ModelVertex::new([1.3f32, -0.2f32, 1.3f32], 0.66406f32, 0.0625f32), ModelVertex::new([1.3f32, 2.6f32, 1.3f32], 0.66406f32, 0.08594f32), ModelVertex::new([-1.3f32, 2.6f32, 1.3f32], 0.64063f32, 0.08594f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([1.3f32, -0.2f32, -1.3f32], 0.64063f32, 0.0625f32), ModelVertex::new([1.3f32, 2.6f32, -1.3f32], 0.64063f32, 0.08594f32), ModelVertex::new([1.3f32, 2.6f32, 1.3f32], 0.66406f32, 0.08594f32), ModelVertex::new([1.3f32, -0.2f32, 1.3f32], 0.66406f32, 0.0625f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.3f32, -0.2f32, -1.3f32], 0.64063f32, 0.0625f32), ModelVertex::new([-1.3f32, -0.2f32, 1.3f32], 0.66406f32, 0.0625f32), ModelVertex::new([-1.3f32, 2.6f32, 1.3f32], 0.66406f32, 0.08594f32), ModelVertex::new([-1.3f32, 2.6f32, -1.3f32], 0.64063f32, 0.08594f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.3f32, -0.2f32, -1.3f32], 0.64063f32, 0.0625f32), ModelVertex::new([1.3f32, -0.2f32, -1.3f32], 0.66406f32, 0.0625f32), ModelVertex::new([1.3f32, -0.2f32, 1.3f32], 0.66406f32, 0.08594f32), ModelVertex::new([-1.3f32, -0.2f32, 1.3f32], 0.64063f32, 0.08594f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.3f32, 2.6f32, -1.3f32], 0.64063f32, 0.08594f32), ModelVertex::new([-1.3f32, 2.6f32, 1.3f32], 0.64063f32, 0.0625f32), ModelVertex::new([1.3f32, 2.6f32, 1.3f32], 0.66406f32, 0.0625f32), ModelVertex::new([1.3f32, 2.6f32, -1.3f32], 0.66406f32, 0.08594f32)], [0.0f32, 1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.6f32, 2.4f32, -0.6f32], 0.6875f32, 0.09375f32), ModelVertex::new([-0.6f32, 5.0f32, -0.6f32], 0.6875f32, 0.11719f32), ModelVertex::new([0.6f32, 5.0f32, -0.6f32], 0.69531f32, 0.11719f32), ModelVertex::new([0.6f32, 2.4f32, -0.6f32], 0.69531f32, 0.09375f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.6f32, 2.4f32, 0.6f32], 0.6875f32, 0.09375f32), ModelVertex::new([0.6f32, 2.4f32, 0.6f32], 0.69531f32, 0.09375f32), ModelVertex::new([0.6f32, 5.0f32, 0.6f32], 0.69531f32, 0.11719f32), ModelVertex::new([-0.6f32, 5.0f32, 0.6f32], 0.6875f32, 0.11719f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([0.6f32, 2.4f32, -0.6f32], 0.6875f32, 0.09375f32), ModelVertex::new([0.6f32, 5.0f32, -0.6f32], 0.6875f32, 0.11719f32), ModelVertex::new([0.6f32, 5.0f32, 0.6f32], 0.69531f32, 0.11719f32), ModelVertex::new([0.6f32, 2.4f32, 0.6f32], 0.69531f32, 0.09375f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.6f32, 2.4f32, -0.6f32], 0.6875f32, 0.09375f32), ModelVertex::new([-0.6f32, 2.4f32, 0.6f32], 0.69531f32, 0.09375f32), ModelVertex::new([-0.6f32, 5.0f32, 0.6f32], 0.69531f32, 0.11719f32), ModelVertex::new([-0.6f32, 5.0f32, -0.6f32], 0.6875f32, 0.11719f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.6f32, 2.4f32, -0.6f32], 0.6875f32, 0.09375f32), ModelVertex::new([0.6f32, 2.4f32, -0.6f32], 0.69531f32, 0.09375f32), ModelVertex::new([0.6f32, 2.4f32, 0.6f32], 0.69531f32, 0.10156f32), ModelVertex::new([-0.6f32, 2.4f32, 0.6f32], 0.6875f32, 0.10156f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.6f32, 5.0f32, -0.6f32], 0.6875f32, 0.10156f32), ModelVertex::new([-0.6f32, 5.0f32, 0.6f32], 0.6875f32, 0.09375f32), ModelVertex::new([0.6f32, 5.0f32, 0.6f32], 0.69531f32, 0.09375f32), ModelVertex::new([0.6f32, 5.0f32, -0.6f32], 0.69531f32, 0.10156f32)], [0.0f32, 1.0f32, 0.0f32])],
        vec![],
        PartPose::offset_and_rotation(0.0f32, 20.159f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32)
    )
}

fn bone_body() -> ModelPart {
    ModelPart::new(
        vec![ModelPolygon::new([ModelVertex::new([-4.0f32, 0.0f32, -2.0f32], 0.15625f32, 0.15625f32), ModelVertex::new([-4.0f32, 12.0f32, -2.0f32], 0.15625f32, 0.25f32), ModelVertex::new([4.0f32, 12.0f32, -2.0f32], 0.21875f32, 0.25f32), ModelVertex::new([4.0f32, 0.0f32, -2.0f32], 0.21875f32, 0.15625f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-4.0f32, 0.0f32, 2.0f32], 0.25f32, 0.15625f32), ModelVertex::new([4.0f32, 0.0f32, 2.0f32], 0.3125f32, 0.15625f32), ModelVertex::new([4.0f32, 12.0f32, 2.0f32], 0.3125f32, 0.25f32), ModelVertex::new([-4.0f32, 12.0f32, 2.0f32], 0.25f32, 0.25f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([4.0f32, 0.0f32, -2.0f32], 0.125f32, 0.15625f32), ModelVertex::new([4.0f32, 12.0f32, -2.0f32], 0.125f32, 0.25f32), ModelVertex::new([4.0f32, 12.0f32, 2.0f32], 0.15625f32, 0.25f32), ModelVertex::new([4.0f32, 0.0f32, 2.0f32], 0.15625f32, 0.15625f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-4.0f32, 0.0f32, -2.0f32], 0.21875f32, 0.15625f32), ModelVertex::new([-4.0f32, 0.0f32, 2.0f32], 0.25f32, 0.15625f32), ModelVertex::new([-4.0f32, 12.0f32, 2.0f32], 0.25f32, 0.25f32), ModelVertex::new([-4.0f32, 12.0f32, -2.0f32], 0.21875f32, 0.25f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-4.0f32, 0.0f32, -2.0f32], 0.15625f32, 0.125f32), ModelVertex::new([4.0f32, 0.0f32, -2.0f32], 0.21875f32, 0.125f32), ModelVertex::new([4.0f32, 0.0f32, 2.0f32], 0.21875f32, 0.15625f32), ModelVertex::new([-4.0f32, 0.0f32, 2.0f32], 0.15625f32, 0.15625f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-4.0f32, 12.0f32, -2.0f32], 0.21875f32, 0.15625f32), ModelVertex::new([-4.0f32, 12.0f32, 2.0f32], 0.21875f32, 0.125f32), ModelVertex::new([4.0f32, 12.0f32, 2.0f32], 0.28125f32, 0.125f32), ModelVertex::new([4.0f32, 12.0f32, -2.0f32], 0.28125f32, 0.15625f32)], [0.0f32, 1.0f32, 0.0f32])],
        vec![("right_arm".to_owned(), bone_right_arm()),
        ("left_arm".to_owned(), bone_left_arm()),
        ("right_leg".to_owned(), bone_right_leg()),
        ("left_leg".to_owned(), bone_left_leg())],
        PartPose::offset_and_rotation(-0.653f32, 3.702f32, 1.368f32, -0.15708f32, 0.0f32, -0.08727f32)
    )
}

fn bone_right_arm() -> ModelPart {
    ModelPart::new(
        vec![ModelPolygon::new([ModelVertex::new([-3.0f32, -2.0f32, -2.0f32], 0.34375f32, 0.15625f32), ModelVertex::new([-3.0f32, 4.0f32, -2.0f32], 0.34375f32, 0.20313f32), ModelVertex::new([1.0f32, 4.0f32, -2.0f32], 0.375f32, 0.20313f32), ModelVertex::new([1.0f32, -2.0f32, -2.0f32], 0.375f32, 0.15625f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-3.0f32, -2.0f32, 2.0f32], 0.40625f32, 0.15625f32), ModelVertex::new([1.0f32, -2.0f32, 2.0f32], 0.4375f32, 0.15625f32), ModelVertex::new([1.0f32, 4.0f32, 2.0f32], 0.4375f32, 0.20313f32), ModelVertex::new([-3.0f32, 4.0f32, 2.0f32], 0.40625f32, 0.20313f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([1.0f32, -2.0f32, -2.0f32], 0.3125f32, 0.15625f32), ModelVertex::new([1.0f32, 4.0f32, -2.0f32], 0.3125f32, 0.20313f32), ModelVertex::new([1.0f32, 4.0f32, 2.0f32], 0.34375f32, 0.20313f32), ModelVertex::new([1.0f32, -2.0f32, 2.0f32], 0.34375f32, 0.15625f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-3.0f32, -2.0f32, -2.0f32], 0.375f32, 0.15625f32), ModelVertex::new([-3.0f32, -2.0f32, 2.0f32], 0.40625f32, 0.15625f32), ModelVertex::new([-3.0f32, 4.0f32, 2.0f32], 0.40625f32, 0.20313f32), ModelVertex::new([-3.0f32, 4.0f32, -2.0f32], 0.375f32, 0.20313f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-3.0f32, -2.0f32, -2.0f32], 0.34375f32, 0.125f32), ModelVertex::new([1.0f32, -2.0f32, -2.0f32], 0.375f32, 0.125f32), ModelVertex::new([1.0f32, -2.0f32, 2.0f32], 0.375f32, 0.15625f32), ModelVertex::new([-3.0f32, -2.0f32, 2.0f32], 0.34375f32, 0.15625f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-3.0f32, 4.0f32, -2.0f32], 0.34375f32, 0.19922f32), ModelVertex::new([-3.0f32, 4.0f32, 2.0f32], 0.34375f32, 0.20313f32), ModelVertex::new([1.0f32, 4.0f32, 2.0f32], 0.375f32, 0.20313f32), ModelVertex::new([1.0f32, 4.0f32, -2.0f32], 0.375f32, 0.19922f32)], [0.0f32, 1.0f32, 0.0f32])],
        vec![("right_forearm".to_owned(), bone_right_forearm())],
        PartPose::offset_and_rotation(-5.0f32, 2.0f32, 0.0f32, 0.19199f32, 0.0f32, 0.0f32)
    )
}

fn bone_right_forearm() -> ModelPart {
    ModelPart::new(
        vec![ModelPolygon::new([ModelVertex::new([-2.0f32, 0.0f32, -2.0f32], 0.34375f32, 0.20313f32), ModelVertex::new([-2.0f32, 6.0f32, -2.0f32], 0.34375f32, 0.25f32), ModelVertex::new([2.0f32, 6.0f32, -2.0f32], 0.375f32, 0.25f32), ModelVertex::new([2.0f32, 0.0f32, -2.0f32], 0.375f32, 0.20313f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.0f32, 0.0f32, 2.0f32], 0.40625f32, 0.20313f32), ModelVertex::new([2.0f32, 0.0f32, 2.0f32], 0.4375f32, 0.20313f32), ModelVertex::new([2.0f32, 6.0f32, 2.0f32], 0.4375f32, 0.25f32), ModelVertex::new([-2.0f32, 6.0f32, 2.0f32], 0.40625f32, 0.25f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([2.0f32, 0.0f32, -2.0f32], 0.3125f32, 0.20313f32), ModelVertex::new([2.0f32, 6.0f32, -2.0f32], 0.3125f32, 0.25f32), ModelVertex::new([2.0f32, 6.0f32, 2.0f32], 0.34375f32, 0.25f32), ModelVertex::new([2.0f32, 0.0f32, 2.0f32], 0.34375f32, 0.20313f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.0f32, 0.0f32, -2.0f32], 0.375f32, 0.20313f32), ModelVertex::new([-2.0f32, 0.0f32, 2.0f32], 0.40625f32, 0.20313f32), ModelVertex::new([-2.0f32, 6.0f32, 2.0f32], 0.40625f32, 0.25f32), ModelVertex::new([-2.0f32, 6.0f32, -2.0f32], 0.375f32, 0.25f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.0f32, 0.0f32, -2.0f32], 0.34375f32, 0.19922f32), ModelVertex::new([2.0f32, 0.0f32, -2.0f32], 0.375f32, 0.19922f32), ModelVertex::new([2.0f32, 0.0f32, 2.0f32], 0.375f32, 0.20313f32), ModelVertex::new([-2.0f32, 0.0f32, 2.0f32], 0.34375f32, 0.20313f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.0f32, 6.0f32, -2.0f32], 0.375f32, 0.15625f32), ModelVertex::new([-2.0f32, 6.0f32, 2.0f32], 0.375f32, 0.125f32), ModelVertex::new([2.0f32, 6.0f32, 2.0f32], 0.40625f32, 0.125f32), ModelVertex::new([2.0f32, 6.0f32, -2.0f32], 0.40625f32, 0.15625f32)], [0.0f32, 1.0f32, 0.0f32])],
        vec![],
        PartPose::offset_and_rotation(-1.0f32, 4.0f32, 0.0f32, 0.22689f32, 0.0f32, 0.0f32)
    )
}

fn bone_left_arm() -> ModelPart {
    ModelPart::new(
        vec![ModelPolygon::new([ModelVertex::new([-1.0f32, -2.0f32, -2.0f32], 0.28125f32, 0.40625f32), ModelVertex::new([-1.0f32, 4.0f32, -2.0f32], 0.28125f32, 0.45313f32), ModelVertex::new([3.0f32, 4.0f32, -2.0f32], 0.3125f32, 0.45313f32), ModelVertex::new([3.0f32, -2.0f32, -2.0f32], 0.3125f32, 0.40625f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.0f32, -2.0f32, 2.0f32], 0.34375f32, 0.40625f32), ModelVertex::new([3.0f32, -2.0f32, 2.0f32], 0.375f32, 0.40625f32), ModelVertex::new([3.0f32, 4.0f32, 2.0f32], 0.375f32, 0.45313f32), ModelVertex::new([-1.0f32, 4.0f32, 2.0f32], 0.34375f32, 0.45313f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([3.0f32, -2.0f32, -2.0f32], 0.25f32, 0.40625f32), ModelVertex::new([3.0f32, 4.0f32, -2.0f32], 0.25f32, 0.45313f32), ModelVertex::new([3.0f32, 4.0f32, 2.0f32], 0.28125f32, 0.45313f32), ModelVertex::new([3.0f32, -2.0f32, 2.0f32], 0.28125f32, 0.40625f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.0f32, -2.0f32, -2.0f32], 0.3125f32, 0.40625f32), ModelVertex::new([-1.0f32, -2.0f32, 2.0f32], 0.34375f32, 0.40625f32), ModelVertex::new([-1.0f32, 4.0f32, 2.0f32], 0.34375f32, 0.45313f32), ModelVertex::new([-1.0f32, 4.0f32, -2.0f32], 0.3125f32, 0.45313f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.0f32, -2.0f32, -2.0f32], 0.28125f32, 0.375f32), ModelVertex::new([3.0f32, -2.0f32, -2.0f32], 0.3125f32, 0.375f32), ModelVertex::new([3.0f32, -2.0f32, 2.0f32], 0.3125f32, 0.40625f32), ModelVertex::new([-1.0f32, -2.0f32, 2.0f32], 0.28125f32, 0.40625f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.0f32, 4.0f32, -2.0f32], 0.28125f32, 0.44922f32), ModelVertex::new([-1.0f32, 4.0f32, 2.0f32], 0.28125f32, 0.45313f32), ModelVertex::new([3.0f32, 4.0f32, 2.0f32], 0.3125f32, 0.45313f32), ModelVertex::new([3.0f32, 4.0f32, -2.0f32], 0.3125f32, 0.44922f32)], [0.0f32, 1.0f32, 0.0f32])],
        vec![("left_forearm".to_owned(), bone_left_forearm())],
        PartPose::offset_and_rotation(5.0f32, 2.0f32, 0.0f32, 0.13963f32, 0.0f32, 0.12217f32)
    )
}

fn bone_left_forearm() -> ModelPart {
    ModelPart::new(
        vec![ModelPolygon::new([ModelVertex::new([-2.0f32, 0.0f32, -2.0f32], 0.28125f32, 0.45313f32), ModelVertex::new([-2.0f32, 6.0f32, -2.0f32], 0.28125f32, 0.5f32), ModelVertex::new([2.0f32, 6.0f32, -2.0f32], 0.3125f32, 0.5f32), ModelVertex::new([2.0f32, 0.0f32, -2.0f32], 0.3125f32, 0.45313f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.0f32, 0.0f32, 2.0f32], 0.34375f32, 0.45313f32), ModelVertex::new([2.0f32, 0.0f32, 2.0f32], 0.375f32, 0.45313f32), ModelVertex::new([2.0f32, 6.0f32, 2.0f32], 0.375f32, 0.5f32), ModelVertex::new([-2.0f32, 6.0f32, 2.0f32], 0.34375f32, 0.5f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([2.0f32, 0.0f32, -2.0f32], 0.25f32, 0.45313f32), ModelVertex::new([2.0f32, 6.0f32, -2.0f32], 0.25f32, 0.5f32), ModelVertex::new([2.0f32, 6.0f32, 2.0f32], 0.28125f32, 0.5f32), ModelVertex::new([2.0f32, 0.0f32, 2.0f32], 0.28125f32, 0.45313f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.0f32, 0.0f32, -2.0f32], 0.3125f32, 0.45313f32), ModelVertex::new([-2.0f32, 0.0f32, 2.0f32], 0.34375f32, 0.45313f32), ModelVertex::new([-2.0f32, 6.0f32, 2.0f32], 0.34375f32, 0.5f32), ModelVertex::new([-2.0f32, 6.0f32, -2.0f32], 0.3125f32, 0.5f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.0f32, 0.0f32, -2.0f32], 0.28125f32, 0.44922f32), ModelVertex::new([2.0f32, 0.0f32, -2.0f32], 0.3125f32, 0.44922f32), ModelVertex::new([2.0f32, 0.0f32, 2.0f32], 0.3125f32, 0.45313f32), ModelVertex::new([-2.0f32, 0.0f32, 2.0f32], 0.28125f32, 0.45313f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.0f32, 6.0f32, -2.0f32], 0.3125f32, 0.40625f32), ModelVertex::new([-2.0f32, 6.0f32, 2.0f32], 0.3125f32, 0.375f32), ModelVertex::new([2.0f32, 6.0f32, 2.0f32], 0.34375f32, 0.375f32), ModelVertex::new([2.0f32, 6.0f32, -2.0f32], 0.34375f32, 0.40625f32)], [0.0f32, 1.0f32, 0.0f32])],
        vec![],
        PartPose::offset_and_rotation(1.0f32, 4.0f32, 0.0f32, 0.12217f32, 0.0f32, 0.0f32)
    )
}

fn bone_right_leg() -> ModelPart {
    ModelPart::new(
        vec![ModelPolygon::new([ModelVertex::new([-2.0f32, 0.0f32, -2.0f32], 0.03125f32, 0.15625f32), ModelVertex::new([-2.0f32, 6.0f32, -2.0f32], 0.03125f32, 0.20313f32), ModelVertex::new([2.0f32, 6.0f32, -2.0f32], 0.0625f32, 0.20313f32), ModelVertex::new([2.0f32, 0.0f32, -2.0f32], 0.0625f32, 0.15625f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.0f32, 0.0f32, 2.0f32], 0.09375f32, 0.15625f32), ModelVertex::new([2.0f32, 0.0f32, 2.0f32], 0.125f32, 0.15625f32), ModelVertex::new([2.0f32, 6.0f32, 2.0f32], 0.125f32, 0.20313f32), ModelVertex::new([-2.0f32, 6.0f32, 2.0f32], 0.09375f32, 0.20313f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([2.0f32, 0.0f32, -2.0f32], 0.0f32, 0.15625f32), ModelVertex::new([2.0f32, 6.0f32, -2.0f32], 0.0f32, 0.20313f32), ModelVertex::new([2.0f32, 6.0f32, 2.0f32], 0.03125f32, 0.20313f32), ModelVertex::new([2.0f32, 0.0f32, 2.0f32], 0.03125f32, 0.15625f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.0f32, 0.0f32, -2.0f32], 0.0625f32, 0.15625f32), ModelVertex::new([-2.0f32, 0.0f32, 2.0f32], 0.09375f32, 0.15625f32), ModelVertex::new([-2.0f32, 6.0f32, 2.0f32], 0.09375f32, 0.20313f32), ModelVertex::new([-2.0f32, 6.0f32, -2.0f32], 0.0625f32, 0.20313f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.0f32, 0.0f32, -2.0f32], 0.03125f32, 0.125f32), ModelVertex::new([2.0f32, 0.0f32, -2.0f32], 0.0625f32, 0.125f32), ModelVertex::new([2.0f32, 0.0f32, 2.0f32], 0.0625f32, 0.15625f32), ModelVertex::new([-2.0f32, 0.0f32, 2.0f32], 0.03125f32, 0.15625f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.0f32, 6.0f32, -2.0f32], 0.03125f32, 0.19922f32), ModelVertex::new([-2.0f32, 6.0f32, 2.0f32], 0.03125f32, 0.20313f32), ModelVertex::new([2.0f32, 6.0f32, 2.0f32], 0.0625f32, 0.20313f32), ModelVertex::new([2.0f32, 6.0f32, -2.0f32], 0.0625f32, 0.19922f32)], [0.0f32, 1.0f32, 0.0f32])],
        vec![("right_shin".to_owned(), bone_right_shin())],
        PartPose::offset_and_rotation(-2.0f32, 12.0f32, 0.0f32, 0.2618f32, 0.0f32, 0.03491f32)
    )
}

fn bone_right_shin() -> ModelPart {
    ModelPart::new(
        vec![ModelPolygon::new([ModelVertex::new([-2.0f32, 0.0f32, -2.0f32], 0.03125f32, 0.20313f32), ModelVertex::new([-2.0f32, 6.0f32, -2.0f32], 0.03125f32, 0.25f32), ModelVertex::new([2.0f32, 6.0f32, -2.0f32], 0.0625f32, 0.25f32), ModelVertex::new([2.0f32, 0.0f32, -2.0f32], 0.0625f32, 0.20313f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.0f32, 0.0f32, 2.0f32], 0.09375f32, 0.20313f32), ModelVertex::new([2.0f32, 0.0f32, 2.0f32], 0.125f32, 0.20313f32), ModelVertex::new([2.0f32, 6.0f32, 2.0f32], 0.125f32, 0.25f32), ModelVertex::new([-2.0f32, 6.0f32, 2.0f32], 0.09375f32, 0.25f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([2.0f32, 0.0f32, -2.0f32], 0.0f32, 0.20313f32), ModelVertex::new([2.0f32, 6.0f32, -2.0f32], 0.0f32, 0.25f32), ModelVertex::new([2.0f32, 6.0f32, 2.0f32], 0.03125f32, 0.25f32), ModelVertex::new([2.0f32, 0.0f32, 2.0f32], 0.03125f32, 0.20313f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.0f32, 0.0f32, -2.0f32], 0.0625f32, 0.20313f32), ModelVertex::new([-2.0f32, 0.0f32, 2.0f32], 0.09375f32, 0.20313f32), ModelVertex::new([-2.0f32, 6.0f32, 2.0f32], 0.09375f32, 0.25f32), ModelVertex::new([-2.0f32, 6.0f32, -2.0f32], 0.0625f32, 0.25f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.0f32, 0.0f32, -2.0f32], 0.03125f32, 0.19922f32), ModelVertex::new([2.0f32, 0.0f32, -2.0f32], 0.0625f32, 0.19922f32), ModelVertex::new([2.0f32, 0.0f32, 2.0f32], 0.0625f32, 0.20313f32), ModelVertex::new([-2.0f32, 0.0f32, 2.0f32], 0.03125f32, 0.20313f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.0f32, 6.0f32, -2.0f32], 0.0625f32, 0.15625f32), ModelVertex::new([-2.0f32, 6.0f32, 2.0f32], 0.0625f32, 0.125f32), ModelVertex::new([2.0f32, 6.0f32, 2.0f32], 0.09375f32, 0.125f32), ModelVertex::new([2.0f32, 6.0f32, -2.0f32], 0.09375f32, 0.15625f32)], [0.0f32, 1.0f32, 0.0f32])],
        vec![],
        PartPose::offset_and_rotation(0.0f32, 6.0f32, 0.0f32, -0.47124f32, 0.0f32, 0.0f32)
    )
}

fn bone_left_leg() -> ModelPart {
    ModelPart::new(
        vec![ModelPolygon::new([ModelVertex::new([-2.0f32, 0.0f32, -2.0f32], 0.15625f32, 0.40625f32), ModelVertex::new([-2.0f32, 6.0f32, -2.0f32], 0.15625f32, 0.45313f32), ModelVertex::new([2.0f32, 6.0f32, -2.0f32], 0.1875f32, 0.45313f32), ModelVertex::new([2.0f32, 0.0f32, -2.0f32], 0.1875f32, 0.40625f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.0f32, 0.0f32, 2.0f32], 0.21875f32, 0.40625f32), ModelVertex::new([2.0f32, 0.0f32, 2.0f32], 0.25f32, 0.40625f32), ModelVertex::new([2.0f32, 6.0f32, 2.0f32], 0.25f32, 0.45313f32), ModelVertex::new([-2.0f32, 6.0f32, 2.0f32], 0.21875f32, 0.45313f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([2.0f32, 0.0f32, -2.0f32], 0.125f32, 0.40625f32), ModelVertex::new([2.0f32, 6.0f32, -2.0f32], 0.125f32, 0.45313f32), ModelVertex::new([2.0f32, 6.0f32, 2.0f32], 0.15625f32, 0.45313f32), ModelVertex::new([2.0f32, 0.0f32, 2.0f32], 0.15625f32, 0.40625f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.0f32, 0.0f32, -2.0f32], 0.1875f32, 0.40625f32), ModelVertex::new([-2.0f32, 0.0f32, 2.0f32], 0.21875f32, 0.40625f32), ModelVertex::new([-2.0f32, 6.0f32, 2.0f32], 0.21875f32, 0.45313f32), ModelVertex::new([-2.0f32, 6.0f32, -2.0f32], 0.1875f32, 0.45313f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.0f32, 0.0f32, -2.0f32], 0.15625f32, 0.375f32), ModelVertex::new([2.0f32, 0.0f32, -2.0f32], 0.1875f32, 0.375f32), ModelVertex::new([2.0f32, 0.0f32, 2.0f32], 0.1875f32, 0.40625f32), ModelVertex::new([-2.0f32, 0.0f32, 2.0f32], 0.15625f32, 0.40625f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.0f32, 6.0f32, -2.0f32], 0.15625f32, 0.44922f32), ModelVertex::new([-2.0f32, 6.0f32, 2.0f32], 0.15625f32, 0.45313f32), ModelVertex::new([2.0f32, 6.0f32, 2.0f32], 0.1875f32, 0.45313f32), ModelVertex::new([2.0f32, 6.0f32, -2.0f32], 0.1875f32, 0.44922f32)], [0.0f32, 1.0f32, 0.0f32])],
        vec![("left_shin".to_owned(), bone_left_shin())],
        PartPose::offset_and_rotation(2.0f32, 12.0f32, 0.0f32, 0.12217f32, 0.0f32, 0.08727f32)
    )
}

fn bone_left_shin() -> ModelPart {
    ModelPart::new(
        vec![ModelPolygon::new([ModelVertex::new([-2.0f32, 0.0f32, -2.0f32], 0.15625f32, 0.45313f32), ModelVertex::new([-2.0f32, 6.0f32, -2.0f32], 0.15625f32, 0.5f32), ModelVertex::new([2.0f32, 6.0f32, -2.0f32], 0.1875f32, 0.5f32), ModelVertex::new([2.0f32, 0.0f32, -2.0f32], 0.1875f32, 0.45313f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.0f32, 0.0f32, 2.0f32], 0.21875f32, 0.45313f32), ModelVertex::new([2.0f32, 0.0f32, 2.0f32], 0.25f32, 0.45313f32), ModelVertex::new([2.0f32, 6.0f32, 2.0f32], 0.25f32, 0.5f32), ModelVertex::new([-2.0f32, 6.0f32, 2.0f32], 0.21875f32, 0.5f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([2.0f32, 0.0f32, -2.0f32], 0.125f32, 0.45313f32), ModelVertex::new([2.0f32, 6.0f32, -2.0f32], 0.125f32, 0.5f32), ModelVertex::new([2.0f32, 6.0f32, 2.0f32], 0.15625f32, 0.5f32), ModelVertex::new([2.0f32, 0.0f32, 2.0f32], 0.15625f32, 0.45313f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.0f32, 0.0f32, -2.0f32], 0.1875f32, 0.45313f32), ModelVertex::new([-2.0f32, 0.0f32, 2.0f32], 0.21875f32, 0.45313f32), ModelVertex::new([-2.0f32, 6.0f32, 2.0f32], 0.21875f32, 0.5f32), ModelVertex::new([-2.0f32, 6.0f32, -2.0f32], 0.1875f32, 0.5f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.0f32, 0.0f32, -2.0f32], 0.15625f32, 0.44922f32), ModelVertex::new([2.0f32, 0.0f32, -2.0f32], 0.1875f32, 0.44922f32), ModelVertex::new([2.0f32, 0.0f32, 2.0f32], 0.1875f32, 0.45313f32), ModelVertex::new([-2.0f32, 0.0f32, 2.0f32], 0.15625f32, 0.45313f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.0f32, 6.0f32, -2.0f32], 0.1875f32, 0.40625f32), ModelVertex::new([-2.0f32, 6.0f32, 2.0f32], 0.1875f32, 0.375f32), ModelVertex::new([2.0f32, 6.0f32, 2.0f32], 0.21875f32, 0.375f32), ModelVertex::new([2.0f32, 6.0f32, -2.0f32], 0.21875f32, 0.40625f32)], [0.0f32, 1.0f32, 0.0f32])],
        vec![],
        PartPose::offset_and_rotation(0.0f32, 6.0f32, 0.0f32, -0.22689f32, 0.0f32, 0.0f32)
    )
}

fn bone_spine_1() -> ModelPart {
    ModelPart::new(
        vec![ModelPolygon::new([ModelVertex::new([-1.3f32, 0.1f32, -1.1f32], 0.0f32, 0.78125f32), ModelVertex::new([-1.3f32, 1.9f32, -1.1f32], 0.0f32, 0.84375f32), ModelVertex::new([1.3f32, 1.9f32, -1.1f32], 0.0625f32, 0.84375f32), ModelVertex::new([1.3f32, 0.1f32, -1.1f32], 0.0625f32, 0.78125f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.3f32, 0.1f32, 1.1f32], 0.0f32, 0.78125f32), ModelVertex::new([1.3f32, 0.1f32, 1.1f32], 0.0625f32, 0.78125f32), ModelVertex::new([1.3f32, 1.9f32, 1.1f32], 0.0625f32, 0.84375f32), ModelVertex::new([-1.3f32, 1.9f32, 1.1f32], 0.0f32, 0.84375f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([1.3f32, 0.1f32, -1.1f32], 0.0f32, 0.78125f32), ModelVertex::new([1.3f32, 1.9f32, -1.1f32], 0.0f32, 0.84375f32), ModelVertex::new([1.3f32, 1.9f32, 1.1f32], 0.0625f32, 0.84375f32), ModelVertex::new([1.3f32, 0.1f32, 1.1f32], 0.0625f32, 0.78125f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.3f32, 0.1f32, -1.1f32], 0.0f32, 0.78125f32), ModelVertex::new([-1.3f32, 0.1f32, 1.1f32], 0.0625f32, 0.78125f32), ModelVertex::new([-1.3f32, 1.9f32, 1.1f32], 0.0625f32, 0.84375f32), ModelVertex::new([-1.3f32, 1.9f32, -1.1f32], 0.0f32, 0.84375f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.3f32, 0.1f32, -1.1f32], 0.0f32, 0.78125f32), ModelVertex::new([1.3f32, 0.1f32, -1.1f32], 0.0625f32, 0.78125f32), ModelVertex::new([1.3f32, 0.1f32, 1.1f32], 0.0625f32, 0.84375f32), ModelVertex::new([-1.3f32, 0.1f32, 1.1f32], 0.0f32, 0.84375f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.3f32, 1.9f32, -1.1f32], 0.0625f32, 0.84375f32), ModelVertex::new([-1.3f32, 1.9f32, 1.1f32], 0.0625f32, 0.78125f32), ModelVertex::new([1.3f32, 1.9f32, 1.1f32], 0.0f32, 0.78125f32), ModelVertex::new([1.3f32, 1.9f32, -1.1f32], 0.0f32, 0.84375f32)], [0.0f32, 1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.8f32, 1.8f32, -0.7f32], 0.0625f32, 0.78125f32), ModelVertex::new([-0.8f32, 2.9f32, -0.7f32], 0.0625f32, 0.84375f32), ModelVertex::new([0.8f32, 2.9f32, -0.7f32], 0.125f32, 0.84375f32), ModelVertex::new([0.8f32, 1.8f32, -0.7f32], 0.125f32, 0.78125f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.8f32, 1.8f32, 0.7f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.8f32, 1.8f32, 0.7f32], 0.125f32, 0.78125f32), ModelVertex::new([0.8f32, 2.9f32, 0.7f32], 0.125f32, 0.84375f32), ModelVertex::new([-0.8f32, 2.9f32, 0.7f32], 0.0625f32, 0.84375f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([0.8f32, 1.8f32, -0.7f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.8f32, 2.9f32, -0.7f32], 0.0625f32, 0.84375f32), ModelVertex::new([0.8f32, 2.9f32, 0.7f32], 0.125f32, 0.84375f32), ModelVertex::new([0.8f32, 1.8f32, 0.7f32], 0.125f32, 0.78125f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.8f32, 1.8f32, -0.7f32], 0.0625f32, 0.78125f32), ModelVertex::new([-0.8f32, 1.8f32, 0.7f32], 0.125f32, 0.78125f32), ModelVertex::new([-0.8f32, 2.9f32, 0.7f32], 0.125f32, 0.84375f32), ModelVertex::new([-0.8f32, 2.9f32, -0.7f32], 0.0625f32, 0.84375f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.8f32, 1.8f32, -0.7f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.8f32, 1.8f32, -0.7f32], 0.125f32, 0.78125f32), ModelVertex::new([0.8f32, 1.8f32, 0.7f32], 0.125f32, 0.84375f32), ModelVertex::new([-0.8f32, 1.8f32, 0.7f32], 0.0625f32, 0.84375f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.8f32, 2.9f32, -0.7f32], 0.125f32, 0.84375f32), ModelVertex::new([-0.8f32, 2.9f32, 0.7f32], 0.125f32, 0.78125f32), ModelVertex::new([0.8f32, 2.9f32, 0.7f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.8f32, 2.9f32, -0.7f32], 0.0625f32, 0.84375f32)], [0.0f32, 1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.45f32, 0.7f32, 1.0f32], 0.0f32, 0.78125f32), ModelVertex::new([-0.45f32, 1.7f32, 1.0f32], 0.0f32, 0.84375f32), ModelVertex::new([0.45f32, 1.7f32, 1.0f32], 0.0625f32, 0.84375f32), ModelVertex::new([0.45f32, 0.7f32, 1.0f32], 0.0625f32, 0.78125f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.45f32, 0.7f32, 2.4f32], 0.0f32, 0.78125f32), ModelVertex::new([0.45f32, 0.7f32, 2.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.45f32, 1.7f32, 2.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([-0.45f32, 1.7f32, 2.4f32], 0.0f32, 0.84375f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([0.45f32, 0.7f32, 1.0f32], 0.0f32, 0.78125f32), ModelVertex::new([0.45f32, 1.7f32, 1.0f32], 0.0f32, 0.84375f32), ModelVertex::new([0.45f32, 1.7f32, 2.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([0.45f32, 0.7f32, 2.4f32], 0.0625f32, 0.78125f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.45f32, 0.7f32, 1.0f32], 0.0f32, 0.78125f32), ModelVertex::new([-0.45f32, 0.7f32, 2.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([-0.45f32, 1.7f32, 2.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([-0.45f32, 1.7f32, 1.0f32], 0.0f32, 0.84375f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.45f32, 0.7f32, 1.0f32], 0.0f32, 0.78125f32), ModelVertex::new([0.45f32, 0.7f32, 1.0f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.45f32, 0.7f32, 2.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([-0.45f32, 0.7f32, 2.4f32], 0.0f32, 0.84375f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.45f32, 1.7f32, 1.0f32], 0.0625f32, 0.84375f32), ModelVertex::new([-0.45f32, 1.7f32, 2.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.45f32, 1.7f32, 2.4f32], 0.0f32, 0.78125f32), ModelVertex::new([0.45f32, 1.7f32, 1.0f32], 0.0f32, 0.84375f32)], [0.0f32, 1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([1.2f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([1.2f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32), ModelVertex::new([2.3f32, 1.4f32, -0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([2.3f32, 0.6f32, -0.4f32], 0.0625f32, 0.78125f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([1.2f32, 0.6f32, 0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([2.3f32, 0.6f32, 0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([2.3f32, 1.4f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([1.2f32, 1.4f32, 0.4f32], 0.0f32, 0.84375f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([2.3f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([2.3f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32), ModelVertex::new([2.3f32, 1.4f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([2.3f32, 0.6f32, 0.4f32], 0.0625f32, 0.78125f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([1.2f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([1.2f32, 0.6f32, 0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([1.2f32, 1.4f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([1.2f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([1.2f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([2.3f32, 0.6f32, -0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([2.3f32, 0.6f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([1.2f32, 0.6f32, 0.4f32], 0.0f32, 0.84375f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([1.2f32, 1.4f32, -0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([1.2f32, 1.4f32, 0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([2.3f32, 1.4f32, 0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([2.3f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32)], [0.0f32, 1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.3f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([-2.3f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32), ModelVertex::new([-1.2f32, 1.4f32, -0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([-1.2f32, 0.6f32, -0.4f32], 0.0625f32, 0.78125f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.3f32, 0.6f32, 0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([-1.2f32, 0.6f32, 0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([-1.2f32, 1.4f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([-2.3f32, 1.4f32, 0.4f32], 0.0f32, 0.84375f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.2f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([-1.2f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32), ModelVertex::new([-1.2f32, 1.4f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([-1.2f32, 0.6f32, 0.4f32], 0.0625f32, 0.78125f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.3f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([-2.3f32, 0.6f32, 0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([-2.3f32, 1.4f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([-2.3f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.3f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([-1.2f32, 0.6f32, -0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([-1.2f32, 0.6f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([-2.3f32, 0.6f32, 0.4f32], 0.0f32, 0.84375f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.3f32, 1.4f32, -0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([-2.3f32, 1.4f32, 0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([-1.2f32, 1.4f32, 0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([-1.2f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32)], [0.0f32, 1.0f32, 0.0f32])],
        vec![("spine_2".to_owned(), bone_spine_2())],
        PartPose::offset_and_rotation(0.0f32, 3.6f32, 1.0f32, 0.0f32, 0.0f32, 0.0f32)
    )
}

fn bone_spine_2() -> ModelPart {
    ModelPart::new(
        vec![ModelPolygon::new([ModelVertex::new([-1.222f32, 0.1f32, -1.034f32], 0.0f32, 0.78125f32), ModelVertex::new([-1.222f32, 1.9f32, -1.034f32], 0.0f32, 0.84375f32), ModelVertex::new([1.222f32, 1.9f32, -1.034f32], 0.0625f32, 0.84375f32), ModelVertex::new([1.222f32, 0.1f32, -1.034f32], 0.0625f32, 0.78125f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.222f32, 0.1f32, 1.034f32], 0.0f32, 0.78125f32), ModelVertex::new([1.222f32, 0.1f32, 1.034f32], 0.0625f32, 0.78125f32), ModelVertex::new([1.222f32, 1.9f32, 1.034f32], 0.0625f32, 0.84375f32), ModelVertex::new([-1.222f32, 1.9f32, 1.034f32], 0.0f32, 0.84375f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([1.222f32, 0.1f32, -1.034f32], 0.0f32, 0.78125f32), ModelVertex::new([1.222f32, 1.9f32, -1.034f32], 0.0f32, 0.84375f32), ModelVertex::new([1.222f32, 1.9f32, 1.034f32], 0.0625f32, 0.84375f32), ModelVertex::new([1.222f32, 0.1f32, 1.034f32], 0.0625f32, 0.78125f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.222f32, 0.1f32, -1.034f32], 0.0f32, 0.78125f32), ModelVertex::new([-1.222f32, 0.1f32, 1.034f32], 0.0625f32, 0.78125f32), ModelVertex::new([-1.222f32, 1.9f32, 1.034f32], 0.0625f32, 0.84375f32), ModelVertex::new([-1.222f32, 1.9f32, -1.034f32], 0.0f32, 0.84375f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.222f32, 0.1f32, -1.034f32], 0.0f32, 0.78125f32), ModelVertex::new([1.222f32, 0.1f32, -1.034f32], 0.0625f32, 0.78125f32), ModelVertex::new([1.222f32, 0.1f32, 1.034f32], 0.0625f32, 0.84375f32), ModelVertex::new([-1.222f32, 0.1f32, 1.034f32], 0.0f32, 0.84375f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.222f32, 1.9f32, -1.034f32], 0.0625f32, 0.84375f32), ModelVertex::new([-1.222f32, 1.9f32, 1.034f32], 0.0625f32, 0.78125f32), ModelVertex::new([1.222f32, 1.9f32, 1.034f32], 0.0f32, 0.78125f32), ModelVertex::new([1.222f32, 1.9f32, -1.034f32], 0.0f32, 0.84375f32)], [0.0f32, 1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.752f32, 1.8f32, -0.658f32], 0.0625f32, 0.78125f32), ModelVertex::new([-0.752f32, 2.9f32, -0.658f32], 0.0625f32, 0.84375f32), ModelVertex::new([0.752f32, 2.9f32, -0.658f32], 0.125f32, 0.84375f32), ModelVertex::new([0.752f32, 1.8f32, -0.658f32], 0.125f32, 0.78125f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.752f32, 1.8f32, 0.658f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.752f32, 1.8f32, 0.658f32], 0.125f32, 0.78125f32), ModelVertex::new([0.752f32, 2.9f32, 0.658f32], 0.125f32, 0.84375f32), ModelVertex::new([-0.752f32, 2.9f32, 0.658f32], 0.0625f32, 0.84375f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([0.752f32, 1.8f32, -0.658f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.752f32, 2.9f32, -0.658f32], 0.0625f32, 0.84375f32), ModelVertex::new([0.752f32, 2.9f32, 0.658f32], 0.125f32, 0.84375f32), ModelVertex::new([0.752f32, 1.8f32, 0.658f32], 0.125f32, 0.78125f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.752f32, 1.8f32, -0.658f32], 0.0625f32, 0.78125f32), ModelVertex::new([-0.752f32, 1.8f32, 0.658f32], 0.125f32, 0.78125f32), ModelVertex::new([-0.752f32, 2.9f32, 0.658f32], 0.125f32, 0.84375f32), ModelVertex::new([-0.752f32, 2.9f32, -0.658f32], 0.0625f32, 0.84375f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.752f32, 1.8f32, -0.658f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.752f32, 1.8f32, -0.658f32], 0.125f32, 0.78125f32), ModelVertex::new([0.752f32, 1.8f32, 0.658f32], 0.125f32, 0.84375f32), ModelVertex::new([-0.752f32, 1.8f32, 0.658f32], 0.0625f32, 0.84375f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.752f32, 2.9f32, -0.658f32], 0.125f32, 0.84375f32), ModelVertex::new([-0.752f32, 2.9f32, 0.658f32], 0.125f32, 0.78125f32), ModelVertex::new([0.752f32, 2.9f32, 0.658f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.752f32, 2.9f32, -0.658f32], 0.0625f32, 0.84375f32)], [0.0f32, 1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.45f32, 0.7f32, 0.94f32], 0.0f32, 0.78125f32), ModelVertex::new([-0.45f32, 1.7f32, 0.94f32], 0.0f32, 0.84375f32), ModelVertex::new([0.45f32, 1.7f32, 0.94f32], 0.0625f32, 0.84375f32), ModelVertex::new([0.45f32, 0.7f32, 0.94f32], 0.0625f32, 0.78125f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.45f32, 0.7f32, 2.256f32], 0.0f32, 0.78125f32), ModelVertex::new([0.45f32, 0.7f32, 2.256f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.45f32, 1.7f32, 2.256f32], 0.0625f32, 0.84375f32), ModelVertex::new([-0.45f32, 1.7f32, 2.256f32], 0.0f32, 0.84375f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([0.45f32, 0.7f32, 0.94f32], 0.0f32, 0.78125f32), ModelVertex::new([0.45f32, 1.7f32, 0.94f32], 0.0f32, 0.84375f32), ModelVertex::new([0.45f32, 1.7f32, 2.256f32], 0.0625f32, 0.84375f32), ModelVertex::new([0.45f32, 0.7f32, 2.256f32], 0.0625f32, 0.78125f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.45f32, 0.7f32, 0.94f32], 0.0f32, 0.78125f32), ModelVertex::new([-0.45f32, 0.7f32, 2.256f32], 0.0625f32, 0.78125f32), ModelVertex::new([-0.45f32, 1.7f32, 2.256f32], 0.0625f32, 0.84375f32), ModelVertex::new([-0.45f32, 1.7f32, 0.94f32], 0.0f32, 0.84375f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.45f32, 0.7f32, 0.94f32], 0.0f32, 0.78125f32), ModelVertex::new([0.45f32, 0.7f32, 0.94f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.45f32, 0.7f32, 2.256f32], 0.0625f32, 0.84375f32), ModelVertex::new([-0.45f32, 0.7f32, 2.256f32], 0.0f32, 0.84375f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.45f32, 1.7f32, 0.94f32], 0.0625f32, 0.84375f32), ModelVertex::new([-0.45f32, 1.7f32, 2.256f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.45f32, 1.7f32, 2.256f32], 0.0f32, 0.78125f32), ModelVertex::new([0.45f32, 1.7f32, 0.94f32], 0.0f32, 0.84375f32)], [0.0f32, 1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([1.128f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([1.128f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32), ModelVertex::new([2.162f32, 1.4f32, -0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([2.162f32, 0.6f32, -0.4f32], 0.0625f32, 0.78125f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([1.128f32, 0.6f32, 0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([2.162f32, 0.6f32, 0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([2.162f32, 1.4f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([1.128f32, 1.4f32, 0.4f32], 0.0f32, 0.84375f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([2.162f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([2.162f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32), ModelVertex::new([2.162f32, 1.4f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([2.162f32, 0.6f32, 0.4f32], 0.0625f32, 0.78125f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([1.128f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([1.128f32, 0.6f32, 0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([1.128f32, 1.4f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([1.128f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([1.128f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([2.162f32, 0.6f32, -0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([2.162f32, 0.6f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([1.128f32, 0.6f32, 0.4f32], 0.0f32, 0.84375f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([1.128f32, 1.4f32, -0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([1.128f32, 1.4f32, 0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([2.162f32, 1.4f32, 0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([2.162f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32)], [0.0f32, 1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.162f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([-2.162f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32), ModelVertex::new([-1.128f32, 1.4f32, -0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([-1.128f32, 0.6f32, -0.4f32], 0.0625f32, 0.78125f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.162f32, 0.6f32, 0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([-1.128f32, 0.6f32, 0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([-1.128f32, 1.4f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([-2.162f32, 1.4f32, 0.4f32], 0.0f32, 0.84375f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.128f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([-1.128f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32), ModelVertex::new([-1.128f32, 1.4f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([-1.128f32, 0.6f32, 0.4f32], 0.0625f32, 0.78125f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.162f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([-2.162f32, 0.6f32, 0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([-2.162f32, 1.4f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([-2.162f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.162f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([-1.128f32, 0.6f32, -0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([-1.128f32, 0.6f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([-2.162f32, 0.6f32, 0.4f32], 0.0f32, 0.84375f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.162f32, 1.4f32, -0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([-2.162f32, 1.4f32, 0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([-1.128f32, 1.4f32, 0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([-1.128f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32)], [0.0f32, 1.0f32, 0.0f32])],
        vec![("spine_3".to_owned(), bone_spine_3())],
        PartPose::offset_and_rotation(0.0f32, 2.8f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32)
    )
}

fn bone_spine_3() -> ModelPart {
    ModelPart::new(
        vec![ModelPolygon::new([ModelVertex::new([-1.144f32, 0.1f32, -0.968f32], 0.0f32, 0.78125f32), ModelVertex::new([-1.144f32, 1.9f32, -0.968f32], 0.0f32, 0.84375f32), ModelVertex::new([1.144f32, 1.9f32, -0.968f32], 0.0625f32, 0.84375f32), ModelVertex::new([1.144f32, 0.1f32, -0.968f32], 0.0625f32, 0.78125f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.144f32, 0.1f32, 0.968f32], 0.0f32, 0.78125f32), ModelVertex::new([1.144f32, 0.1f32, 0.968f32], 0.0625f32, 0.78125f32), ModelVertex::new([1.144f32, 1.9f32, 0.968f32], 0.0625f32, 0.84375f32), ModelVertex::new([-1.144f32, 1.9f32, 0.968f32], 0.0f32, 0.84375f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([1.144f32, 0.1f32, -0.968f32], 0.0f32, 0.78125f32), ModelVertex::new([1.144f32, 1.9f32, -0.968f32], 0.0f32, 0.84375f32), ModelVertex::new([1.144f32, 1.9f32, 0.968f32], 0.0625f32, 0.84375f32), ModelVertex::new([1.144f32, 0.1f32, 0.968f32], 0.0625f32, 0.78125f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.144f32, 0.1f32, -0.968f32], 0.0f32, 0.78125f32), ModelVertex::new([-1.144f32, 0.1f32, 0.968f32], 0.0625f32, 0.78125f32), ModelVertex::new([-1.144f32, 1.9f32, 0.968f32], 0.0625f32, 0.84375f32), ModelVertex::new([-1.144f32, 1.9f32, -0.968f32], 0.0f32, 0.84375f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.144f32, 0.1f32, -0.968f32], 0.0f32, 0.78125f32), ModelVertex::new([1.144f32, 0.1f32, -0.968f32], 0.0625f32, 0.78125f32), ModelVertex::new([1.144f32, 0.1f32, 0.968f32], 0.0625f32, 0.84375f32), ModelVertex::new([-1.144f32, 0.1f32, 0.968f32], 0.0f32, 0.84375f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.144f32, 1.9f32, -0.968f32], 0.0625f32, 0.84375f32), ModelVertex::new([-1.144f32, 1.9f32, 0.968f32], 0.0625f32, 0.78125f32), ModelVertex::new([1.144f32, 1.9f32, 0.968f32], 0.0f32, 0.78125f32), ModelVertex::new([1.144f32, 1.9f32, -0.968f32], 0.0f32, 0.84375f32)], [0.0f32, 1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.704f32, 1.8f32, -0.616f32], 0.0625f32, 0.78125f32), ModelVertex::new([-0.704f32, 2.9f32, -0.616f32], 0.0625f32, 0.84375f32), ModelVertex::new([0.704f32, 2.9f32, -0.616f32], 0.125f32, 0.84375f32), ModelVertex::new([0.704f32, 1.8f32, -0.616f32], 0.125f32, 0.78125f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.704f32, 1.8f32, 0.616f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.704f32, 1.8f32, 0.616f32], 0.125f32, 0.78125f32), ModelVertex::new([0.704f32, 2.9f32, 0.616f32], 0.125f32, 0.84375f32), ModelVertex::new([-0.704f32, 2.9f32, 0.616f32], 0.0625f32, 0.84375f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([0.704f32, 1.8f32, -0.616f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.704f32, 2.9f32, -0.616f32], 0.0625f32, 0.84375f32), ModelVertex::new([0.704f32, 2.9f32, 0.616f32], 0.125f32, 0.84375f32), ModelVertex::new([0.704f32, 1.8f32, 0.616f32], 0.125f32, 0.78125f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.704f32, 1.8f32, -0.616f32], 0.0625f32, 0.78125f32), ModelVertex::new([-0.704f32, 1.8f32, 0.616f32], 0.125f32, 0.78125f32), ModelVertex::new([-0.704f32, 2.9f32, 0.616f32], 0.125f32, 0.84375f32), ModelVertex::new([-0.704f32, 2.9f32, -0.616f32], 0.0625f32, 0.84375f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.704f32, 1.8f32, -0.616f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.704f32, 1.8f32, -0.616f32], 0.125f32, 0.78125f32), ModelVertex::new([0.704f32, 1.8f32, 0.616f32], 0.125f32, 0.84375f32), ModelVertex::new([-0.704f32, 1.8f32, 0.616f32], 0.0625f32, 0.84375f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.704f32, 2.9f32, -0.616f32], 0.125f32, 0.84375f32), ModelVertex::new([-0.704f32, 2.9f32, 0.616f32], 0.125f32, 0.78125f32), ModelVertex::new([0.704f32, 2.9f32, 0.616f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.704f32, 2.9f32, -0.616f32], 0.0625f32, 0.84375f32)], [0.0f32, 1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.45f32, 0.7f32, 0.88f32], 0.0f32, 0.78125f32), ModelVertex::new([-0.45f32, 1.7f32, 0.88f32], 0.0f32, 0.84375f32), ModelVertex::new([0.45f32, 1.7f32, 0.88f32], 0.0625f32, 0.84375f32), ModelVertex::new([0.45f32, 0.7f32, 0.88f32], 0.0625f32, 0.78125f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.45f32, 0.7f32, 2.112f32], 0.0f32, 0.78125f32), ModelVertex::new([0.45f32, 0.7f32, 2.112f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.45f32, 1.7f32, 2.112f32], 0.0625f32, 0.84375f32), ModelVertex::new([-0.45f32, 1.7f32, 2.112f32], 0.0f32, 0.84375f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([0.45f32, 0.7f32, 0.88f32], 0.0f32, 0.78125f32), ModelVertex::new([0.45f32, 1.7f32, 0.88f32], 0.0f32, 0.84375f32), ModelVertex::new([0.45f32, 1.7f32, 2.112f32], 0.0625f32, 0.84375f32), ModelVertex::new([0.45f32, 0.7f32, 2.112f32], 0.0625f32, 0.78125f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.45f32, 0.7f32, 0.88f32], 0.0f32, 0.78125f32), ModelVertex::new([-0.45f32, 0.7f32, 2.112f32], 0.0625f32, 0.78125f32), ModelVertex::new([-0.45f32, 1.7f32, 2.112f32], 0.0625f32, 0.84375f32), ModelVertex::new([-0.45f32, 1.7f32, 0.88f32], 0.0f32, 0.84375f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.45f32, 0.7f32, 0.88f32], 0.0f32, 0.78125f32), ModelVertex::new([0.45f32, 0.7f32, 0.88f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.45f32, 0.7f32, 2.112f32], 0.0625f32, 0.84375f32), ModelVertex::new([-0.45f32, 0.7f32, 2.112f32], 0.0f32, 0.84375f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.45f32, 1.7f32, 0.88f32], 0.0625f32, 0.84375f32), ModelVertex::new([-0.45f32, 1.7f32, 2.112f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.45f32, 1.7f32, 2.112f32], 0.0f32, 0.78125f32), ModelVertex::new([0.45f32, 1.7f32, 0.88f32], 0.0f32, 0.84375f32)], [0.0f32, 1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([1.056f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([1.056f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32), ModelVertex::new([2.024f32, 1.4f32, -0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([2.024f32, 0.6f32, -0.4f32], 0.0625f32, 0.78125f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([1.056f32, 0.6f32, 0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([2.024f32, 0.6f32, 0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([2.024f32, 1.4f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([1.056f32, 1.4f32, 0.4f32], 0.0f32, 0.84375f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([2.024f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([2.024f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32), ModelVertex::new([2.024f32, 1.4f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([2.024f32, 0.6f32, 0.4f32], 0.0625f32, 0.78125f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([1.056f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([1.056f32, 0.6f32, 0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([1.056f32, 1.4f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([1.056f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([1.056f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([2.024f32, 0.6f32, -0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([2.024f32, 0.6f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([1.056f32, 0.6f32, 0.4f32], 0.0f32, 0.84375f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([1.056f32, 1.4f32, -0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([1.056f32, 1.4f32, 0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([2.024f32, 1.4f32, 0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([2.024f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32)], [0.0f32, 1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.024f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([-2.024f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32), ModelVertex::new([-1.056f32, 1.4f32, -0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([-1.056f32, 0.6f32, -0.4f32], 0.0625f32, 0.78125f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.024f32, 0.6f32, 0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([-1.056f32, 0.6f32, 0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([-1.056f32, 1.4f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([-2.024f32, 1.4f32, 0.4f32], 0.0f32, 0.84375f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.056f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([-1.056f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32), ModelVertex::new([-1.056f32, 1.4f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([-1.056f32, 0.6f32, 0.4f32], 0.0625f32, 0.78125f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.024f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([-2.024f32, 0.6f32, 0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([-2.024f32, 1.4f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([-2.024f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.024f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([-1.056f32, 0.6f32, -0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([-1.056f32, 0.6f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([-2.024f32, 0.6f32, 0.4f32], 0.0f32, 0.84375f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-2.024f32, 1.4f32, -0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([-2.024f32, 1.4f32, 0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([-1.056f32, 1.4f32, 0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([-1.056f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32)], [0.0f32, 1.0f32, 0.0f32])],
        vec![("spine_4".to_owned(), bone_spine_4())],
        PartPose::offset_and_rotation(0.0f32, 2.8f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32)
    )
}

fn bone_spine_4() -> ModelPart {
    ModelPart::new(
        vec![ModelPolygon::new([ModelVertex::new([-1.066f32, 0.1f32, -0.902f32], 0.0f32, 0.78125f32), ModelVertex::new([-1.066f32, 1.9f32, -0.902f32], 0.0f32, 0.84375f32), ModelVertex::new([1.066f32, 1.9f32, -0.902f32], 0.0625f32, 0.84375f32), ModelVertex::new([1.066f32, 0.1f32, -0.902f32], 0.0625f32, 0.78125f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.066f32, 0.1f32, 0.902f32], 0.0f32, 0.78125f32), ModelVertex::new([1.066f32, 0.1f32, 0.902f32], 0.0625f32, 0.78125f32), ModelVertex::new([1.066f32, 1.9f32, 0.902f32], 0.0625f32, 0.84375f32), ModelVertex::new([-1.066f32, 1.9f32, 0.902f32], 0.0f32, 0.84375f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([1.066f32, 0.1f32, -0.902f32], 0.0f32, 0.78125f32), ModelVertex::new([1.066f32, 1.9f32, -0.902f32], 0.0f32, 0.84375f32), ModelVertex::new([1.066f32, 1.9f32, 0.902f32], 0.0625f32, 0.84375f32), ModelVertex::new([1.066f32, 0.1f32, 0.902f32], 0.0625f32, 0.78125f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.066f32, 0.1f32, -0.902f32], 0.0f32, 0.78125f32), ModelVertex::new([-1.066f32, 0.1f32, 0.902f32], 0.0625f32, 0.78125f32), ModelVertex::new([-1.066f32, 1.9f32, 0.902f32], 0.0625f32, 0.84375f32), ModelVertex::new([-1.066f32, 1.9f32, -0.902f32], 0.0f32, 0.84375f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.066f32, 0.1f32, -0.902f32], 0.0f32, 0.78125f32), ModelVertex::new([1.066f32, 0.1f32, -0.902f32], 0.0625f32, 0.78125f32), ModelVertex::new([1.066f32, 0.1f32, 0.902f32], 0.0625f32, 0.84375f32), ModelVertex::new([-1.066f32, 0.1f32, 0.902f32], 0.0f32, 0.84375f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.066f32, 1.9f32, -0.902f32], 0.0625f32, 0.84375f32), ModelVertex::new([-1.066f32, 1.9f32, 0.902f32], 0.0625f32, 0.78125f32), ModelVertex::new([1.066f32, 1.9f32, 0.902f32], 0.0f32, 0.78125f32), ModelVertex::new([1.066f32, 1.9f32, -0.902f32], 0.0f32, 0.84375f32)], [0.0f32, 1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.656f32, 1.8f32, -0.574f32], 0.0625f32, 0.78125f32), ModelVertex::new([-0.656f32, 2.9f32, -0.574f32], 0.0625f32, 0.84375f32), ModelVertex::new([0.656f32, 2.9f32, -0.574f32], 0.125f32, 0.84375f32), ModelVertex::new([0.656f32, 1.8f32, -0.574f32], 0.125f32, 0.78125f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.656f32, 1.8f32, 0.574f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.656f32, 1.8f32, 0.574f32], 0.125f32, 0.78125f32), ModelVertex::new([0.656f32, 2.9f32, 0.574f32], 0.125f32, 0.84375f32), ModelVertex::new([-0.656f32, 2.9f32, 0.574f32], 0.0625f32, 0.84375f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([0.656f32, 1.8f32, -0.574f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.656f32, 2.9f32, -0.574f32], 0.0625f32, 0.84375f32), ModelVertex::new([0.656f32, 2.9f32, 0.574f32], 0.125f32, 0.84375f32), ModelVertex::new([0.656f32, 1.8f32, 0.574f32], 0.125f32, 0.78125f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.656f32, 1.8f32, -0.574f32], 0.0625f32, 0.78125f32), ModelVertex::new([-0.656f32, 1.8f32, 0.574f32], 0.125f32, 0.78125f32), ModelVertex::new([-0.656f32, 2.9f32, 0.574f32], 0.125f32, 0.84375f32), ModelVertex::new([-0.656f32, 2.9f32, -0.574f32], 0.0625f32, 0.84375f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.656f32, 1.8f32, -0.574f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.656f32, 1.8f32, -0.574f32], 0.125f32, 0.78125f32), ModelVertex::new([0.656f32, 1.8f32, 0.574f32], 0.125f32, 0.84375f32), ModelVertex::new([-0.656f32, 1.8f32, 0.574f32], 0.0625f32, 0.84375f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.656f32, 2.9f32, -0.574f32], 0.125f32, 0.84375f32), ModelVertex::new([-0.656f32, 2.9f32, 0.574f32], 0.125f32, 0.78125f32), ModelVertex::new([0.656f32, 2.9f32, 0.574f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.656f32, 2.9f32, -0.574f32], 0.0625f32, 0.84375f32)], [0.0f32, 1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.45f32, 0.7f32, 0.82f32], 0.0f32, 0.78125f32), ModelVertex::new([-0.45f32, 1.7f32, 0.82f32], 0.0f32, 0.84375f32), ModelVertex::new([0.45f32, 1.7f32, 0.82f32], 0.0625f32, 0.84375f32), ModelVertex::new([0.45f32, 0.7f32, 0.82f32], 0.0625f32, 0.78125f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.45f32, 0.7f32, 1.968f32], 0.0f32, 0.78125f32), ModelVertex::new([0.45f32, 0.7f32, 1.968f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.45f32, 1.7f32, 1.968f32], 0.0625f32, 0.84375f32), ModelVertex::new([-0.45f32, 1.7f32, 1.968f32], 0.0f32, 0.84375f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([0.45f32, 0.7f32, 0.82f32], 0.0f32, 0.78125f32), ModelVertex::new([0.45f32, 1.7f32, 0.82f32], 0.0f32, 0.84375f32), ModelVertex::new([0.45f32, 1.7f32, 1.968f32], 0.0625f32, 0.84375f32), ModelVertex::new([0.45f32, 0.7f32, 1.968f32], 0.0625f32, 0.78125f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.45f32, 0.7f32, 0.82f32], 0.0f32, 0.78125f32), ModelVertex::new([-0.45f32, 0.7f32, 1.968f32], 0.0625f32, 0.78125f32), ModelVertex::new([-0.45f32, 1.7f32, 1.968f32], 0.0625f32, 0.84375f32), ModelVertex::new([-0.45f32, 1.7f32, 0.82f32], 0.0f32, 0.84375f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.45f32, 0.7f32, 0.82f32], 0.0f32, 0.78125f32), ModelVertex::new([0.45f32, 0.7f32, 0.82f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.45f32, 0.7f32, 1.968f32], 0.0625f32, 0.84375f32), ModelVertex::new([-0.45f32, 0.7f32, 1.968f32], 0.0f32, 0.84375f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.45f32, 1.7f32, 0.82f32], 0.0625f32, 0.84375f32), ModelVertex::new([-0.45f32, 1.7f32, 1.968f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.45f32, 1.7f32, 1.968f32], 0.0f32, 0.78125f32), ModelVertex::new([0.45f32, 1.7f32, 0.82f32], 0.0f32, 0.84375f32)], [0.0f32, 1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([0.984f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([0.984f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32), ModelVertex::new([1.886f32, 1.4f32, -0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([1.886f32, 0.6f32, -0.4f32], 0.0625f32, 0.78125f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([0.984f32, 0.6f32, 0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([1.886f32, 0.6f32, 0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([1.886f32, 1.4f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([0.984f32, 1.4f32, 0.4f32], 0.0f32, 0.84375f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([1.886f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([1.886f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32), ModelVertex::new([1.886f32, 1.4f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([1.886f32, 0.6f32, 0.4f32], 0.0625f32, 0.78125f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([0.984f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([0.984f32, 0.6f32, 0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.984f32, 1.4f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([0.984f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([0.984f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([1.886f32, 0.6f32, -0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([1.886f32, 0.6f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([0.984f32, 0.6f32, 0.4f32], 0.0f32, 0.84375f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([0.984f32, 1.4f32, -0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([0.984f32, 1.4f32, 0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([1.886f32, 1.4f32, 0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([1.886f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32)], [0.0f32, 1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.886f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([-1.886f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32), ModelVertex::new([-0.984f32, 1.4f32, -0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([-0.984f32, 0.6f32, -0.4f32], 0.0625f32, 0.78125f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.886f32, 0.6f32, 0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([-0.984f32, 0.6f32, 0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([-0.984f32, 1.4f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([-1.886f32, 1.4f32, 0.4f32], 0.0f32, 0.84375f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.984f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([-0.984f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32), ModelVertex::new([-0.984f32, 1.4f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([-0.984f32, 0.6f32, 0.4f32], 0.0625f32, 0.78125f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.886f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([-1.886f32, 0.6f32, 0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([-1.886f32, 1.4f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([-1.886f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.886f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([-0.984f32, 0.6f32, -0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([-0.984f32, 0.6f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([-1.886f32, 0.6f32, 0.4f32], 0.0f32, 0.84375f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.886f32, 1.4f32, -0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([-1.886f32, 1.4f32, 0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([-0.984f32, 1.4f32, 0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([-0.984f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32)], [0.0f32, 1.0f32, 0.0f32])],
        vec![("spine_5".to_owned(), bone_spine_5())],
        PartPose::offset_and_rotation(0.0f32, 2.8f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32)
    )
}

fn bone_spine_5() -> ModelPart {
    ModelPart::new(
        vec![ModelPolygon::new([ModelVertex::new([-0.988f32, 0.1f32, -0.836f32], 0.0f32, 0.78125f32), ModelVertex::new([-0.988f32, 1.9f32, -0.836f32], 0.0f32, 0.84375f32), ModelVertex::new([0.988f32, 1.9f32, -0.836f32], 0.0625f32, 0.84375f32), ModelVertex::new([0.988f32, 0.1f32, -0.836f32], 0.0625f32, 0.78125f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.988f32, 0.1f32, 0.836f32], 0.0f32, 0.78125f32), ModelVertex::new([0.988f32, 0.1f32, 0.836f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.988f32, 1.9f32, 0.836f32], 0.0625f32, 0.84375f32), ModelVertex::new([-0.988f32, 1.9f32, 0.836f32], 0.0f32, 0.84375f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([0.988f32, 0.1f32, -0.836f32], 0.0f32, 0.78125f32), ModelVertex::new([0.988f32, 1.9f32, -0.836f32], 0.0f32, 0.84375f32), ModelVertex::new([0.988f32, 1.9f32, 0.836f32], 0.0625f32, 0.84375f32), ModelVertex::new([0.988f32, 0.1f32, 0.836f32], 0.0625f32, 0.78125f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.988f32, 0.1f32, -0.836f32], 0.0f32, 0.78125f32), ModelVertex::new([-0.988f32, 0.1f32, 0.836f32], 0.0625f32, 0.78125f32), ModelVertex::new([-0.988f32, 1.9f32, 0.836f32], 0.0625f32, 0.84375f32), ModelVertex::new([-0.988f32, 1.9f32, -0.836f32], 0.0f32, 0.84375f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.988f32, 0.1f32, -0.836f32], 0.0f32, 0.78125f32), ModelVertex::new([0.988f32, 0.1f32, -0.836f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.988f32, 0.1f32, 0.836f32], 0.0625f32, 0.84375f32), ModelVertex::new([-0.988f32, 0.1f32, 0.836f32], 0.0f32, 0.84375f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.988f32, 1.9f32, -0.836f32], 0.0625f32, 0.84375f32), ModelVertex::new([-0.988f32, 1.9f32, 0.836f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.988f32, 1.9f32, 0.836f32], 0.0f32, 0.78125f32), ModelVertex::new([0.988f32, 1.9f32, -0.836f32], 0.0f32, 0.84375f32)], [0.0f32, 1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.608f32, 1.8f32, -0.532f32], 0.0625f32, 0.78125f32), ModelVertex::new([-0.608f32, 2.9f32, -0.532f32], 0.0625f32, 0.84375f32), ModelVertex::new([0.608f32, 2.9f32, -0.532f32], 0.125f32, 0.84375f32), ModelVertex::new([0.608f32, 1.8f32, -0.532f32], 0.125f32, 0.78125f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.608f32, 1.8f32, 0.532f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.608f32, 1.8f32, 0.532f32], 0.125f32, 0.78125f32), ModelVertex::new([0.608f32, 2.9f32, 0.532f32], 0.125f32, 0.84375f32), ModelVertex::new([-0.608f32, 2.9f32, 0.532f32], 0.0625f32, 0.84375f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([0.608f32, 1.8f32, -0.532f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.608f32, 2.9f32, -0.532f32], 0.0625f32, 0.84375f32), ModelVertex::new([0.608f32, 2.9f32, 0.532f32], 0.125f32, 0.84375f32), ModelVertex::new([0.608f32, 1.8f32, 0.532f32], 0.125f32, 0.78125f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.608f32, 1.8f32, -0.532f32], 0.0625f32, 0.78125f32), ModelVertex::new([-0.608f32, 1.8f32, 0.532f32], 0.125f32, 0.78125f32), ModelVertex::new([-0.608f32, 2.9f32, 0.532f32], 0.125f32, 0.84375f32), ModelVertex::new([-0.608f32, 2.9f32, -0.532f32], 0.0625f32, 0.84375f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.608f32, 1.8f32, -0.532f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.608f32, 1.8f32, -0.532f32], 0.125f32, 0.78125f32), ModelVertex::new([0.608f32, 1.8f32, 0.532f32], 0.125f32, 0.84375f32), ModelVertex::new([-0.608f32, 1.8f32, 0.532f32], 0.0625f32, 0.84375f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.608f32, 2.9f32, -0.532f32], 0.125f32, 0.84375f32), ModelVertex::new([-0.608f32, 2.9f32, 0.532f32], 0.125f32, 0.78125f32), ModelVertex::new([0.608f32, 2.9f32, 0.532f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.608f32, 2.9f32, -0.532f32], 0.0625f32, 0.84375f32)], [0.0f32, 1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.45f32, 0.7f32, 0.76f32], 0.0f32, 0.78125f32), ModelVertex::new([-0.45f32, 1.7f32, 0.76f32], 0.0f32, 0.84375f32), ModelVertex::new([0.45f32, 1.7f32, 0.76f32], 0.0625f32, 0.84375f32), ModelVertex::new([0.45f32, 0.7f32, 0.76f32], 0.0625f32, 0.78125f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.45f32, 0.7f32, 1.824f32], 0.0f32, 0.78125f32), ModelVertex::new([0.45f32, 0.7f32, 1.824f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.45f32, 1.7f32, 1.824f32], 0.0625f32, 0.84375f32), ModelVertex::new([-0.45f32, 1.7f32, 1.824f32], 0.0f32, 0.84375f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([0.45f32, 0.7f32, 0.76f32], 0.0f32, 0.78125f32), ModelVertex::new([0.45f32, 1.7f32, 0.76f32], 0.0f32, 0.84375f32), ModelVertex::new([0.45f32, 1.7f32, 1.824f32], 0.0625f32, 0.84375f32), ModelVertex::new([0.45f32, 0.7f32, 1.824f32], 0.0625f32, 0.78125f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.45f32, 0.7f32, 0.76f32], 0.0f32, 0.78125f32), ModelVertex::new([-0.45f32, 0.7f32, 1.824f32], 0.0625f32, 0.78125f32), ModelVertex::new([-0.45f32, 1.7f32, 1.824f32], 0.0625f32, 0.84375f32), ModelVertex::new([-0.45f32, 1.7f32, 0.76f32], 0.0f32, 0.84375f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.45f32, 0.7f32, 0.76f32], 0.0f32, 0.78125f32), ModelVertex::new([0.45f32, 0.7f32, 0.76f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.45f32, 0.7f32, 1.824f32], 0.0625f32, 0.84375f32), ModelVertex::new([-0.45f32, 0.7f32, 1.824f32], 0.0f32, 0.84375f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.45f32, 1.7f32, 0.76f32], 0.0625f32, 0.84375f32), ModelVertex::new([-0.45f32, 1.7f32, 1.824f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.45f32, 1.7f32, 1.824f32], 0.0f32, 0.78125f32), ModelVertex::new([0.45f32, 1.7f32, 0.76f32], 0.0f32, 0.84375f32)], [0.0f32, 1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([0.912f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([0.912f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32), ModelVertex::new([1.748f32, 1.4f32, -0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([1.748f32, 0.6f32, -0.4f32], 0.0625f32, 0.78125f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([0.912f32, 0.6f32, 0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([1.748f32, 0.6f32, 0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([1.748f32, 1.4f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([0.912f32, 1.4f32, 0.4f32], 0.0f32, 0.84375f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([1.748f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([1.748f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32), ModelVertex::new([1.748f32, 1.4f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([1.748f32, 0.6f32, 0.4f32], 0.0625f32, 0.78125f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([0.912f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([0.912f32, 0.6f32, 0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.912f32, 1.4f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([0.912f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([0.912f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([1.748f32, 0.6f32, -0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([1.748f32, 0.6f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([0.912f32, 0.6f32, 0.4f32], 0.0f32, 0.84375f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([0.912f32, 1.4f32, -0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([0.912f32, 1.4f32, 0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([1.748f32, 1.4f32, 0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([1.748f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32)], [0.0f32, 1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.748f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([-1.748f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32), ModelVertex::new([-0.912f32, 1.4f32, -0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([-0.912f32, 0.6f32, -0.4f32], 0.0625f32, 0.78125f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.748f32, 0.6f32, 0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([-0.912f32, 0.6f32, 0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([-0.912f32, 1.4f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([-1.748f32, 1.4f32, 0.4f32], 0.0f32, 0.84375f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.912f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([-0.912f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32), ModelVertex::new([-0.912f32, 1.4f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([-0.912f32, 0.6f32, 0.4f32], 0.0625f32, 0.78125f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.748f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([-1.748f32, 0.6f32, 0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([-1.748f32, 1.4f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([-1.748f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.748f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([-0.912f32, 0.6f32, -0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([-0.912f32, 0.6f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([-1.748f32, 0.6f32, 0.4f32], 0.0f32, 0.84375f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.748f32, 1.4f32, -0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([-1.748f32, 1.4f32, 0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([-0.912f32, 1.4f32, 0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([-0.912f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32)], [0.0f32, 1.0f32, 0.0f32])],
        vec![("spine_6".to_owned(), bone_spine_6())],
        PartPose::offset_and_rotation(0.0f32, 2.8f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32)
    )
}

fn bone_spine_6() -> ModelPart {
    ModelPart::new(
        vec![ModelPolygon::new([ModelVertex::new([-0.91f32, 0.1f32, -0.77f32], 0.0f32, 0.78125f32), ModelVertex::new([-0.91f32, 1.9f32, -0.77f32], 0.0f32, 0.84375f32), ModelVertex::new([0.91f32, 1.9f32, -0.77f32], 0.0625f32, 0.84375f32), ModelVertex::new([0.91f32, 0.1f32, -0.77f32], 0.0625f32, 0.78125f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.91f32, 0.1f32, 0.77f32], 0.0f32, 0.78125f32), ModelVertex::new([0.91f32, 0.1f32, 0.77f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.91f32, 1.9f32, 0.77f32], 0.0625f32, 0.84375f32), ModelVertex::new([-0.91f32, 1.9f32, 0.77f32], 0.0f32, 0.84375f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([0.91f32, 0.1f32, -0.77f32], 0.0f32, 0.78125f32), ModelVertex::new([0.91f32, 1.9f32, -0.77f32], 0.0f32, 0.84375f32), ModelVertex::new([0.91f32, 1.9f32, 0.77f32], 0.0625f32, 0.84375f32), ModelVertex::new([0.91f32, 0.1f32, 0.77f32], 0.0625f32, 0.78125f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.91f32, 0.1f32, -0.77f32], 0.0f32, 0.78125f32), ModelVertex::new([-0.91f32, 0.1f32, 0.77f32], 0.0625f32, 0.78125f32), ModelVertex::new([-0.91f32, 1.9f32, 0.77f32], 0.0625f32, 0.84375f32), ModelVertex::new([-0.91f32, 1.9f32, -0.77f32], 0.0f32, 0.84375f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.91f32, 0.1f32, -0.77f32], 0.0f32, 0.78125f32), ModelVertex::new([0.91f32, 0.1f32, -0.77f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.91f32, 0.1f32, 0.77f32], 0.0625f32, 0.84375f32), ModelVertex::new([-0.91f32, 0.1f32, 0.77f32], 0.0f32, 0.84375f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.91f32, 1.9f32, -0.77f32], 0.0625f32, 0.84375f32), ModelVertex::new([-0.91f32, 1.9f32, 0.77f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.91f32, 1.9f32, 0.77f32], 0.0f32, 0.78125f32), ModelVertex::new([0.91f32, 1.9f32, -0.77f32], 0.0f32, 0.84375f32)], [0.0f32, 1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.56f32, 1.8f32, -0.49f32], 0.0625f32, 0.78125f32), ModelVertex::new([-0.56f32, 2.9f32, -0.49f32], 0.0625f32, 0.84375f32), ModelVertex::new([0.56f32, 2.9f32, -0.49f32], 0.125f32, 0.84375f32), ModelVertex::new([0.56f32, 1.8f32, -0.49f32], 0.125f32, 0.78125f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.56f32, 1.8f32, 0.49f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.56f32, 1.8f32, 0.49f32], 0.125f32, 0.78125f32), ModelVertex::new([0.56f32, 2.9f32, 0.49f32], 0.125f32, 0.84375f32), ModelVertex::new([-0.56f32, 2.9f32, 0.49f32], 0.0625f32, 0.84375f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([0.56f32, 1.8f32, -0.49f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.56f32, 2.9f32, -0.49f32], 0.0625f32, 0.84375f32), ModelVertex::new([0.56f32, 2.9f32, 0.49f32], 0.125f32, 0.84375f32), ModelVertex::new([0.56f32, 1.8f32, 0.49f32], 0.125f32, 0.78125f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.56f32, 1.8f32, -0.49f32], 0.0625f32, 0.78125f32), ModelVertex::new([-0.56f32, 1.8f32, 0.49f32], 0.125f32, 0.78125f32), ModelVertex::new([-0.56f32, 2.9f32, 0.49f32], 0.125f32, 0.84375f32), ModelVertex::new([-0.56f32, 2.9f32, -0.49f32], 0.0625f32, 0.84375f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.56f32, 1.8f32, -0.49f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.56f32, 1.8f32, -0.49f32], 0.125f32, 0.78125f32), ModelVertex::new([0.56f32, 1.8f32, 0.49f32], 0.125f32, 0.84375f32), ModelVertex::new([-0.56f32, 1.8f32, 0.49f32], 0.0625f32, 0.84375f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.56f32, 2.9f32, -0.49f32], 0.125f32, 0.84375f32), ModelVertex::new([-0.56f32, 2.9f32, 0.49f32], 0.125f32, 0.78125f32), ModelVertex::new([0.56f32, 2.9f32, 0.49f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.56f32, 2.9f32, -0.49f32], 0.0625f32, 0.84375f32)], [0.0f32, 1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.45f32, 0.7f32, 0.7f32], 0.0f32, 0.78125f32), ModelVertex::new([-0.45f32, 1.7f32, 0.7f32], 0.0f32, 0.84375f32), ModelVertex::new([0.45f32, 1.7f32, 0.7f32], 0.0625f32, 0.84375f32), ModelVertex::new([0.45f32, 0.7f32, 0.7f32], 0.0625f32, 0.78125f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.45f32, 0.7f32, 1.68f32], 0.0f32, 0.78125f32), ModelVertex::new([0.45f32, 0.7f32, 1.68f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.45f32, 1.7f32, 1.68f32], 0.0625f32, 0.84375f32), ModelVertex::new([-0.45f32, 1.7f32, 1.68f32], 0.0f32, 0.84375f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([0.45f32, 0.7f32, 0.7f32], 0.0f32, 0.78125f32), ModelVertex::new([0.45f32, 1.7f32, 0.7f32], 0.0f32, 0.84375f32), ModelVertex::new([0.45f32, 1.7f32, 1.68f32], 0.0625f32, 0.84375f32), ModelVertex::new([0.45f32, 0.7f32, 1.68f32], 0.0625f32, 0.78125f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.45f32, 0.7f32, 0.7f32], 0.0f32, 0.78125f32), ModelVertex::new([-0.45f32, 0.7f32, 1.68f32], 0.0625f32, 0.78125f32), ModelVertex::new([-0.45f32, 1.7f32, 1.68f32], 0.0625f32, 0.84375f32), ModelVertex::new([-0.45f32, 1.7f32, 0.7f32], 0.0f32, 0.84375f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.45f32, 0.7f32, 0.7f32], 0.0f32, 0.78125f32), ModelVertex::new([0.45f32, 0.7f32, 0.7f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.45f32, 0.7f32, 1.68f32], 0.0625f32, 0.84375f32), ModelVertex::new([-0.45f32, 0.7f32, 1.68f32], 0.0f32, 0.84375f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.45f32, 1.7f32, 0.7f32], 0.0625f32, 0.84375f32), ModelVertex::new([-0.45f32, 1.7f32, 1.68f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.45f32, 1.7f32, 1.68f32], 0.0f32, 0.78125f32), ModelVertex::new([0.45f32, 1.7f32, 0.7f32], 0.0f32, 0.84375f32)], [0.0f32, 1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([0.84f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([0.84f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32), ModelVertex::new([1.61f32, 1.4f32, -0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([1.61f32, 0.6f32, -0.4f32], 0.0625f32, 0.78125f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([0.84f32, 0.6f32, 0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([1.61f32, 0.6f32, 0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([1.61f32, 1.4f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([0.84f32, 1.4f32, 0.4f32], 0.0f32, 0.84375f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([1.61f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([1.61f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32), ModelVertex::new([1.61f32, 1.4f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([1.61f32, 0.6f32, 0.4f32], 0.0625f32, 0.78125f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([0.84f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([0.84f32, 0.6f32, 0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.84f32, 1.4f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([0.84f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([0.84f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([1.61f32, 0.6f32, -0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([1.61f32, 0.6f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([0.84f32, 0.6f32, 0.4f32], 0.0f32, 0.84375f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([0.84f32, 1.4f32, -0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([0.84f32, 1.4f32, 0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([1.61f32, 1.4f32, 0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([1.61f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32)], [0.0f32, 1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.61f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([-1.61f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32), ModelVertex::new([-0.84f32, 1.4f32, -0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([-0.84f32, 0.6f32, -0.4f32], 0.0625f32, 0.78125f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.61f32, 0.6f32, 0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([-0.84f32, 0.6f32, 0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([-0.84f32, 1.4f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([-1.61f32, 1.4f32, 0.4f32], 0.0f32, 0.84375f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.84f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([-0.84f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32), ModelVertex::new([-0.84f32, 1.4f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([-0.84f32, 0.6f32, 0.4f32], 0.0625f32, 0.78125f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.61f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([-1.61f32, 0.6f32, 0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([-1.61f32, 1.4f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([-1.61f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.61f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([-0.84f32, 0.6f32, -0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([-0.84f32, 0.6f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([-1.61f32, 0.6f32, 0.4f32], 0.0f32, 0.84375f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.61f32, 1.4f32, -0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([-1.61f32, 1.4f32, 0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([-0.84f32, 1.4f32, 0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([-0.84f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32)], [0.0f32, 1.0f32, 0.0f32])],
        vec![("spine_7".to_owned(), bone_spine_7())],
        PartPose::offset_and_rotation(0.0f32, 2.8f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32)
    )
}

fn bone_spine_7() -> ModelPart {
    ModelPart::new(
        vec![ModelPolygon::new([ModelVertex::new([-0.832f32, 0.1f32, -0.704f32], 0.0f32, 0.78125f32), ModelVertex::new([-0.832f32, 1.9f32, -0.704f32], 0.0f32, 0.84375f32), ModelVertex::new([0.832f32, 1.9f32, -0.704f32], 0.0625f32, 0.84375f32), ModelVertex::new([0.832f32, 0.1f32, -0.704f32], 0.0625f32, 0.78125f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.832f32, 0.1f32, 0.704f32], 0.0f32, 0.78125f32), ModelVertex::new([0.832f32, 0.1f32, 0.704f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.832f32, 1.9f32, 0.704f32], 0.0625f32, 0.84375f32), ModelVertex::new([-0.832f32, 1.9f32, 0.704f32], 0.0f32, 0.84375f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([0.832f32, 0.1f32, -0.704f32], 0.0f32, 0.78125f32), ModelVertex::new([0.832f32, 1.9f32, -0.704f32], 0.0f32, 0.84375f32), ModelVertex::new([0.832f32, 1.9f32, 0.704f32], 0.0625f32, 0.84375f32), ModelVertex::new([0.832f32, 0.1f32, 0.704f32], 0.0625f32, 0.78125f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.832f32, 0.1f32, -0.704f32], 0.0f32, 0.78125f32), ModelVertex::new([-0.832f32, 0.1f32, 0.704f32], 0.0625f32, 0.78125f32), ModelVertex::new([-0.832f32, 1.9f32, 0.704f32], 0.0625f32, 0.84375f32), ModelVertex::new([-0.832f32, 1.9f32, -0.704f32], 0.0f32, 0.84375f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.832f32, 0.1f32, -0.704f32], 0.0f32, 0.78125f32), ModelVertex::new([0.832f32, 0.1f32, -0.704f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.832f32, 0.1f32, 0.704f32], 0.0625f32, 0.84375f32), ModelVertex::new([-0.832f32, 0.1f32, 0.704f32], 0.0f32, 0.84375f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.832f32, 1.9f32, -0.704f32], 0.0625f32, 0.84375f32), ModelVertex::new([-0.832f32, 1.9f32, 0.704f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.832f32, 1.9f32, 0.704f32], 0.0f32, 0.78125f32), ModelVertex::new([0.832f32, 1.9f32, -0.704f32], 0.0f32, 0.84375f32)], [0.0f32, 1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.512f32, 1.8f32, -0.448f32], 0.0625f32, 0.78125f32), ModelVertex::new([-0.512f32, 2.9f32, -0.448f32], 0.0625f32, 0.84375f32), ModelVertex::new([0.512f32, 2.9f32, -0.448f32], 0.125f32, 0.84375f32), ModelVertex::new([0.512f32, 1.8f32, -0.448f32], 0.125f32, 0.78125f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.512f32, 1.8f32, 0.448f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.512f32, 1.8f32, 0.448f32], 0.125f32, 0.78125f32), ModelVertex::new([0.512f32, 2.9f32, 0.448f32], 0.125f32, 0.84375f32), ModelVertex::new([-0.512f32, 2.9f32, 0.448f32], 0.0625f32, 0.84375f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([0.512f32, 1.8f32, -0.448f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.512f32, 2.9f32, -0.448f32], 0.0625f32, 0.84375f32), ModelVertex::new([0.512f32, 2.9f32, 0.448f32], 0.125f32, 0.84375f32), ModelVertex::new([0.512f32, 1.8f32, 0.448f32], 0.125f32, 0.78125f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.512f32, 1.8f32, -0.448f32], 0.0625f32, 0.78125f32), ModelVertex::new([-0.512f32, 1.8f32, 0.448f32], 0.125f32, 0.78125f32), ModelVertex::new([-0.512f32, 2.9f32, 0.448f32], 0.125f32, 0.84375f32), ModelVertex::new([-0.512f32, 2.9f32, -0.448f32], 0.0625f32, 0.84375f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.512f32, 1.8f32, -0.448f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.512f32, 1.8f32, -0.448f32], 0.125f32, 0.78125f32), ModelVertex::new([0.512f32, 1.8f32, 0.448f32], 0.125f32, 0.84375f32), ModelVertex::new([-0.512f32, 1.8f32, 0.448f32], 0.0625f32, 0.84375f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.512f32, 2.9f32, -0.448f32], 0.125f32, 0.84375f32), ModelVertex::new([-0.512f32, 2.9f32, 0.448f32], 0.125f32, 0.78125f32), ModelVertex::new([0.512f32, 2.9f32, 0.448f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.512f32, 2.9f32, -0.448f32], 0.0625f32, 0.84375f32)], [0.0f32, 1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.45f32, 0.7f32, 0.64f32], 0.0f32, 0.78125f32), ModelVertex::new([-0.45f32, 1.7f32, 0.64f32], 0.0f32, 0.84375f32), ModelVertex::new([0.45f32, 1.7f32, 0.64f32], 0.0625f32, 0.84375f32), ModelVertex::new([0.45f32, 0.7f32, 0.64f32], 0.0625f32, 0.78125f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.45f32, 0.7f32, 1.536f32], 0.0f32, 0.78125f32), ModelVertex::new([0.45f32, 0.7f32, 1.536f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.45f32, 1.7f32, 1.536f32], 0.0625f32, 0.84375f32), ModelVertex::new([-0.45f32, 1.7f32, 1.536f32], 0.0f32, 0.84375f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([0.45f32, 0.7f32, 0.64f32], 0.0f32, 0.78125f32), ModelVertex::new([0.45f32, 1.7f32, 0.64f32], 0.0f32, 0.84375f32), ModelVertex::new([0.45f32, 1.7f32, 1.536f32], 0.0625f32, 0.84375f32), ModelVertex::new([0.45f32, 0.7f32, 1.536f32], 0.0625f32, 0.78125f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.45f32, 0.7f32, 0.64f32], 0.0f32, 0.78125f32), ModelVertex::new([-0.45f32, 0.7f32, 1.536f32], 0.0625f32, 0.78125f32), ModelVertex::new([-0.45f32, 1.7f32, 1.536f32], 0.0625f32, 0.84375f32), ModelVertex::new([-0.45f32, 1.7f32, 0.64f32], 0.0f32, 0.84375f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.45f32, 0.7f32, 0.64f32], 0.0f32, 0.78125f32), ModelVertex::new([0.45f32, 0.7f32, 0.64f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.45f32, 0.7f32, 1.536f32], 0.0625f32, 0.84375f32), ModelVertex::new([-0.45f32, 0.7f32, 1.536f32], 0.0f32, 0.84375f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.45f32, 1.7f32, 0.64f32], 0.0625f32, 0.84375f32), ModelVertex::new([-0.45f32, 1.7f32, 1.536f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.45f32, 1.7f32, 1.536f32], 0.0f32, 0.78125f32), ModelVertex::new([0.45f32, 1.7f32, 0.64f32], 0.0f32, 0.84375f32)], [0.0f32, 1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([0.768f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([0.768f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32), ModelVertex::new([1.472f32, 1.4f32, -0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([1.472f32, 0.6f32, -0.4f32], 0.0625f32, 0.78125f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([0.768f32, 0.6f32, 0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([1.472f32, 0.6f32, 0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([1.472f32, 1.4f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([0.768f32, 1.4f32, 0.4f32], 0.0f32, 0.84375f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([1.472f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([1.472f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32), ModelVertex::new([1.472f32, 1.4f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([1.472f32, 0.6f32, 0.4f32], 0.0625f32, 0.78125f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([0.768f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([0.768f32, 0.6f32, 0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([0.768f32, 1.4f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([0.768f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([0.768f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([1.472f32, 0.6f32, -0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([1.472f32, 0.6f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([0.768f32, 0.6f32, 0.4f32], 0.0f32, 0.84375f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([0.768f32, 1.4f32, -0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([0.768f32, 1.4f32, 0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([1.472f32, 1.4f32, 0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([1.472f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32)], [0.0f32, 1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.472f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([-1.472f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32), ModelVertex::new([-0.768f32, 1.4f32, -0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([-0.768f32, 0.6f32, -0.4f32], 0.0625f32, 0.78125f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.472f32, 0.6f32, 0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([-0.768f32, 0.6f32, 0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([-0.768f32, 1.4f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([-1.472f32, 1.4f32, 0.4f32], 0.0f32, 0.84375f32)], [0.0f32, 0.0f32, 1.0f32]),
        ModelPolygon::new([ModelVertex::new([-0.768f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([-0.768f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32), ModelVertex::new([-0.768f32, 1.4f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([-0.768f32, 0.6f32, 0.4f32], 0.0625f32, 0.78125f32)], [1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.472f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([-1.472f32, 0.6f32, 0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([-1.472f32, 1.4f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([-1.472f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32)], [-1.0f32, 0.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.472f32, 0.6f32, -0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([-0.768f32, 0.6f32, -0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([-0.768f32, 0.6f32, 0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([-1.472f32, 0.6f32, 0.4f32], 0.0f32, 0.84375f32)], [0.0f32, -1.0f32, 0.0f32]),
        ModelPolygon::new([ModelVertex::new([-1.472f32, 1.4f32, -0.4f32], 0.0625f32, 0.84375f32), ModelVertex::new([-1.472f32, 1.4f32, 0.4f32], 0.0625f32, 0.78125f32), ModelVertex::new([-0.768f32, 1.4f32, 0.4f32], 0.0f32, 0.78125f32), ModelVertex::new([-0.768f32, 1.4f32, -0.4f32], 0.0f32, 0.84375f32)], [0.0f32, 1.0f32, 0.0f32])],
        vec![],
        PartPose::offset_and_rotation(0.0f32, 2.8f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32)
    )
}

fn bone_eyes_up() -> ModelPart {
    ModelPart::new(
        vec![ModelPolygon::new([ModelVertex::new([1.0f32, -0.6f32, -0.01f32], 0.125f32, 0.78125f32), ModelVertex::new([1.0f32, 0.75f32, -0.01f32], 0.125f32, 0.80469f32), ModelVertex::new([3.0f32, 0.75f32, -0.01f32], 0.15625f32, 0.80469f32), ModelVertex::new([3.0f32, -0.6f32, -0.01f32], 0.15625f32, 0.78125f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-3.0f32, -0.6f32, -0.01f32], 0.125f32, 0.78125f32), ModelVertex::new([-3.0f32, 0.75f32, -0.01f32], 0.125f32, 0.80469f32), ModelVertex::new([-1.0f32, 0.75f32, -0.01f32], 0.15625f32, 0.80469f32), ModelVertex::new([-1.0f32, -0.6f32, -0.01f32], 0.15625f32, 0.78125f32)], [0.0f32, 0.0f32, -1.0f32])],
        vec![],
        PartPose::offset_and_rotation(0.0f32, 0.5f32, -3.9f32, 0.0f32, 0.0f32, 0.0f32)
    )
}

fn bone_eyes_rolled() -> ModelPart {
    ModelPart::new(
        vec![ModelPolygon::new([ModelVertex::new([1.0f32, -0.6f32, -0.01f32], 0.16406f32, 0.78125f32), ModelVertex::new([1.0f32, 0.75f32, -0.01f32], 0.16406f32, 0.80469f32), ModelVertex::new([3.0f32, 0.75f32, -0.01f32], 0.19531f32, 0.80469f32), ModelVertex::new([3.0f32, -0.6f32, -0.01f32], 0.19531f32, 0.78125f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-3.0f32, -0.6f32, -0.01f32], 0.16406f32, 0.78125f32), ModelVertex::new([-3.0f32, 0.75f32, -0.01f32], 0.16406f32, 0.80469f32), ModelVertex::new([-1.0f32, 0.75f32, -0.01f32], 0.19531f32, 0.80469f32), ModelVertex::new([-1.0f32, -0.6f32, -0.01f32], 0.19531f32, 0.78125f32)], [0.0f32, 0.0f32, -1.0f32])],
        vec![],
        PartPose::offset_and_rotation(0.0f32, 0.5f32, -3.9f32, 0.0f32, 0.0f32, 0.0f32)
    )
}

fn bone_eyes_dead() -> ModelPart {
    ModelPart::new(
        vec![ModelPolygon::new([ModelVertex::new([1.0f32, -0.6f32, -0.01f32], 0.20313f32, 0.78125f32), ModelVertex::new([1.0f32, 0.75f32, -0.01f32], 0.20313f32, 0.80469f32), ModelVertex::new([3.0f32, 0.75f32, -0.01f32], 0.23438f32, 0.80469f32), ModelVertex::new([3.0f32, -0.6f32, -0.01f32], 0.23438f32, 0.78125f32)], [0.0f32, 0.0f32, -1.0f32]),
        ModelPolygon::new([ModelVertex::new([-3.0f32, -0.6f32, -0.01f32], 0.20313f32, 0.78125f32), ModelVertex::new([-3.0f32, 0.75f32, -0.01f32], 0.20313f32, 0.80469f32), ModelVertex::new([-1.0f32, 0.75f32, -0.01f32], 0.23438f32, 0.80469f32), ModelVertex::new([-1.0f32, -0.6f32, -0.01f32], 0.23438f32, 0.78125f32)], [0.0f32, 0.0f32, -1.0f32])],
        vec![],
        PartPose::offset_and_rotation(0.0f32, 0.5f32, -3.9f32, 0.0f32, 0.0f32, 0.0f32)
    )
}
