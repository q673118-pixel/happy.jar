//! Server-authoritative Steve → transformation → crawler state and visual sync.

use crate::{client_state::VisualState, crawler_ai::CrawlerPart};
use mod_api::{
    self, EntityPartState, EntityRef, Host, PayloadBytes, PayloadId, PlayerRef, ServerHost,
};

const WATCH_RANGE_SQUARED: f64 = 150.0 * 150.0;
const TRANSFORM_RANGE_SQUARED: f64 = 10.0 * 10.0;
const TRACKING_RANGE_SQUARED: f64 = 128.0 * 128.0;

fn unpack(raw: u64, server_tick: u64) -> VisualState {
    VisualState {
        mode: (raw & 0b11) as u8,
        variant: raw & 0b100 != 0,
        start_tick: (raw >> 3) as u32,
        server_tick: server_tick as u32,
    }
}

fn pack(state: VisualState) -> u64 {
    (u64::from(state.start_tick) << 3)
        | (u64::from(state.variant) << 2)
        | u64::from(state.mode & 0b11)
}

fn distance_squared(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    dx * dx + dy * dy + dz * dz
}

fn nearest_survival_player_distance(host: &dyn Host, entity: EntityRef) -> Option<f64> {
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
            (host.living_alive(living) == Some(true))
                .then_some(distance_squared(origin, position))
        })
        .min_by(f64::total_cmp)
}

fn encode(entity: EntityRef, state: VisualState, tick: u64) -> PayloadBytes {
    let mut bytes = Vec::with_capacity(14);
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
    let Ok(raw) = CrawlerPart::state(host, entity) else {
        return;
    };
    let tick = host.entity_tick_count(entity).unwrap_or(0).max(0) as u64;
    send_to_player(host, entity, player, unpack(raw, tick), tick);
}

fn send_to_nearby(
    host: &mut dyn ServerHost,
    entity: EntityRef,
    state: VisualState,
    tick: u64,
) {
    let (Some(level), Some(origin), Some(players)) = (
        host.entity_level(entity),
        host.entity_position(entity),
        host.entity_level(entity).and_then(|level| host.level_online_players(level)),
    ) else {
        return;
    };
    let _ = level;
    let id = PayloadId("happy:visual_state".into());
    let bytes = encode(entity, state, tick);
    for player in players {
        let Some(position) = host.entity_position(player.entity()) else {
            continue;
        };
        if distance_squared(origin, position) <= TRACKING_RANGE_SQUARED {
            let _ = player.send_payload(host, &id, bytes.clone());
        }
    }
}

pub(crate) fn tick(host: &mut dyn ServerHost, entity: EntityRef) {
    let outcome = CrawlerPart::edit_state(host, entity, |host, raw| {
        let tick = host.entity_tick_count(entity).unwrap_or(0).max(0) as u64;
        let previous = unpack(*raw, tick);
        let mut next = previous;

        match next.mode {
            0 => {
                if nearest_survival_player_distance(host, entity)
                    .is_some_and(|distance| distance <= TRANSFORM_RANGE_SQUARED)
                {
                    next.mode = 1;
                    next.variant = host
                        .entity_uuid(entity)
                        .unwrap_or(entity.id() as u128)
                        & 1
                        != 0;
                    next.start_tick = tick as u32;
                }
            }
            1 => {
                let duration = if next.variant { 236 } else { 208 };
                if tick.saturating_sub(u64::from(next.start_tick)) >= duration {
                    next.mode = 2;
                }
            }
            _ => {}
        }

        *raw = pack(next);
        (next != previous || tick % 100 == 0).then_some((next, tick))
    });

    if let Ok(Some((state, tick))) = outcome {
        send_to_nearby(host, entity, state, tick);
    }
}

pub(crate) fn is_happy_kind(kind: &str) -> bool {
    kind == "happy:mystical_steve"
}
