package dev.q673118.stevecrawler.client;

import dev.q673118.stevecrawler.SteveCrawlerMod;
import dev.q673118.stevecrawler.entity.MysticalSteveEntity;
import net.minecraft.resources.Identifier;
import software.bernie.geckolib.model.GeoModel;

/**
 * GeckoLib model mapping. The original Steve/Crawler geometry is used for every state.
 */
public final class MysticalSteveModel extends GeoModel<MysticalSteveEntity> {
    private static final Identifier MODEL =
            Identifier.fromNamespaceAndPath(SteveCrawlerMod.MOD_ID, "entity/mystical_steve");
    private static final Identifier ANIMATIONS =
            Identifier.fromNamespaceAndPath(SteveCrawlerMod.MOD_ID, "entity/mystical_steve");
    private static final Identifier TEXTURE =
            Identifier.fromNamespaceAndPath(SteveCrawlerMod.MOD_ID, "textures/entity/mystical_steve_death.png");

    @Override
    public Identifier getModelResource(software.bernie.geckolib.renderer.base.GeoRenderState renderState) {
        return MODEL;
    }

    @Override
    public Identifier getTextureResource(software.bernie.geckolib.renderer.base.GeoRenderState renderState) {
        return TEXTURE;
    }

    @Override
    public Identifier getAnimationResource(MysticalSteveEntity animatable) {
        return ANIMATIONS;
    }
}
