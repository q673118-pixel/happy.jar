//! Client-side copy of server-authoritative visual mode updates.

use mod_api::ClientPacket;
use std::collections::HashMap;
use std::sync::{
    atomic::{AtomicU64, Ordering},
    Mutex, OnceLock,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct VisualState {
    /// 0 NORMAL, 1 WATCHING, 2 TRANSFORMING, 3 CRAWLER.
    pub mode: u8,
    pub variant: bool,
    pub start_tick: u32,
    pub server_tick: u32,
}

#[derive(Clone, Copy)]
struct Entry {
    state: VisualState,
    sequence: u64,
}

static STATES: OnceLock<Mutex<HashMap<u32, Entry>>> = OnceLock::new();
static SEQUENCE: AtomicU64 = AtomicU64::new(1);

fn states() -> &'static Mutex<HashMap<u32, Entry>> {
    STATES.get_or_init(|| Mutex::new(HashMap::new()))
}

pub(crate) fn get(entity_id: u32) -> VisualState {
    states()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .get(&entity_id)
        .map_or_else(VisualState::default, |entry| entry.state)
}

pub(crate) fn receive(packet: &ClientPacket) {
    let Some(payload) = &packet.custom_payload else {
        return;
    };
    if payload.channel != "happy:visual_state" {
        return;
    }
    let data = &payload.data;
    if data.len() != 18 || &data[0..4] != b"HPS1" {
        return;
    }

    let entity_id = u32::from_le_bytes([data[4], data[5], data[6], data[7]]);
    let mode = data[8];
    if mode > 3 {
        return;
    }
    let state = VisualState {
        mode,
        variant: data[9] != 0,
        start_tick: u32::from_le_bytes([data[10], data[11], data[12], data[13]]),
        server_tick: u32::from_le_bytes([data[14], data[15], data[16], data[17]]),
    };
    let sequence = SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let mut states = states()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    states.insert(entity_id, Entry { state, sequence });
    if states.len() > 2048 {
        let cutoff = sequence.saturating_sub(1024);
        states.retain(|_, entry| entry.sequence >= cutoff);
    }
}
