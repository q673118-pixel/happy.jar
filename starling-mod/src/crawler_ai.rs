//! Native entity goals for the Mystical Steve entity.
//!
//! The pinned 26.3 API exposes target selection and the vanilla mob-goal
//! scheduler. The zombie template retains its native melee goal; our target
//! selector supplies and retains the Survival-player target only in crawler mode.

use mod_api::{
    AttachmentCodec, AttachmentError, AttachmentType, Compound, EntityPart,
    EntityPartState, EntityRef, Goal, GoalContext, GoalFlags, GoalRegistrar, Host,
    LivingRef, Registrar, Tag,
};
use mod_api::prelude::*;

static CRAWLER_STATE: AttachmentType<u64> = AttachmentType {
    namespace: "happy",
    name: "crawler_state",
    default: || 0,
    codec: Some(AttachmentCodec {
        encode: |value| Ok([("packed".into(), Tag::Long(*value as i64))].into()),
        decode: |data: &Compound| match data.get(&"packed".into()) {
            Some(Tag::Long(value)) => Ok(*value as u64),
            _ => Err(AttachmentError::Decode),
        },
    }),
    copy_on_death: false,
    sync: false,
};

pub(crate) struct CrawlerPart;

impl EntityPart for CrawlerPart {
    fn register_goals(&self, goals: &mut GoalRegistrar<'_>) {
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
    const DATA: &'static AttachmentType<u64> = &CRAWLER_STATE;
}

pub(crate) fn mode(host: &dyn Host, entity: EntityRef) -> u8 {
    CrawlerPart::state(host, entity).unwrap_or(0) as u8 & 0b11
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
    let level = host.entity_level(entity)?;
    let origin = host.entity_position(entity)?;
    let mob_living = host.living(entity)?;
    let players = host.level_online_players(level)?;

    players
        .into_iter()
        .filter(|player| {
            host.player_is_spectator(*player) != Some(true)
                && host.player_is_creative(*player) != Some(true)
        })
        .filter_map(|player| {
            let target_entity = player.entity();
            let position = host.entity_position(target_entity)?;
            let living = host.living(target_entity)?;
            if host.living_alive(living) != Some(true)
                || host.living_has_line_of_sight(mob_living, target_entity) != Some(true)
            {
                return None;
            }
            let distance = distance_squared(origin, position);
            (distance <= 160.0 * 160.0).then_some((distance, living, position))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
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
        if mode(cx.host(), cx.mob().entity()) != 2 {
            if let Some((_, _, position)) =
                nearest_visible_player(cx.host(), cx.mob().entity())
            {
                cx.look_at([position[0], position[1] + 1.35, position[2]]);
            }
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
            && cx.host().mob_target(cx.mob()).is_some()
    }

    fn can_continue(&mut self, cx: &mut GoalContext<'_>) -> bool {
        self.can_use(cx)
    }

    fn tick(&mut self, cx: &mut GoalContext<'_>) {
        let Some(target) = cx.host().mob_target(cx.mob()) else {
            return;
        };
        let Some(position) = cx.host().entity_position(target.entity()) else {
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
            if cx.host().mob_target(cx.mob()).is_some() {
                let _ = cx.set_target(None);
            }
            self.lost_sight_ticks = 0;
            return;
        }

        let current = cx.host().mob_target(cx.mob());
        if let Some(target) = current {
            let host = cx.host();
            let mob_entity = cx.mob().entity();
            let mob_position = host.entity_position(mob_entity);
            let target_position = host.entity_position(target.entity());
            let mob_living = host.living(mob_entity);
            let valid_distance = mob_position.zip(target_position).is_some_and(|(mob, target)| {
                distance_squared(mob, target) <= 160.0 * 160.0
            });
            let alive = host.living_alive(target) == Some(true);
            let visible = mob_living.is_some_and(|living| {
                host.living_has_line_of_sight(living, target.entity()) == Some(true)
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
    let _ = r.entity_part_with_state("happy:mystical_steve", CrawlerPart);
}
