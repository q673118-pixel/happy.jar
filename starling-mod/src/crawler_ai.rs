//! Native entity part and chase goal for the custom Mystical Steve mob.

use mod_api::{
    self, EntityPart, Goal, GoalContext, GoalFlags, GoalRegistrar, Host, Registrar,
};

struct CrawlerPart;
#[derive(Default)]
struct AcquirePlayerGoal {
    selected: Option<mod_api::LivingRef>,
}

impl AcquirePlayerGoal {
    const RANGE_SQUARED: f64 = 150.0 * 150.0;

    fn distance_squared(a: [f64; 3], b: [f64; 3]) -> f64 {
        let dx = a[0] - b[0];
        let dy = a[1] - b[1];
        let dz = a[2] - b[2];
        dx * dx + dy * dy + dz * dz
    }

    fn target_in_range(cx: &GoalContext<'_>, target: mod_api::LivingRef) -> bool {
        let host = cx.host();
        let Some(mob_pos) = host.entity_position(cx.mob().entity()) else {
            return false;
        };
        let Some(target_pos) = host.entity_position(target.entity()) else {
            return false;
        };
        host.living_alive(target) == Some(true)
            && Self::distance_squared(mob_pos, target_pos) <= Self::RANGE_SQUARED
    }
}

impl Goal for AcquirePlayerGoal {
    fn flags(&self) -> GoalFlags {
        GoalFlags::TARGET
    }

    fn can_use(&mut self, cx: &mut GoalContext<'_>) -> bool {
        let host = cx.host();
        if host.mob_target(cx.mob()).is_some() {
            self.selected = None;
            return false;
        }

        let Some(level) = host.entity_level(cx.mob().entity()) else {
            return false;
        };
        let Some(origin) = host.entity_position(cx.mob().entity()) else {
            return false;
        };
        let Some(players) = host.level_online_players(level) else {
            return false;
        };

        self.selected = players
            .into_iter()
            .filter(|player| {
                host.player_is_spectator(*player) != Some(true)
                    && host.player_is_creative(*player) != Some(true)
            })
            .filter_map(|player| {
                let entity = player.entity();
                let position = host.entity_position(entity)?;
                let living = host.living(entity)?;
                let distance = Self::distance_squared(origin, position);
                (distance <= Self::RANGE_SQUARED
                    && host.living_alive(living) == Some(true))
                    .then_some((distance, living))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, living)| living);

        self.selected.is_some()
    }

    fn can_continue(&mut self, cx: &mut GoalContext<'_>) -> bool {
        cx.host()
            .mob_target(cx.mob())
            .is_some_and(|target| Self::target_in_range(cx, target))
    }

    fn start(&mut self, cx: &mut GoalContext<'_>) {
        if let Some(target) = self.selected.take() {
            let _ = cx.set_target(Some(target));
        }
    }

    fn stop(&mut self, cx: &mut GoalContext<'_>) {
        let current = cx.host().mob_target(cx.mob());
        if current.is_some_and(|target| !Self::target_in_range(cx, target)) {
            let _ = cx.set_target(None);
        }
        self.selected = None;
    }

    fn requires_update_every_tick(&self) -> bool {
        true
    }

    fn is_interruptable(&self) -> bool {
        false
    }

    fn name(&self) -> &'static str {
        "happy:acquire_player_150"
    }
}


#[mod_api::horizon_part]
impl EntityPart for CrawlerPart {
    fn register_goals(&self, goals: &mut GoalRegistrar<'_>) {
        // Highest movement/look priority: while a target exists, vanilla wander/look
        // goals cannot redirect the crawler away from its current target.
        goals.add_target_goal(0, AcquirePlayerGoal::default());
        goals.add_goal(0, CrawlerHuntGoal::default());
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
        let host = cx.host();
        host.entity_position(cx.mob().entity())
    }

    fn distance_squared(a: [f64; 3], b: [f64; 3]) -> f64 {
        let dx = a[0] - b[0];
        let dy = a[1] - b[1];
        let dz = a[2] - b[2];
        dx * dx + dy * dy + dz * dz
    }

    fn should_repath(&self, target: [f64; 3]) -> bool {
        self.last_target_position.is_none_or(|last| {
            Self::distance_squared(last, target) >= 1.0
        })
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
        Self::distance_squared(target, mob) > 12.25
    }

    fn can_continue(&mut self, cx: &mut GoalContext<'_>) -> bool {
        let (Some(target), Some(mob)) =
            (Self::target_position(cx), Self::mob_position(cx))
        else {
            return false;
        };
        Self::distance_squared(target, mob) > 12.25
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

        // Aim at the target's upper body, not the path node.
        cx.look_at([target[0], target[1] + 1.25, target[2]]);

        if self.repath_cooldown > 0 {
            self.repath_cooldown -= 1;
        }

        if self.repath_cooldown == 0 || self.should_repath(target) {
            // Let Horizon's native navigator route around terrain. Replanning is
            // throttled to avoid the corner-pivoting loop seen in the Java version.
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
    r.entity_part("happy:mystical_steve", CrawlerPart);
}
