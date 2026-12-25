//! Happy — native Starling/Sunrise port of the Mystical Steve entity.

mod animation;
mod animation_data;
mod client_state;
#[cfg(not(target_arch = "wasm32"))]
mod crawler_ai;
mod model;
mod renderer;
#[cfg(not(target_arch = "wasm32"))]
mod server_state;

use mod_api::{self, ClientHost, Hooks, PayloadId, Registrar, RegistrationContext, ServerHost};

#[derive(Default)]
struct Happy;

#[mod_api::sunrise_mod]
impl Hooks for Happy {
    fn register(&self, r: &mut dyn Registrar, _context: &RegistrationContext) {
        #[cfg(not(target_arch = "wasm32"))]
        crawler_ai::register(r);
        let mut handlers = r.payload_handlers();
        let mut payloads = handlers.registrar("1");
        payloads.play_raw(PayloadId("happy:visual_state".into()), None);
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
        let is_happy = event.entity
            .kind(host)
            .and_then(mod_api::__private::entity_type_key_id)
            .is_some_and(|id| id == "happy:mystical_steve");
        if is_happy {
            event.size[0] = 1.0;
            event.size[1] = 2.25;
            event.size[2] = 2.0;
        }
    }

    fn entity_tick_post(
        &self,
        host: mod_api::HostSide<'_>,
        _dimension: &str,
        entity_id: u32,
        kind: &str,
    ) {
        #[cfg(not(target_arch = "wasm32"))]
        if let mod_api::HostSide::Server(host) = host {
            if server_state::is_happy_kind(kind)
                && let Some(entity) = host.entity(entity_id)
            {
                server_state::tick(host, entity);
            }
        }
    }

    fn player_start_tracking(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::PlayerStartTrackingEvent<'_>,
    ) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            if server_state::is_happy_kind(event.kind)
                && let (Some(entity), Some(player)) =
                    (host.entity(event.entity), host.player(event.player))
            {
                server_state::send_to_tracking_player(host, entity, player);
            }
        }
    }

    fn client_packet(
        &self,
        _host: &mut dyn ClientHost,
        event: &mut mod_api::ClientPacketEvent<'_>,
    ) {
        client_state::receive(event.packet);
    }
}
