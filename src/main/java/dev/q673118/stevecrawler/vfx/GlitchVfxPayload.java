package dev.q673118.stevecrawler.vfx;

import dev.q673118.stevecrawler.SteveCrawlerMod;
import net.minecraft.network.RegistryFriendlyByteBuf;
import net.minecraft.network.codec.ByteBufCodecs;
import net.minecraft.network.codec.StreamCodec;
import net.minecraft.network.protocol.common.custom.CustomPacketPayload;
import net.minecraft.resources.Identifier;

public record GlitchVfxPayload(int variant) implements CustomPacketPayload {
    public static final Type<GlitchVfxPayload> TYPE =
            new Type<>(Identifier.fromNamespaceAndPath(SteveCrawlerMod.MOD_ID, "glitch_vfx"));
    public static final StreamCodec<RegistryFriendlyByteBuf, GlitchVfxPayload> CODEC =
            StreamCodec.composite(ByteBufCodecs.VAR_INT, GlitchVfxPayload::variant,
                    GlitchVfxPayload::new);

    @Override
    public Type<? extends CustomPacketPayload> type() {
        return TYPE;
    }
}
