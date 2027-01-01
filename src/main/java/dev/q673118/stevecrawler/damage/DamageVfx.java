package dev.q673118.stevecrawler.damage;

import net.fabricmc.fabric.api.entity.event.v1.ServerLivingEntityEvents;
import net.fabricmc.fabric.api.networking.v1.PayloadTypeRegistry;
import net.fabricmc.fabric.api.networking.v1.ServerPlayNetworking;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.util.Mth;
import net.minecraft.world.entity.LivingEntity;

/** Server side of the damage VFX system: turns damage and death into small events. */
public final class DamageVfx {
    private static final double SEND_RANGE = 64.0D;
    private static final int MAX_EVENTS_PER_TICK = 8;

    private static long budgetTick = Long.MIN_VALUE;
    private static int eventsThisTick;

    private DamageVfx() {}

    public static void initialize() {
        PayloadTypeRegistry.clientboundPlay().register(DamageVfxPayload.TYPE, DamageVfxPayload.CODEC);

        ServerLivingEntityEvents.AFTER_DAMAGE.register((entity, source, baseDamage, damageTaken, blocked) -> {
            if (blocked || damageTaken <= 0.0F || !(entity.level() instanceof ServerLevel level)) {
                return;
            }
            DamageVfxHandler handler = DamageVfxRegistry.find(entity);
            float share = damageTaken / Math.max(1.0F, entity.getMaxHealth());
            float intensity = (0.6F + 2.0F * share) * handler.intensityScale(entity);
            send(level, entity, DamageVfxPayload.HIT, intensity, 0);
        });

        ServerLivingEntityEvents.AFTER_DEATH.register((entity, source) -> {
            if (!(entity.level() instanceof ServerLevel level)) {
                return;
            }
            DamageVfxHandler handler = DamageVfxRegistry.find(entity);
            if (!handler.dispatchesOwnDeath()) {
                send(level, entity, DamageVfxPayload.DEATH,
                        handler.intensityScale(entity), handler.deathFallTicks(entity));
            }
        });
    }

    /** Called by entities that fake their death and keep the body alive for an animation. */
    public static void onDeathSequence(LivingEntity entity) {
        if (!(entity.level() instanceof ServerLevel level)) {
            return;
        }
        DamageVfxHandler handler = DamageVfxRegistry.find(entity);
        send(level, entity, DamageVfxPayload.DEATH,
                handler.intensityScale(entity), handler.deathFallTicks(entity));
    }

    private static void send(ServerLevel level, LivingEntity entity, int kind, float intensity, int ticks) {
        long now = level.getGameTime();
        if (now != budgetTick) {
            budgetTick = now;
            eventsThisTick = 0;
        }
        if (++eventsThisTick > MAX_EVENTS_PER_TICK) {
            return;
        }

        DamageVfxPayload payload = new DamageVfxPayload(kind,
                entity.getX(), entity.getY(), entity.getZ(),
                Mth.clamp(intensity, 0.25F, 3.0F),
                entity.getBbWidth(), entity.getBbHeight(), ticks);
        double range2 = SEND_RANGE * SEND_RANGE;
        for (ServerPlayer player : level.players()) {
            if (player.distanceToSqr(entity) <= range2
                    && ServerPlayNetworking.canSend(player, DamageVfxPayload.TYPE)) {
                ServerPlayNetworking.send(player, payload);
            }
        }
    }
}
