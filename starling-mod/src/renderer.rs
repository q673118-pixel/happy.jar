//! Native Horizon renderer backed by the converted GeckoLib geometry.
//!
//! The geometry is built once and cloned per submission so per-frame pose edits
//! never mutate shared renderer state.

use mod_api::{BlockEntityDrawContext, EntityRenderState, EntityRenderer, ModelPart};
use std::sync::{Arc, OnceLock};

static BASE_MODEL: OnceLock<ModelPart> = OnceLock::new();

struct MysticalSteveRenderer;

fn set_visible(root: &mut ModelPart, names: &[&str], visible: bool) {
    for name in names {
        if let Some(part) = crate::model::find_part_mut(root, name) {
            part.visible = visible;
        }
    }
}

fn animate_steve(model: &mut ModelPart, state: &mod_api::LivingRenderState) {
    let phase = state.walk_animation_pos * 0.6662;
    let swing = phase.cos() * 1.4 * state.walk_animation_speed;
    if let Some(part) = crate::model::find_part_mut(model, "right_arm") {
        part.x_rot = swing;
    }
    if let Some(part) = crate::model::find_part_mut(model, "left_arm") {
        part.x_rot = -swing;
    }
    if let Some(part) = crate::model::find_part_mut(model, "right_leg") {
        part.x_rot = -swing;
    }
    if let Some(part) = crate::model::find_part_mut(model, "left_leg") {
        part.x_rot = swing;
    }
}

impl EntityRenderer for MysticalSteveRenderer {
    fn submit(
        &self,
        entity: &EntityRenderState,
        draw: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {
        let mut model = BASE_MODEL.get_or_init(crate::model::create_model).clone();

        // This pass renders the Steve pose. The crawler's separate limb visibility
        // and animation state is wired in after server-side state synchronization.
        set_visible(
            &mut model,
            &[
                "neck_core",
                "front_left_seg1", "front_left_seg2", "front_left_seg3", "front_left_tip",
                "front_right_seg1", "front_right_seg2", "front_right_seg3", "front_right_tip",
                "back_left_seg1", "back_left_seg2", "back_left_seg3", "back_left_tip",
                "back_right_seg1", "back_right_seg2", "back_right_seg3", "back_right_tip",
                "spine_1", "spine_2", "spine_3", "spine_4", "spine_5", "spine_6", "spine_7",
                "eyes_rolled", "eyes_dead",
            ],
            false,
        );

        if let Some(living) = entity.living {
            animate_steve(&mut model, &living);
            draw.rotate_about([0.0, 1.0, 0.0], -living.body_rot, [0.0; 3]);
        } else {
            draw.rotate_about([0.0, 1.0, 0.0], -entity.yaw, [0.0; 3]);
        }

        // Horizon model parts use the same coordinate convention as vanilla's
        // living model: +Y down, front toward -Z, feet 24 texels below the origin.
        draw.scale([1.0, -1.0, -1.0]);
        draw.translate([0.0, -1.501, 0.0]);
        if !draw.model_part(&model, "happy:entity/mystical_steve", 0xFFFFFF) {
            return Err("missing sprite happy:entity/mystical_steve".into());
        }
        Ok(())
    }
}

pub(crate) fn register(event: &mut mod_api::RegisterEntityRenderersEvent<'_>) {
    event.renderers.register(
        "happy:mystical_steve".into(),
        Arc::new(MysticalSteveRenderer),
    );
}
