//! Native Horizon renderer backed by the converted GeckoLib geometry.

use crate::{
    animation::AnimationMachine,
    animation_data,
    client_state::{self, VisualState},
};
use mod_api::{BlockEntityDrawContext, EntityRenderState, EntityRenderer, LivingRenderState, ModelPart};
use std::{
    collections::HashMap,
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc, Mutex, OnceLock,
    },
};

static BASE_MODEL: OnceLock<ModelPart> = OnceLock::new();

fn elapsed_from_server_sync(server_elapsed: u32, entity_age: f32, sync_age: f32) -> u64 {
    u64::from(server_elapsed) + (entity_age - sync_age).max(0.0).floor() as u64
}

#[derive(Default)]
struct EntityAnimationState {
    machine: AnimationMachine,
    last_tick: Option<u64>,
    last_mode: u8,
    active_clip: Option<&'static str>,
    clip_started_at: f32,
    transform_start_tick: Option<u32>,
    transform_elapsed_at_sync: u32,
    transform_sync_age: f32,
    last_server_tick: u32,
    frame: Option<crate::animation::AnimationFrame>,
    last_seen_frame: u64,
}

#[derive(Default)]
struct MysticalSteveRenderer {
    states: Mutex<HashMap<u32, EntityAnimationState>>,
    frame_counter: AtomicU64,
}

impl MysticalSteveRenderer {
    fn animation_for(
        &self,
        entity_id: u32,
        entity_age: f32,
        living: LivingRenderState,
        visual: VisualState,
    ) -> (crate::animation::AnimationFrame, f32) {
        let frame_id = self.frame_counter.fetch_add(1, Ordering::Relaxed);
        let game_tick = entity_age.max(0.0).floor() as u64;
        let mut states = self.states.lock().unwrap_or_else(|poisoned| poisoned.into_inner());

        if frame_id % 120 == 0 {
            states.retain(|_, state| frame_id.saturating_sub(state.last_seen_frame) < 1200);
        }

        let state = states.entry(entity_id).or_default();
        state.last_seen_frame = frame_id;

        let delta = state.last_tick.map_or(1, |last| game_tick.saturating_sub(last));
        if state.last_tick.is_some_and(|last| game_tick < last)
            || delta > 40
            || (visual.mode <= 1 && state.last_mode >= 2)
        {
            *state = EntityAnimationState::default();
        }

        let steps = state.last_tick.map_or(1, |last| {
            game_tick.saturating_sub(last).clamp(0, 40)
        });
        // Entity age is client-local, while start_tick/server_tick are server
        // entity ticks. Never subtract one clock from the other directly.
        // Rebase the transform timer whenever a newer authoritative packet arrives,
        // then advance it using the client's local entity-age delta between packets.
        let since_transform = if visual.mode >= 2 {
            let server_elapsed = visual.server_tick.wrapping_sub(visual.start_tick);
            let new_transform = state.transform_start_tick != Some(visual.start_tick)
                || state.last_mode < 2;
            let newer_server_sync = state.last_server_tick != visual.server_tick;
            if new_transform || newer_server_sync {
                state.transform_start_tick = Some(visual.start_tick);
                state.transform_elapsed_at_sync = server_elapsed;
                state.transform_sync_age = entity_age;
            }
            Some(elapsed_from_server_sync(
                state.transform_elapsed_at_sync,
                entity_age,
                state.transform_sync_age,
            ))
        } else {
            state.transform_start_tick = None;
            state.transform_elapsed_at_sync = 0;
            state.transform_sync_age = entity_age;
            None
        };
        state.last_server_tick = visual.server_tick;
        let speed = f64::from(living.walk_animation_speed);
        let dx = if visual.mode == 3 { speed * 0.2 } else { speed / 20.0 };

        for _ in 0..steps {
            state.frame = Some(state.machine.tick(
                dx,
                0.0,
                since_transform,
                visual.variant,
                f64::MAX,
            ));
        }
        state.last_tick = Some(game_tick);
        state.last_mode = visual.mode;

        let frame = state.frame.unwrap_or_else(|| {
            state.machine.tick(dx, 0.0, since_transform, visual.variant, f64::MAX)
        });
        if state.active_clip != Some(frame.name) {
            state.active_clip = Some(frame.name);
            state.clip_started_at = if frame.clip == crate::animation::Clip::Transform {
                visual.start_tick as f32
            } else {
                entity_age
            };
        }
        let local_time = if frame.clip == crate::animation::Clip::Transform {
            since_transform.unwrap_or(0) as f32 / 20.0
        } else {
            ((entity_age - state.clip_started_at).max(0.0)) / 20.0
        };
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

const CRAWLER_BONES: &[&str] = &[
    "neck_core",
    "front_left_seg1", "front_left_seg2", "front_left_seg3", "front_left_tip",
    "front_right_seg1", "front_right_seg2", "front_right_seg3", "front_right_tip",
    "back_left_seg1", "back_left_seg2", "back_left_seg3", "back_left_tip",
    "back_right_seg1", "back_right_seg2", "back_right_seg3", "back_right_tip",
    "spine_1", "spine_2", "spine_3", "spine_4", "spine_5", "spine_6", "spine_7",
];

impl EntityRenderer for MysticalSteveRenderer {
    fn submit(
        &self,
        entity: &EntityRenderState,
        draw: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {
        let mut model = BASE_MODEL.get_or_init(crate::model::create_model).clone();
        let visual = client_state::get(entity.id);

        match visual.mode {
            0 | 1 => {
                set_visible(&mut model, CRAWLER_BONES, false);
                set_visible(&mut model, &["eyes_rolled", "eyes_dead"], false);
            }
            2 => {
                set_visible(&mut model, CRAWLER_BONES, true);
                set_visible(&mut model, &["eyes_rolled", "eyes_dead"], true);
            }
            _ => {
                set_visible(
                    &mut model,
                    &["body", "left_arm", "right_arm", "left_leg", "right_leg"],
                    false,
                );
                set_visible(&mut model, CRAWLER_BONES, true);
                set_visible(&mut model, &["eyes_rolled", "eyes_dead"], true);
            }
        }

        if let Some(living) = entity.living {
            let (frame, local_time) =
                self.animation_for(entity.id, entity.age, living, visual);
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


#[cfg(test)]
mod tests {
    use super::elapsed_from_server_sync;

    #[test]
    fn transform_clock_uses_server_elapsed_and_client_delta() {
        // Server start tick 1_000 is unrelated to client entity age 300.
        assert_eq!(elapsed_from_server_sync(50, 300.0, 300.0), 50);
        assert_eq!(elapsed_from_server_sync(50, 325.0, 300.0), 75);
    }

    #[test]
    fn transform_clock_does_not_move_backwards_before_sync_age() {
        assert_eq!(elapsed_from_server_sync(80, 299.0, 300.0), 80);
    }
}
