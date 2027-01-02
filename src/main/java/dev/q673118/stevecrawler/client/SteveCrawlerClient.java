package dev.q673118.stevecrawler.client;

import dev.q673118.stevecrawler.client.DamageVfxClient;
import dev.q673118.stevecrawler.entity.ModEntities;
import dev.q673118.stevecrawler.client.GlitchVfxClient;
import net.fabricmc.api.ClientModInitializer;
import net.fabricmc.fabric.api.client.rendering.v1.EntityRendererRegistry;
import software.bernie.geckolib.renderer.GeoEntityRenderer;

public final class SteveCrawlerClient implements ClientModInitializer {
    @Override
    public void onInitializeClient() {
        DamageVfxClient.initialize();
        GlitchVfxClient.initialize();
        BodycamClient.initialize();
        EntityRendererRegistry.register(ModEntities.MYSTICAL_STEVE,
                context -> new GeoEntityRenderer<>(context, new MysticalSteveModel()));
    }
}
