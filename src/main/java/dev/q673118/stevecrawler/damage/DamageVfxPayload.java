package dev.q673118.stevecrawler.damage;

import dev.q673118.stevecrawler.SteveCrawlerMod;
import net.minecraft.network.RegistryFriendlyByteBuf;
import net.minecraft.network.codec.ByteBufCodecs;
import net.minecraft.network.codec.StreamCodec;
import net.minecraft.network.protocol.common.custom.CustomPacketPayload;
import net.minecraft.resources.Identifier;

/** Server-to-client damage event. Positions are the entity's feet position. */
public record DamageVfxPayload(int kind, double x, double y, double z,
                               float intensity, float width, float height, int ticks)
        implements CustomPacketPayload {
    public static final int HIT = 0;
    public static final int DEATH = 1;

    public static final Type<DamageVfxPayload> TYPE =
            new Type<>(Identifier.fromNamespaceAndPath(SteveCrawlerMod.MOD_ID, "damage_vfx"));

    public static final StreamCodec<RegistryFriendlyByteBuf, DamageVfxPayload> CODEC = StreamCodec.composite(
            ByteBufCodecs.VAR_INT, DamageVfxPayload::kind,
            ByteBufCodecs.DOUBLE, DamageVfxPayload::x,
            ByteBufCodecs.DOUBLE, DamageVfxPayload::y,
            ByteBufCodecs.DOUBLE, DamageVfxPayload::z,
            ByteBufCodecs.FLOAT, DamageVfxPayload::intensity,
            ByteBufCodecs.FLOAT, DamageVfxPayload::width,
            ByteBufCodecs.FLOAT, DamageVfxPayload::height,
            ByteBufCodecs.VAR_INT, DamageVfxPayload::ticks,
            DamageVfxPayload::new);

    @Override
    public Type<? extends CustomPacketPayload> type() {
        return TYPE;
    }
}
