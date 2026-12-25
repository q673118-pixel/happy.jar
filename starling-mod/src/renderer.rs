//! First native renderer pass for Mystical Steve.
//! Coordinates are Horizon entity-local model texels (16 texels per block).
//! The original GeckoLib geometry remains the authoritative source for the full
//! bone hierarchy and will replace this coarse blockout in the next renderer pass.

use mod_api::{
    BlockEntityDrawContext, CubeFace, EntityRenderState, EntityRenderer,
};

struct MysticalSteveRenderer;

impl MysticalSteveRenderer {
    fn box_part(
        draw: &mut dyn BlockEntityDrawContext,
        from: [f32; 3],
        to: [f32; 3],
        uv: [f32; 4],
    ) {
        let face = Some(CubeFace::new("happy:entity/mystical_steve").with_uv(uv));
        let _ = draw.cube(from, to, [face; 6], 0xFFFFFF);
    }
}

impl EntityRenderer for MysticalSteveRenderer {
    fn submit(
        &self,
        entity: &EntityRenderState,
        draw: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {
        let body_yaw = entity.living.map_or(entity.yaw, |living| living.body_rot);
        draw.rotate_about([0.0, 1.0, 0.0], -body_yaw, [0.0; 3]);

        // A 16×36 pixel humanoid blockout. UV rectangles are read from the
        // matching regions of the 128×128 source texture.
        Self::box_part(draw, [-4.0, 28.0, -2.0], [4.0, 48.0, 2.0], [16.0, 16.0, 24.0, 36.0]);
        Self::box_part(draw, [-4.0, 48.0, -4.0], [4.0, 56.0, 4.0], [8.0, 8.0, 16.0, 16.0]);
        Self::box_part(draw, [-8.0, 28.0, -2.0], [-4.0, 48.0, 2.0], [40.0, 16.0, 44.0, 36.0]);
        Self::box_part(draw, [4.0, 28.0, -2.0], [8.0, 48.0, 2.0], [40.0, 16.0, 44.0, 36.0]);
        Self::box_part(draw, [-4.0, 0.0, -2.0], [0.0, 28.0, 2.0], [0.0, 16.0, 4.0, 44.0]);
        Self::box_part(draw, [0.0, 0.0, -2.0], [4.0, 28.0, 2.0], [0.0, 16.0, 4.0, 44.0]);

        Ok(())
    }
}

pub(crate) fn register(event: &mut mod_api::RegisterEntityRenderersEvent<'_>) {
    use std::sync::Arc;
    event.renderers.register(
        "happy:mystical_steve".into(),
        Arc::new(MysticalSteveRenderer),
    );
}
