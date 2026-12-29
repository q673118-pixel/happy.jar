package dev.q673118.stevecrawler.client;

import dev.q673118.stevecrawler.SteveCrawlerMod;
import dev.q673118.stevecrawler.entity.MysticalSteveEntity;
import net.minecraft.resources.Identifier;
import software.bernie.geckolib.model.GeoModel;
import software.bernie.geckolib.constant.DataTickets;
import software.bernie.geckolib.renderer.base.GeoRenderState;

/** Explicit GeckoLib 5 resource mapping for Mystical Steve. */
public final class MysticalSteveModel extends GeoModel<MysticalSteveEntity> {
    private static final Identifier NORMAL_MODEL =
            Identifier.fromNamespaceAndPath(SteveCrawlerMod.MOD_ID, "entity/mystical_steve");
    private static final Identifier DEATH_MODEL =
            Identifier.fromNamespaceAndPath(SteveCrawlerMod.MOD_ID, "entity/mystical_steve_death");
    private static final Identifier ANIMATIONS =
            Identifier.fromNamespaceAndPath(SteveCrawlerMod.MOD_ID, "entity/mystical_steve");
    private static final Identifier DEATH_ANIMATIONS =
            Identifier.fromNamespaceAndPath(SteveCrawlerMod.MOD_ID, "entity/mystical_steve_death");
    private static final Identifier NORMAL_TEXTURE =
            Identifier.fromNamespaceAndPath(SteveCrawlerMod.MOD_ID, "textures/entity/mystical_steve.png");
    private static final Identifier DEATH_TEXTURE =
            Identifier.fromNamespaceAndPath(SteveCrawlerMod.MOD_ID, "textures/entity/mystical_steve_death.png");

    @Override
    public Identifier getModelResource(GeoRenderState renderState) {
        return renderState.getOrDefaultGeckolibData(DataTickets.IS_DEAD_OR_DYING, false)
                ? DEATH_MODEL : NORMAL_MODEL;
    }

    @Override
    public Identifier getTextureResource(GeoRenderState renderState) {
        return renderState.getOrDefaultGeckolibData(DataTickets.IS_DEAD_OR_DYING, false)
                ? DEATH_TEXTURE : NORMAL_TEXTURE;
    }

    @Override
    public Identifier getAnimationResource(MysticalSteveEntity animatable) {
        return animatable.isDeadOrDying() ? DEATH_ANIMATIONS : ANIMATIONS;
    }
}
