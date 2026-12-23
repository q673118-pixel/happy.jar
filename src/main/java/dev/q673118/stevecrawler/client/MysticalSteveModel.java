package dev.q673118.stevecrawler.client;

import dev.q673118.stevecrawler.SteveCrawlerMod;
import dev.q673118.stevecrawler.entity.MysticalSteveEntity;
import net.minecraft.resources.Identifier;
import software.bernie.geckolib.model.GeoModel;
import software.bernie.geckolib.renderer.base.GeoRenderState;

/** Explicit GeckoLib 5 resource mapping for Mystical Steve. */
public final class MysticalSteveModel extends GeoModel<MysticalSteveEntity> {
    private static final Identifier MODEL =
            Identifier.fromNamespaceAndPath(SteveCrawlerMod.MOD_ID, "entity/mystical_steve");
    private static final Identifier ANIMATIONS =
            Identifier.fromNamespaceAndPath(SteveCrawlerMod.MOD_ID, "entity/mystical_steve");
    private static final Identifier TEXTURE =
            Identifier.fromNamespaceAndPath(SteveCrawlerMod.MOD_ID, "textures/entity/mystical_steve.png");

    @Override
    public Identifier getModelResource(GeoRenderState renderState) {
        return MODEL;
    }

    @Override
    public Identifier getTextureResource(GeoRenderState renderState) {
        return TEXTURE;
    }

    @Override
    public Identifier getAnimationResource(MysticalSteveEntity animatable) {
        return ANIMATIONS;
    }
}
