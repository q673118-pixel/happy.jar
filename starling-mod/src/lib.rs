//! Happy — native Starling/Horizon port of the Mystical Steve entity.
//!
//! The Java/Fabric implementation remains in the repository as the behavior reference.
//! Port code is added only against the pinned Horizon 26.3 SDK.

pub mod animation;
mod crawler_ai;
mod model;
mod renderer;

use mod_api::{self, Hooks, Registrar, RegistrationContext};

#[derive(Default)]
struct Happy;

#[mod_api::horizon_mod]
impl Hooks for Happy {
    fn register(&self, r: &mut dyn Registrar, _context: &RegistrationContext) {
        crawler_ai::register(r);
    }

    fn register_entity_renderers(
        &self,
        _context: &RegistrationContext,
        event: &mut mod_api::RegisterEntityRenderersEvent<'_>,
    ) {
        renderer::register(event);
    }
}
