package dev.q673118.stevecrawler.client;

import dev.q673118.stevecrawler.SteveCrawlerMod;
import dev.q673118.stevecrawler.entity.MysticalSteveEntity;
import net.minecraft.resources.Identifier;
import software.bernie.geckolib.model.GeoModel;
import software.bernie.geckolib.constant.DataTickets;
import software.bernie.geckolib.constant.dataticket.DataTicket;
import software.bernie.geckolib.renderer.base.GeoRenderState;

/** Explicit GeckoLib 5 resource mapping for Mystical Steve. */
public final class MysticalSteveModel extends GeoModel<MysticalSteveEntity> {
    private static final DataTicket<Boolean> DEATH_SEQUENCE_ACTIVE =
            DataTicket.create("happy_death_sequence_active", Boolean.class);

    @Override
    public void addAdditionalStateData(MysticalSteveEntity animatable, Object relatedObject,
                                       GeoRenderState renderState) {
        renderState.addGeckolibData(DEATH_SEQUENCE_ACTIVE, animatable.isDeathSequenceActive());
    }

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
        return isDeathModel(renderState) ? DEATH_MODEL : NORMAL_MODEL;
    }

    @Override
    public Identifier getTextureResource(GeoRenderState renderState) {
        return isDeathModel(renderState) ? DEATH_TEXTURE : NORMAL_TEXTURE;
    }

    @Override
    public Identifier getAnimationResource(MysticalSteveEntity animatable) {
        return animatable.isDeathSequenceActive() || animatable.isDeadOrDying()
                ? DEATH_ANIMATIONS : ANIMATIONS;
    }

    private static boolean isDeathModel(GeoRenderState renderState) {
        return renderState.getOrDefaultGeckolibData(DataTickets.IS_DEAD_OR_DYING, false)
                || renderState.getOrDefaultGeckolibData(DEATH_SEQUENCE_ACTIVE, false);
    }
}
