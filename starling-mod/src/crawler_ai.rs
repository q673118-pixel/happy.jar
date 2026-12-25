//! Entity-part state, player watching, target control and crawler pursuit.

use mod_api::{
    self, AttachmentCodec, AttachmentError, AttachmentType, Compound, EntityPart,
    EntityPartState, EntityRef, Goal, GoalContext, GoalFlags, GoalRegistrar, Host,
    LivingRef, Registrar, Tag,
};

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
        // Keep vanilla target goals from acquiring players before the transformation.
        goals.add_target_goal(0, TargetControlGoal);
        // Steve watches nearby survival players without walking; during transformation
        // the same goal keeps the entity stationary even if the player moves away.
        goals.add_goal(0, SteveControlGoal);
        goals.add_goal(0, CrawlerHuntGoal::default());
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

fn nearest_player(
    host: &dyn Host,
    entity: EntityRef,
) -> Option<(f64, LivingRef, [f64; 3])> {
    let level = host.entity_level(entity)?;
    let origin = host.entity_position(entity)?;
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
            if host.living_alive(living) != Some(true) {
                return None;
            }
            Some((distance_squared(origin, position), living, position))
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
            || (current_mode == 0 && nearest_player(cx.host(), cx.mob().entity()).is_some())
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
        if let Some((_, _, position)) = nearest_player(cx.host(), cx.mob().entity()) {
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

struct TargetControlGoal;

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

    fn start(&mut self, cx: &mut GoalContext<'_>) {
        self.tick(cx);
    }

    fn stop(&mut self, cx: &mut GoalContext<'_>) {
        let _ = cx.set_target(None);
    }

    fn tick(&mut self, cx: &mut GoalContext<'_>) {
        if mode(cx.host(), cx.mob().entity()) != 2 {
            if cx.host().mob_target(cx.mob()).is_some() {
                let _ = cx.set_target(None);
            }
            return;
        }

        let current = cx.host().mob_target(cx.mob());
        let current_is_valid = current.is_some_and(|target| {
            let host = cx.host();
            let mob_position = host.entity_position(cx.mob().entity());
            let target_position = host.entity_position(target.entity());
            host.living_alive(target) == Some(true)
                && mob_position.zip(target_position).is_some_and(|(mob, target)| {
                    distance_squared(mob, target) <= 150.0 * 150.0
                })
        });
        if current_is_valid {
            return;
        }

        let target = nearest_player(cx.host(), cx.mob().entity()).map(|(_, living, _)| living);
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

#[derive(Default)]
struct CrawlerHuntGoal {
    repath_cooldown: u8,
    last_target_position: Option<[f64; 3]>,
}

impl CrawlerHuntGoal {
    fn target_position(cx: &GoalContext<'_>) -> Option<[f64; 3]> {
        let host = cx.host();
        let target = host.mob_target(cx.mob())?;
        host.entity_position(target.entity())
    }

    fn mob_position(cx: &GoalContext<'_>) -> Option<[f64; 3]> {
        cx.host().entity_position(cx.mob().entity())
    }

    fn should_repath(&self, target: [f64; 3]) -> bool {
        self.last_target_position
            .is_none_or(|last| distance_squared(last, target) >= 1.0)
    }
}

impl Goal for CrawlerHuntGoal {
    fn flags(&self) -> GoalFlags {
        GoalFlags::MOVE.union(GoalFlags::LOOK)
    }

    fn can_use(&mut self, cx: &mut GoalContext<'_>) -> bool {
        let (Some(target), Some(mob)) =
            (Self::target_position(cx), Self::mob_position(cx))
        else {
            return false;
        };
        distance_squared(target, mob) > 12.25
    }

    fn can_continue(&mut self, cx: &mut GoalContext<'_>) -> bool {
        let (Some(target), Some(mob)) =
            (Self::target_position(cx), Self::mob_position(cx))
        else {
            return false;
        };
        distance_squared(target, mob) > 12.25
    }

    fn start(&mut self, cx: &mut GoalContext<'_>) {
        self.repath_cooldown = 0;
        self.last_target_position = None;
        if let Some(target) = Self::target_position(cx) {
            let _ = cx.move_to(target, 1.25);
            self.last_target_position = Some(target);
            self.repath_cooldown = 5;
        }
    }

    fn stop(&mut self, cx: &mut GoalContext<'_>) {
        cx.stop_navigation();
        self.repath_cooldown = 0;
        self.last_target_position = None;
    }

    fn tick(&mut self, cx: &mut GoalContext<'_>) {
        let Some(target) = Self::target_position(cx) else {
            cx.stop_navigation();
            return;
        };
        cx.look_at([target[0], target[1] + 1.25, target[2]]);

        if self.repath_cooldown > 0 {
            self.repath_cooldown -= 1;
        }
        if self.repath_cooldown == 0 || self.should_repath(target) {
            let _ = cx.move_to(target, 1.25);
            self.last_target_position = Some(target);
            self.repath_cooldown = 5;
        }
    }

    fn requires_update_every_tick(&self) -> bool {
        true
    }

    fn is_interruptable(&self) -> bool {
        false
    }

    fn name(&self) -> &'static str {
        "happy:crawler_hunt"
    }
}

pub(crate) fn register(r: &mut dyn Registrar) {
    let _ = r.entity_part_with_state("happy:mystical_steve", CrawlerPart);
}
