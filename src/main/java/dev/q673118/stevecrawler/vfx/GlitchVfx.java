package dev.q673118.stevecrawler.vfx;

import net.fabricmc.fabric.api.networking.v1.PayloadTypeRegistry;
import net.fabricmc.fabric.api.networking.v1.ServerPlayNetworking;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.util.RandomSource;

public final class GlitchVfx {
    private static final RandomSource RANDOM = RandomSource.create();

    private GlitchVfx() {}

    public static void initialize() {
        PayloadTypeRegistry.playS2C().register(GlitchVfxPayload.TYPE, GlitchVfxPayload.CODEC);
    }

    public static void send(ServerPlayer player) {
        if (ServerPlayNetworking.canSend(player, GlitchVfxPayload.TYPE)) {
            ServerPlayNetworking.send(player, new GlitchVfxPayload(RANDOM.nextInt(5)));
        }
    }
}
