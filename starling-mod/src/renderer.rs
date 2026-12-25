//! Native Horizon renderer backed by the converted GeckoLib geometry.

use crate::{animation::AnimationMachine, animation_data};
use mod_api::{BlockEntityDrawContext, EntityRenderState, EntityRenderer, LivingRenderState, ModelPart};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex, OnceLock},
};

static BASE_MODEL: OnceLock<ModelPart> = OnceLock::new();

#[derive(Default)]
struct EntityAnimationState {
    machine: AnimationMachine,
    last_tick: Option<u64>,
    active_clip: Option<&'static str>,
    clip_started_at: f32,
    frame: Option<crate::animation::AnimationFrame>,
    last_seen_frame: u64,
}

#[derive(Default)]
struct MysticalSteveRenderer {
    states: Mutex<HashMap<u32, EntityAnimationState>>,
    frame_counter: std::sync::atomic::AtomicU64,
}

impl MysticalSteveRenderer {
    fn animation_for(
        &self,
        entity_id: u32,
        entity_age: f32,
        living: LivingRenderState,
    ) -> (crate::animation::AnimationFrame, f32) {
        let frame_id = self.frame_counter.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let game_tick = entity_age.max(0.0).floor() as u64;
        let mut states = self.states.lock().unwrap_or_else(|poisoned| poisoned.into_inner());

        if frame_id % 120 == 0 {
            states.retain(|_, state| frame_id.saturating_sub(state.last_seen_frame) < 1200);
        }

        let state = states.entry(entity_id).or_default();
        state.last_seen_frame = frame_id;

        let delta = state.last_tick.map_or(1, |last| game_tick.saturating_sub(last));
        if state.last_tick.is_some_and(|last| game_tick < last) || delta > 40 {
            *state = EntityAnimationState::default();
        }

        let steps = state.last_tick.map_or(1, |_| {
            game_tick.saturating_sub(state.last_tick.unwrap_or(game_tick)).clamp(0, 40)
        });
        for _ in 0..steps {
            state.frame = Some(state.machine.tick(
                f64::from(living.walk_animation_speed) / 20.0,
                0.0,
                None,
                false,
                f64::MAX,
            ));
        }
        state.last_tick = Some(game_tick);

        let frame = state.frame.unwrap_or_else(|| {
            state.machine.tick(
                f64::from(living.walk_animation_speed) / 20.0,
                0.0,
                None,
                false,
                f64::MAX,
            )
        });
        if state.active_clip != Some(frame.name) {
            state.active_clip = Some(frame.name);
            state.clip_started_at = entity_age;
        }
        let local_time = ((entity_age - state.clip_started_at).max(0.0)) / 20.0;
        (frame, local_time)
    }
}

fn set_visible(root: &mut ModelPart, names: &[&str], visible: bool) {
    for name in names {
        if let Some(part) = crate::model::find_part_mut(root, name) {
            part.visible = visible;
        }
    }
}

impl EntityRenderer for MysticalSteveRenderer {
    fn submit(
        &self,
        entity: &EntityRenderState,
        draw: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {
        let mut model = BASE_MODEL.get_or_init(crate::model::create_model).clone();

        // The first visual state is the original Steve form. The server/client
        // transformation state bridge will select crawler clips in the next pass.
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
            let (frame, local_time) = self.animation_for(entity.id, entity.age, living);
            if !animation_data::apply(&mut model, frame.name, local_time) {
                return Err(format!("missing Happy animation clip: {}", frame.name));
            }
            draw.rotate_about([0.0, 1.0, 0.0], -living.body_rot, [0.0; 3]);
        } else {
            draw.rotate_about([0.0, 1.0, 0.0], -entity.yaw, [0.0; 3]);
        }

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
        Arc::new(MysticalSteveRenderer::default()),
    );
}
