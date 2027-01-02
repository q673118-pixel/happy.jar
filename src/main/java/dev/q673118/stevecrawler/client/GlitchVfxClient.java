package dev.q673118.stevecrawler.client;

import dev.q673118.stevecrawler.mixin.client.GameRendererInvoker;
import dev.q673118.stevecrawler.vfx.GlitchVfxPayload;
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientTickEvents;
import net.fabricmc.fabric.api.client.networking.v1.ClientPlayConnectionEvents;
import net.fabricmc.fabric.api.client.networking.v1.ClientPlayNetworking;
import net.minecraft.client.Minecraft;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.Identifier;
import net.minecraft.sounds.SoundEvent;
import net.minecraft.util.RandomSource;

public final class GlitchVfxClient {
    private static final RandomSource RANDOM = RandomSource.create();
    private static final String[] SOUND_IDS = {
            "entity.enderman.teleport",
            "block.portal.ambient",
            "block.respawn_anchor.charge",
            "block.amethyst_block.chime",
            "block.sculk_sensor.clicking"
    };

    private static int effectTicks;
    private static Identifier previousEffect;

    private GlitchVfxClient() {}

    public static void initialize() {
        ClientPlayNetworking.registerGlobalReceiver(GlitchVfxPayload.TYPE,
                (payload, context) -> trigger(context.client(), payload.variant()));
        ClientTickEvents.END_CLIENT_TICK.register(GlitchVfxClient::tick);
        ClientPlayConnectionEvents.DISCONNECT.register((handler, client) -> reset(client));
    }

    public static boolean isActive() {
        return effectTicks > 0;
    }

    private static void trigger(Minecraft client, int variant) {
        if (client.player == null || client.level == null || client.gameRenderer == null) return;

        if (effectTicks <= 0) {
            Identifier active = client.gameRenderer.currentPostEffect();
            previousEffect = active != null && !active.getNamespace().equals("stevecrawler")
                    ? active : null;
            if (BodycamConfig.isBodycamEnabled()) {
                previousEffect = Identifier.fromNamespaceAndPath("stevecrawler", "bodycam");
            }
        }

        int safeVariant = Math.floorMod(variant, 5);
        Identifier effect = Identifier.fromNamespaceAndPath("stevecrawler", "glitch_" + safeVariant);
        ((GameRendererInvoker) client.gameRenderer).happy$setPostEffect(effect);
        effectTicks = 10;

        String soundId = SOUND_IDS[RANDOM.nextInt(SOUND_IDS.length)];
        SoundEvent sound = BuiltInRegistries.SOUND_EVENT.getValue(
                Identifier.fromNamespaceAndPath("minecraft", soundId));
        if (sound != null) {
            client.player.playSound(sound, 0.72F, 0.82F + RANDOM.nextFloat() * 0.36F);
        }
    }

    private static void tick(Minecraft client) {
        if (effectTicks <= 0) return;
        effectTicks--;
        if (effectTicks == 0 && client.gameRenderer != null) {
            if (previousEffect != null) {
                ((GameRendererInvoker) client.gameRenderer).happy$setPostEffect(previousEffect);
            } else {
                client.gameRenderer.clearPostEffect();
            }
            previousEffect = null;
        }
    }

    private static void reset(Minecraft client) {
        effectTicks = 0;
        previousEffect = null;
        if (client.gameRenderer != null) client.gameRenderer.clearPostEffect();
    }
}
