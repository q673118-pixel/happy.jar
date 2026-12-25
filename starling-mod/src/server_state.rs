//! Server-authoritative NORMAL → WATCHING → TRANSFORMING → CRAWLER state.

use crate::{client_state::VisualState, crawler_ai::CrawlerPart};
use mod_api::{
    EntityPartState, EntityRef, GameMode, Host, PayloadBytes, PayloadId, PlayerRef, ServerHost,
};
use core::ops::ControlFlow;

const WATCH_RANGE_SQUARED: f64 = 160.0 * 160.0;
const TRANSFORM_RANGE_SQUARED: f64 = 10.0 * 10.0;
const TRACKING_RANGE_SQUARED: f64 = 128.0 * 128.0;
const MODE_MASK: u64 = 0b11;
const VARIANT_BIT: u64 = 1 << 2;
const LOST_SIGHT_SHIFT: u32 = 3;
const LOST_SIGHT_MASK: u64 = 0x7f;
const START_TICK_SHIFT: u32 = 10;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct PersistedState {
    mode: u8,
    variant: bool,
    lost_sight_ticks: u8,
    start_tick: u32,
}

fn unpack(raw: u64) -> PersistedState {
    PersistedState {
        mode: (raw & MODE_MASK) as u8,
        variant: raw & VARIANT_BIT != 0,
        lost_sight_ticks: ((raw >> LOST_SIGHT_SHIFT) & LOST_SIGHT_MASK) as u8,
        start_tick: (raw >> START_TICK_SHIFT) as u32,
    }
}

fn pack(state: PersistedState) -> u64 {
    (u64::from(state.start_tick) << START_TICK_SHIFT)
        | ((u64::from(state.lost_sight_ticks) & LOST_SIGHT_MASK) << LOST_SIGHT_SHIFT)
        | (u64::from(state.variant) << 2)
        | u64::from(state.mode & 0b11)
}

fn visual(state: PersistedState, tick: u64) -> VisualState {
    VisualState {
        mode: state.mode,
        variant: state.variant,
        start_tick: state.start_tick,
        server_tick: tick as u32,
    }
}

fn distance_squared(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    dx * dx + dy * dy + dz * dz
}

fn nearest_visible_player_distance(host: &dyn Host, entity: EntityRef) -> Option<f64> {
    let level = entity.level(host)?;
    let origin = entity.position(host)?;
    let eye = entity.eye_position(host)?;
    let mut nearest: Option<f64> = None;
    let _ = level.visit_online_players(host, &mut |player| {
        if player.game_mode(host) == Some(GameMode::Survival) {
            let target = player.entity();
            if let (Some(position), Some(target_eye), Some(living)) = (
                target.position(host),
                target.eye_position(host),
                host.living(target),
            ) {
                if living.alive(host) == Some(true)
                    && level.line_of_sight(host, eye, target_eye) == Some(true)
                {
                    let distance = distance_squared(origin, position);
                    if distance <= WATCH_RANGE_SQUARED
                        && nearest.is_none_or(|current| distance < current)
                    {
                        nearest = Some(distance);
                    }
                }
            }
        }
        ControlFlow::Continue(())
    });
    nearest
}

fn encode(entity: EntityRef, state: VisualState, tick: u64) -> PayloadBytes {
    let mut bytes = Vec::with_capacity(18);
    bytes.extend_from_slice(b"HPS1");
    bytes.extend_from_slice(&entity.id().to_le_bytes());
    bytes.push(state.mode);
    bytes.push(u8::from(state.variant));
    bytes.extend_from_slice(&state.start_tick.to_le_bytes());
    bytes.extend_from_slice(&(tick as u32).to_le_bytes());
    PayloadBytes(bytes)
}

fn send_to_player(
    host: &mut dyn ServerHost,
    entity: EntityRef,
    player: PlayerRef,
    state: VisualState,
    tick: u64,
) {
    let id = PayloadId("happy:visual_state".into());
    let _ = player.send_payload(host, &id, encode(entity, state, tick));
}

pub(crate) fn send_to_tracking_player(
    host: &mut dyn ServerHost,
    entity: EntityRef,
    player: PlayerRef,
) {
    let Some(part) = crate::crawler_ai::part() else {
        return;
    };
    let Ok(raw) = part.state(host, entity, |value| *value) else {
        return;
    };
    let tick = entity.tick_count(host).unwrap_or(0).max(0) as u64;
    send_to_player(host, entity, player, visual(unpack(raw), tick), tick);
}

fn send_to_nearby(
    host: &mut dyn ServerHost,
    entity: EntityRef,
    state: VisualState,
    tick: u64,
) {
    let Some(level) = entity.level(host) else {
        return;
    };
    let Some(origin) = entity.position(host) else {
        return;
    };
    let mut players = Vec::new();
    if level.visit_online_players(host, &mut |player| {
        players.push(player);
        ControlFlow::Continue(())
    }).is_err() {
        return;
    }
    let id = PayloadId("happy:visual_state".into());
    for player in players {
        let Some(position) = player.entity().position(host) else {
            continue;
        };
        if distance_squared(origin, position) <= TRACKING_RANGE_SQUARED {
            let _ = player.send_payload(host, &id, encode(entity, state, tick));
        }
    }
}

pub(crate) fn tick(host: &mut dyn ServerHost, entity: EntityRef) {
    let tick = entity.tick_count(host).unwrap_or(0).max(0) as u64;
    let Some(part) = crate::crawler_ai::part() else {
        return;
    };
    let outcome = part.edit_state(host, entity, |host, _tx, raw| {
        let previous = unpack(*raw);
        let mut next = previous;
        let nearest = nearest_visible_player_distance(host, entity);

        match next.mode {
            // NORMAL: vanilla zombie strolling remains active until a visible
            // Survival player enters the original 160-block detection radius.
            0 => {
                if nearest.is_some() {
                    next.mode = 1;
                    next.lost_sight_ticks = 0;
                }
            }
            // WATCHING: remain stationary and face the visible player. If sight
            // is lost, keep watching for 40 ticks before returning to NORMAL.
            1 => {
                if let Some(distance) = nearest {
                    next.lost_sight_ticks = 0;
                    if distance <= TRANSFORM_RANGE_SQUARED {
                        next.mode = 2;
                        next.variant = (u128::from(entity.id()) + u128::from(tick)) & 1 != 0;
                        next.start_tick = tick as u32;
                    }
                } else {
                    next.lost_sight_ticks = next.lost_sight_ticks.saturating_add(1);
                    if next.lost_sight_ticks > 40 {
                        next.mode = 0;
                        next.lost_sight_ticks = 0;
                    }
                }
            }
            // TRANSFORMING: both clips have independent server-timed lengths.
            2 => {
                let duration = if next.variant { 236 } else { 208 };
                if tick.saturating_sub(u64::from(next.start_tick)) >= duration {
                    next.mode = 3;
                    next.lost_sight_ticks = 0;
                }
            }
            _ => {}
        }

        *raw = pack(next);
        (next != previous || tick % 100 == 0).then_some((visual(next, tick), tick))
    });

    if let Ok(Some((state, tick))) = outcome {
        send_to_nearby(host, entity, state, tick);
    }
}

pub(crate) fn is_happy_kind(kind: &str) -> bool {
    kind == "happy:mystical_steve"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packed_state_round_trips_every_field() {
        let state = PersistedState {
            mode: 2,
            variant: true,
            lost_sight_ticks: 39,
            start_tick: 0x1234_5678,
        };
        assert_eq!(unpack(pack(state)), state);
    }

    #[test]
    fn crawler_mode_is_three_and_does_not_alias_transform() {
        let state = PersistedState { mode: 3, ..PersistedState::default() };
        assert_eq!(unpack(pack(state)).mode, 3);
    }
}
