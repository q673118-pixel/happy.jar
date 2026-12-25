//! Server-authoritative animation state machine ported from SteveAnim.java.
//! This module has no Horizon API dependency and can be unit-tested independently.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Clip {
    #[allow(dead_code)]
    PoseSteve,
    SteveIdle,
    SteveStart,
    SteveWalk,
    SteveStop,
    Transform,
    CrawlerIdle,
    WalkStart,
    Walk,
    WalkStop,
    RunStart,
    WalkToRun,
    Run,
    RunToWalk,
    RunStop,
}

impl Clip {
    pub const fn id(self) -> u8 { self as u8 }

    pub const fn looping(self) -> bool {
        matches!(self, Self::PoseSteve | Self::SteveIdle | Self::SteveWalk
            | Self::CrawlerIdle | Self::Walk | Self::Run)
    }

    pub const fn crawler_clip(self) -> bool {
        matches!(self, Self::CrawlerIdle | Self::WalkStart | Self::Walk
            | Self::WalkStop | Self::RunStart | Self::WalkToRun
            | Self::Run | Self::RunToWalk | Self::RunStop)
    }

    pub const fn duration(self, second_variant: bool) -> u16 {
        match self {
            Self::PoseSteve => 20,
            Self::SteveStart => 6,
            Self::SteveStop => 12,
            Self::Transform if second_variant => 236,
            Self::Transform => 208,
            Self::WalkStart => 8,
            Self::WalkStop => 12,
            Self::RunStart => 8,
            Self::WalkToRun => 6,
            Self::RunToWalk => 8,
            Self::RunStop => 16,
            _ => 0,
        }
    }

    pub fn name(self, second_variant: bool) -> &'static str {
        if self == Self::Transform && second_variant {
            return "transform_2";
        }
        let base = match self {
            Self::PoseSteve => "pose_steve",
            Self::SteveIdle => "idle_steve",
            Self::SteveStart => "steve_walk_start",
            Self::SteveWalk => "walk_steve",
            Self::SteveStop => "steve_walk_stop",
            Self::Transform => "transform",
            Self::CrawlerIdle => "idle_crawler",
            Self::WalkStart => "walk_start",
            Self::Walk => "walk_crawler",
            Self::WalkStop => "walk_stop",
            Self::RunStart => "run_start",
            Self::WalkToRun => "walk_to_run",
            Self::Run => "run_crawler",
            Self::RunToWalk => "run_to_walk",
            Self::RunStop => "run_stop",
        };
        if second_variant && self.crawler_clip() {
            // The variant names are stored separately to keep this function const.
            return match self {
                Self::CrawlerIdle => "idle_crawler_2",
                Self::WalkStart => "walk_start_2",
                Self::Walk => "walk_crawler_2",
                Self::WalkStop => "walk_stop_2",
                Self::RunStart => "run_start_2",
                Self::WalkToRun => "walk_to_run_2",
                Self::Run => "run_crawler_2",
                Self::RunToWalk => "run_to_walk_2",
                Self::RunStop => "run_stop_2",
                _ => base,
            };
        }
        base
    }

    const fn is_transition(self) -> bool {
        !self.looping() && !matches!(self, Self::Transform)
    }

    const fn is_stationary(self) -> bool {
        matches!(self, Self::PoseSteve | Self::SteveIdle | Self::SteveStop
            | Self::CrawlerIdle | Self::WalkStop | Self::RunStop)
    }

    const fn is_run(self) -> bool {
        matches!(self, Self::Run | Self::RunStart | Self::WalkToRun | Self::RunToWalk)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnimationFrame {
    pub clip: Clip,
    pub name: &'static str,
    pub looping: bool,
    pub blend_ticks: u8,
    pub state_id: u8,
    pub locks_movement: bool,
    pub elapsed_ticks: u16,
}

#[derive(Debug, Clone)]
pub struct AnimationMachine {
    state: Clip,
    pending: Option<Clip>,
    ticks: u16,
    blend: u8,
    smoothed_speed: f64,
    second_variant: bool,
    lock_run_start: bool,
    movement_grace_ticks: u8,
    stationary_ticks: u8,
}

impl Default for AnimationMachine {
    fn default() -> Self {
        Self {
            state: Clip::SteveIdle,
            pending: None,
            ticks: 0,
            blend: 0,
            smoothed_speed: 0.0,
            second_variant: false,
            lock_run_start: false,
            movement_grace_ticks: 0,
            stationary_ticks: 0,
        }
    }
}

impl AnimationMachine {
    pub fn tick(
        &mut self,
        dx: f64,
        dz: f64,
        since_transform: Option<u64>,
        second_variant: bool,
        nearest_player_distance: f64,
    ) -> AnimationFrame {
        self.second_variant = second_variant;
        let instantaneous_speed = (dx * dx + dz * dz).sqrt() * 20.0;
        self.smoothed_speed += (instantaneous_speed - self.smoothed_speed) * 0.5;

        let physically_moving = self.smoothed_speed
            > if self.state.is_stationary() { 0.15 } else { 0.05 };
        if physically_moving {
            self.stationary_ticks = 0;
        } else {
            self.stationary_ticks = self.stationary_ticks.saturating_add(1);
        }

        let grace = self.movement_grace_ticks > 0;
        if grace {
            self.movement_grace_ticks -= 1;
        }
        let moving = physically_moving || grace;
        let running = self.smoothed_speed > if self.state.is_run() { 2.2 } else { 2.7 }
            || (grace && self.state == Clip::Run);
        let player_close = nearest_player_distance <= 10.0;

        if let Some(elapsed) = since_transform {
            if elapsed < u64::from(Clip::Transform.duration(second_variant)) {
                return self.enter(Clip::Transform, nearest_player_distance);
            }
            if self.state == Clip::Transform || !self.state.crawler_clip() {
                return self.enter(Clip::CrawlerIdle, nearest_player_distance);
            }
        }

        if self.state.is_transition() {
            self.ticks += 1;
            if self.ticks < self.state.duration(second_variant) {
                return self.frame();
            }
            let next = self.pending.take()
                .unwrap_or_else(|| Self::after_transition(self.state, moving, running));
            return self.enter(next, nearest_player_distance);
        }

        let next = match self.state {
            Clip::SteveIdle if moving => Clip::SteveStart,
            Clip::SteveWalk if !moving => Clip::SteveStop,
            Clip::CrawlerIdle if moving => {
                if player_close { Clip::Run }
                else if running { Clip::RunStart }
                else { Clip::WalkStart }
            }
            Clip::Walk if !moving && self.stationary_ticks >= 4 => Clip::WalkStop,
            Clip::Walk if moving && running => Clip::WalkToRun,
            Clip::Run if !moving && self.stationary_ticks >= 4 => Clip::RunStop,
            Clip::Run if moving && !running => Clip::RunToWalk,
            state => state,
        };

        if next == self.state { self.frame() }
        else { self.enter(next, nearest_player_distance) }
    }

    fn after_transition(completed: Clip, _moving: bool, _running: bool) -> Clip {
        match completed {
            Clip::SteveStart => Clip::SteveWalk,
            Clip::SteveStop => Clip::SteveIdle,
            Clip::WalkStart => Clip::Walk,
            Clip::WalkStop | Clip::RunStop => Clip::CrawlerIdle,
            Clip::RunStart | Clip::WalkToRun => Clip::Run,
            Clip::RunToWalk => Clip::Walk,
            other => other,
        }
    }

    fn enter(&mut self, next: Clip, nearest_player_distance: f64) -> AnimationFrame {
        if next != self.state {
            self.blend = Self::blend_ticks(self.state, next);
            self.state = next;
            self.ticks = 0;
            if matches!(next, Clip::Run | Clip::Walk) {
                self.movement_grace_ticks = 8;
                self.stationary_ticks = 0;
            }
            self.pending = match next {
                Clip::SteveStart => Some(Clip::SteveWalk),
                Clip::SteveStop => Some(Clip::SteveIdle),
                Clip::WalkStart => Some(Clip::Walk),
                Clip::WalkStop | Clip::RunStop => Some(Clip::CrawlerIdle),
                Clip::RunStart | Clip::WalkToRun => Some(Clip::Run),
                Clip::RunToWalk => Some(Clip::Walk),
                _ => None,
            };
            self.lock_run_start = next == Clip::RunStart && nearest_player_distance > 10.0;
        }
        self.frame()
    }

    fn frame(&self) -> AnimationFrame {
        let locks_movement = match self.state {
            Clip::Transform | Clip::WalkStart | Clip::WalkStop | Clip::RunStop => true,
            Clip::RunStart => self.lock_run_start,
            _ => false,
        };
        AnimationFrame {
            clip: self.state,
            name: self.state.name(self.second_variant),
            looping: self.state.looping(),
            blend_ticks: self.blend,
            state_id: self.state.id(),
            locks_movement,
            elapsed_ticks: self.ticks,
        }
    }

    #[cfg(test)]
    pub fn frame_for_state(state_id: u8, second_variant: bool) -> AnimationFrame {
        let state = match state_id {
            0 => Clip::PoseSteve, 1 => Clip::SteveIdle, 2 => Clip::SteveStart,
            3 => Clip::SteveWalk, 4 => Clip::SteveStop, 5 => Clip::Transform,
            6 => Clip::CrawlerIdle, 7 => Clip::WalkStart, 8 => Clip::Walk,
            9 => Clip::WalkStop, 10 => Clip::RunStart, 11 => Clip::WalkToRun,
            12 => Clip::Run, 13 => Clip::RunToWalk, 14 => Clip::RunStop,
            _ => Clip::SteveIdle,
        };
        let locks_movement = matches!(state,
            Clip::Transform | Clip::WalkStart | Clip::WalkStop | Clip::RunStart | Clip::RunStop);
        AnimationFrame {
            clip: state,
            name: state.name(second_variant),
            looping: state.looping(),
            blend_ticks: if state == Clip::Transform { 0 } else { 2 },
            state_id: state.id(),
            locks_movement,
            elapsed_ticks: 0,
        }
    }

    fn blend_ticks(from: Clip, to: Clip) -> u8 {
        match to {
            Clip::Transform => 0,
            Clip::Run | Clip::RunStart | Clip::WalkToRun => 1,
            Clip::SteveStop | Clip::WalkStop | Clip::RunStop => 2,
            Clip::SteveIdle | Clip::CrawlerIdle => if from == Clip::Transform { 0 } else { 2 },
            Clip::SteveWalk | Clip::Walk | Clip::WalkStart => 2,
            _ => 1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transform_finishes_in_crawler_idle() {
        let mut machine = AnimationMachine::default();
        let during = machine.tick(0.0, 0.0, Some(0), false, 20.0);
        assert_eq!(during.clip, Clip::Transform);
        let after = machine.tick(0.0, 0.0, Some(208), false, 20.0);
        assert_eq!(after.clip, Clip::CrawlerIdle);
        assert_eq!(after.name, "idle_crawler");
    }

    #[test]
    fn second_variant_uses_variant_specific_crawler_clips() {
        let frame = AnimationMachine::frame_for_state(Clip::CrawlerIdle.id(), true);
        assert_eq!(frame.name, "idle_crawler_2");
        let transform = AnimationMachine::default().tick(0.0, 0.0, Some(0), true, 20.0);
        assert_eq!(transform.name, "transform_2");
    }

    #[test]
    fn steve_start_transitions_to_steve_walk() {
        let mut machine = AnimationMachine::default();
        let first = machine.tick(0.2, 0.0, None, false, 100.0);
        assert_eq!(first.clip, Clip::SteveStart);
        for _ in 0..7 { machine.tick(0.2, 0.0, None, false, 100.0); }
        assert_eq!(machine.frame().clip, Clip::SteveWalk);
    }
}
