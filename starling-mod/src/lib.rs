//! Happy — native Starling/Horizon port of the Mystical Steve entity.
//!
//! The Java/Fabric implementation remains in the repository as the behavior reference.
//! Port code is added only against the pinned Horizon 26.3 SDK.

pub mod animation;
mod crawler_ai;
mod model;
mod animation_data;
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

    fn entity_size(
        &self,
        host: &dyn mod_api::Host,
        event: &mut mod_api::EntitySizeEvent<'_>,
    ) {
        let is_happy = host
            .entity_kind(event.entity)
            .and_then(mod_api::__private::entity_type_key_id)
            .is_some_and(|id| id == "happy:mystical_steve");
        if is_happy {
            event.size[0] = 1.0;
            event.size[1] = 2.25;
            event.size[2] = 2.0;
        }
    }
}
