//! Native entity goals for the Mystical Steve entity.
//!
//! The pinned 26.3 API exposes target selection and the vanilla mob-goal
//! scheduler. The zombie template retains its native melee goal; our target
//! selector supplies and retains the Survival-player target only in crawler mode.

use mod_api::{
    AttachmentCodec, AttachmentDescriptor, AttachmentError, AttachmentKey, Compound,
    EntityPart, EntityPartState, EntityRef, Goal, GoalContext, GoalFlags,
    GoalRegistrar, Host, GameMode, Holder, LivingRef, Registrar, ServerHost, Tag,
};
use std::sync::{OnceLock, RwLock};
use core::ops::ControlFlow;

#[derive(Clone)]
pub(crate) struct CrawlerPart {
    state: AttachmentKey<u64>,
}

static PART: OnceLock<RwLock<Option<CrawlerPart>>> = OnceLock::new();

pub(crate) fn part() -> Option<CrawlerPart> {
    PART.get_or_init(|| RwLock::new(None))
        .read()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone()
}

#[mod_api::sunrise_part]
impl EntityPart for CrawlerPart {
    fn register_goals(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut mod_api::RegisterGoalsEvent<'_, '_>,
    ) {
        let goals: &mut GoalRegistrar<'_> = &mut event.goals;
        // Priority zero owns the target selector. It clears vanilla's target
        // outside crawler mode and retains a valid victim briefly behind cover.
        goals.add_target_goal(0, TargetControlGoal::default());
        // Watching and transforming own movement/look. In crawler mode the
        // zombie template's native melee goal owns navigation and attacks.
        goals.add_goal(1, SteveControlGoal);
        // This goal deliberately claims no flags: it refreshes facing after
        // the vanilla melee goal without suppressing its MOVE/LOOK attack loop.
        goals.add_goal(3, CrawlerFacingGoal);
    }
}

impl EntityPartState for CrawlerPart {
    type Data = u64;

    fn state_key(&self) -> &AttachmentKey<Self::Data> {
        &self.state
    }
}

pub(crate) fn mode(host: &dyn Host, entity: EntityRef) -> u8 {
    part()
        .and_then(|part| part.state(host, entity, |value| *value).ok())
        .unwrap_or(0) as u8
        & 0b11
}

fn distance_squared(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    dx * dx + dy * dy + dz * dz
}

fn nearest_visible_player(
    host: &dyn Host,
    entity: EntityRef,
) -> Option<(f64, LivingRef, [f64; 3])> {
    let level = entity.level(host)?;
    let origin = entity.position(host)?;
    let eye = entity.eye_position(host)?;
    let mut nearest: Option<(f64, LivingRef, [f64; 3])> = None;
    let _ = level.visit_online_players(host, &mut |player| {
        if player.game_mode(host) == Some(GameMode::Survival) {
            let target_entity = player.entity();
            if let (Some(position), Some(target_eye), Some(living)) = (
                target_entity.position(host),
                target_entity.eye_position(host),
                host.living(target_entity),
            ) {
                if living.alive(host) == Some(true)
                    && level.line_of_sight(host, eye, target_eye) == Some(true)
                {
                    let distance = distance_squared(origin, position);
                    if distance <= 160.0 * 160.0
                        && nearest.as_ref().is_none_or(|current| distance < current.0)
                    {
                        nearest = Some((distance, living, position));
                    }
                }
            }
        }
        ControlFlow::Continue(())
    });
    nearest
}

struct SteveControlGoal;

impl Goal for SteveControlGoal {
    fn flags(&self) -> GoalFlags {
        GoalFlags::MOVE.union(GoalFlags::LOOK)
    }

    fn can_use(&mut self, cx: &mut GoalContext<'_>) -> bool {
        let current_mode = mode(cx.host(), cx.mob().entity());
        current_mode == 1
            || current_mode == 2
            || (current_mode == 0 && nearest_visible_player(cx.host(), cx.mob().entity()).is_some())
    }

    fn can_continue(&mut self, cx: &mut GoalContext<'_>) -> bool {
        self.can_use(cx)
    }

    fn start(&mut self, cx: &mut GoalContext<'_>) {
        cx.stop_navigation();
    }

    fn stop(&mut self, cx: &mut GoalContext<'_>) {
        cx.stop_navigation();
    }

    fn tick(&mut self, cx: &mut GoalContext<'_>) {
        cx.stop_navigation();
        // Once transformation starts, preserve the facing direction chosen
        // immediately before it; do not keep tracking a moving player.
        if mode(cx.host(), cx.mob().entity()) != 2
            && let Some((_, _, position)) =
                nearest_visible_player(cx.host(), cx.mob().entity())
        {
            cx.look_at([position[0], position[1] + 1.35, position[2]]);
        }
    }

    fn requires_update_every_tick(&self) -> bool {
        true
    }

    fn is_interruptable(&self) -> bool {
        false
    }

    fn name(&self) -> &'static str {
        "happy:steve_watch_and_transform_lock"
    }
}

struct CrawlerFacingGoal;

impl Goal for CrawlerFacingGoal {
    fn flags(&self) -> GoalFlags {
        GoalFlags::NONE
    }

    fn can_use(&mut self, cx: &mut GoalContext<'_>) -> bool {
        mode(cx.host(), cx.mob().entity()) == 3
            && cx.mob().target(cx.host()).is_some()
    }

    fn can_continue(&mut self, cx: &mut GoalContext<'_>) -> bool {
        self.can_use(cx)
    }

    fn tick(&mut self, cx: &mut GoalContext<'_>) {
        let Some(target) = cx.mob().target(cx.host()) else {
            return;
        };
        let Some(position) = target.entity().position(cx.host()) else {
            return;
        };
        cx.look_at([position[0], position[1] + 1.0, position[2]]);
    }

    fn requires_update_every_tick(&self) -> bool {
        true
    }

    fn name(&self) -> &'static str {
        "happy:crawler_face_current_target"
    }
}

#[derive(Default)]
struct TargetControlGoal {
    lost_sight_ticks: u8,
}

impl Goal for TargetControlGoal {
    fn flags(&self) -> GoalFlags {
        GoalFlags::TARGET
    }

    fn can_use(&mut self, _cx: &mut GoalContext<'_>) -> bool {
        true
    }

    fn can_continue(&mut self, _cx: &mut GoalContext<'_>) -> bool {
        true
    }

    fn start(&mut self, _cx: &mut GoalContext<'_>) {
        self.lost_sight_ticks = 0;
    }

    fn stop(&mut self, cx: &mut GoalContext<'_>) {
        let _ = cx.set_target(None);
        self.lost_sight_ticks = 0;
    }

    fn tick(&mut self, cx: &mut GoalContext<'_>) {
        if mode(cx.host(), cx.mob().entity()) != 3 {
            if cx.mob().target(cx.host()).is_some() {
                let _ = cx.set_target(None);
            }
            self.lost_sight_ticks = 0;
            return;
        }

        let current = cx.mob().target(cx.host());
        if let Some(target) = current {
            let host = cx.host();
            let mob_entity = cx.mob().entity();
            let mob_position = mob_entity.position(host);
            let target_position = target.entity().position(host);
            let mob_eye = mob_entity.eye_position(host);
            let target_eye = target.entity().eye_position(host);
            let mob_level = mob_entity.level(host);
            let valid_distance = mob_position.zip(target_position).is_some_and(|(mob, target)| {
                distance_squared(mob, target) <= 160.0 * 160.0
            });
            let alive = target.alive(host) == Some(true);
            let visible = mob_level
                .zip(mob_eye)
                .zip(target_eye)
                .is_some_and(|((level, from), to)| {
                    level.line_of_sight(host, from, to) == Some(true)
                });

            if alive && valid_distance {
                if visible {
                    self.lost_sight_ticks = 0;
                    return;
                }
                self.lost_sight_ticks = self.lost_sight_ticks.saturating_add(1);
                if self.lost_sight_ticks <= 100 {
                    return;
                }
            }
        }

        self.lost_sight_ticks = 0;
        let target = nearest_visible_player(cx.host(), cx.mob().entity())
            .map(|(_, living, _)| living);
        let _ = cx.set_target(target);
    }

    fn requires_update_every_tick(&self) -> bool {
        true
    }

    fn is_interruptable(&self) -> bool {
        false
    }

    fn name(&self) -> &'static str {
        "happy:crawler_target_control"
    }
}

pub(crate) fn register(r: &mut dyn Registrar) {
    let descriptor = AttachmentDescriptor::new("happy:crawler_state", || 0_u64).serialize(
        AttachmentCodec {
            encode: |value, _context| {
                Ok(Some([("packed".into(), Tag::Long(*value as i64))].into()))
            },
            decode: |data: &Compound, _context| match data.get(&"packed".into()) {
                Some(Tag::Long(value)) => Ok(*value as u64),
                _ => Err(AttachmentError::Decode),
            },
        },
    );
    let Ok(key) = r.register_attachment_type(descriptor) else {
        return;
    };
    let part = CrawlerPart { state: key };
    let _ = PART
        .get_or_init(|| RwLock::new(None))
        .write()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .replace(part.clone());
    let _ = r.entity_part_with_state("happy:mystical_steve", part);
}
