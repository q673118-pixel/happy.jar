//! Happy — native Starling/Horizon port of the Mystical Steve entity.
//!
//! The Java/Fabric implementation remains in the repository as the behavior reference.
//! Port code is added only against the pinned Horizon 26.3 SDK.

use mod_api::{self, Hooks};

#[derive(Default)]
struct Happy;

#[mod_api::horizon_mod]
impl Hooks for Happy {}
