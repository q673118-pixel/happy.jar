package dev.q673118.stevecrawler.client;

import dev.q673118.stevecrawler.vfx.GlitchVfxPayload;
import net.fabricmc.fabric.api.client.networking.v1.ClientPlayNetworking;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.Identifier;
import net.minecraft.sounds.SoundEvent;
import net.minecraft.client.Minecraft;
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

    private GlitchVfxClient() {}

    public static void initialize() {
        ClientPlayNetworking.registerGlobalReceiver(GlitchVfxPayload.TYPE,
                (payload, context) -> playSound(context.client()));
    }

    private static void playSound(Minecraft client) {
        if (client.player == null || client.level == null) return;
        String id = SOUND_IDS[RANDOM.nextInt(SOUND_IDS.length)];
        SoundEvent sound = BuiltInRegistries.SOUND_EVENT.getValue(
                Identifier.fromNamespaceAndPath("minecraft", id));
        if (sound != null) {
            client.player.playSound(sound, 0.75F, 0.82F + RANDOM.nextFloat() * 0.36F);
        }
    }
}
