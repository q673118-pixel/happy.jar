package dev.q673118.stevecrawler.client;

import dev.q673118.stevecrawler.damage.DamageVfxPayload;
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientTickEvents;
import net.fabricmc.fabric.api.client.networking.v1.ClientPlayConnectionEvents;
import net.fabricmc.fabric.api.client.networking.v1.ClientPlayNetworking;
import net.minecraft.client.Minecraft;
import net.minecraft.client.multiplayer.ClientLevel;
import net.minecraft.core.Direction;
import net.minecraft.core.particles.DustParticleOptions;
import net.minecraft.core.particles.ParticleOptions;
import net.minecraft.util.RandomSource;
import net.minecraft.world.level.ClipContext;
import net.minecraft.world.phys.BlockHitResult;
import net.minecraft.world.phys.HitResult;
import net.minecraft.world.phys.Vec3;
import net.minecraft.world.phys.shapes.CollisionContext;

import java.util.ArrayList;
import java.util.List;

/** Client side of the damage VFX: receives events and runs a budgeted effect scheduler. */
public final class DamageVfxClient {
    static final int MAX_EFFECTS = 24;
    static final int MAX_MARKS = 48;
    private static final int MARK_EMIT_PERIOD = 6;

    private static final ParticleOptions[] PALETTE = {
            new DustParticleOptions(0x8B0000, 0.7F),
            new DustParticleOptions(0xB01010, 1.0F),
            new DustParticleOptions(0xFF2020, 1.3F),
            new DustParticleOptions(0x5A0000, 1.0F),
    };

    private static final List<DamageEffect> EFFECTS = new ArrayList<>();
    private static final List<SurfaceMark> MARKS = new ArrayList<>();
    private static final RandomSource RANDOM = RandomSource.create();
    private static int budget;
    private static long clientTick;

    private DamageVfxClient() {}

    public static void initialize() {
        DamageVfxSettings.load();
        ClientPlayNetworking.registerGlobalReceiver(DamageVfxPayload.TYPE,
                (payload, context) -> context.client().execute(() -> accept(payload)));
        ClientTickEvents.END_CLIENT_TICK.register(DamageVfxClient::tick);
        ClientPlayConnectionEvents.DISCONNECT.register((handler, client) -> clear());
    }

    private static void accept(DamageVfxPayload payload) {
        DamageVfxSettings settings = DamageVfxSettings.get();
        Minecraft mc = Minecraft.getInstance();
        if (!settings.enabled() || mc.level == null || mc.player == null) {
            return;
        }
        Vec3 origin = new Vec3(payload.x(), payload.y(), payload.z());
        if (origin.distanceToSqr(mc.player.position()) > settings.rangeSquared()
                || EFFECTS.size() >= MAX_EFFECTS) {
            return;
        }
        EFFECTS.add(new DamageEffect(payload.kind(), origin, payload.width(), payload.height(),
                payload.intensity(), payload.ticks()));
    }

    private static void tick(Minecraft mc) {
        clientTick++;
        ClientLevel level = mc.level;
        if (level == null) {
            clear();
            return;
        }
        DamageVfxSettings settings = DamageVfxSettings.get();
        budget = settings.particlesPerTick();

        EFFECTS.removeIf(effect -> effect.tick(level, RANDOM, settings));

        for (int i = MARKS.size() - 1; i >= 0; i--) {
            SurfaceMark mark = MARKS.get(i);
            if (clientTick >= mark.expireTick()) {
                MARKS.remove(i);
            } else if ((clientTick + mark.phase()) % MARK_EMIT_PERIOD == 0) {
                Vec3 jitter = new Vec3(RANDOM.nextFloat() - 0.5, RANDOM.nextFloat() - 0.5, RANDOM.nextFloat() - 0.5)
                        .scale(0.25);
                emit(level, mark.point().add(jitter), Vec3.ZERO);
            }
        }
    }

    /** Spends one unit of the per-tick budget; returns false when the budget is exhausted. */
    static boolean emit(ClientLevel level, Vec3 pos, Vec3 velocity) {
        if (budget <= 0) {
            return false;
        }
        budget--;
        ParticleOptions options = PALETTE[RANDOM.nextInt(PALETTE.length)];
        level.addParticle(options, pos.x, pos.y, pos.z, velocity.x, velocity.y, velocity.z);
        return true;
    }

    static void addMark(ClientLevel level, Vec3 from, Vec3 direction, double length, int lifetimeTicks) {
        if (lifetimeTicks <= 0 || MARKS.size() >= MAX_MARKS) {
            return;
        }
        Vec3 to = from.add(direction.scale(length));
        BlockHitResult hit = level.clip(new ClipContext(from, to,
                ClipContext.Block.COLLIDER, ClipContext.Fluid.NONE, CollisionContext.empty()));
        if (hit.getType() != HitResult.Type.BLOCK) {
            return;
        }
        Direction face = hit.getDirection();
        Vec3 normal = new Vec3(face.getStepX(), face.getStepY(), face.getStepZ());
        MARKS.add(new SurfaceMark(hit.getLocation().add(normal.scale(0.02)),
                clientTick + lifetimeTicks, RANDOM.nextInt(MARK_EMIT_PERIOD)));
    }

    /** Ground point under the given position, or the position itself when no block is found. */
    static Vec3 groundBelow(ClientLevel level, Vec3 from) {
        BlockHitResult hit = level.clip(new ClipContext(from, from.add(0, -12, 0),
                ClipContext.Block.COLLIDER, ClipContext.Fluid.NONE, CollisionContext.empty()));
        return hit.getType() == HitResult.Type.BLOCK ? hit.getLocation() : from;
    }

    private static void clear() {
        EFFECTS.clear();
        MARKS.clear();
        budget = 0;
    }

    private record SurfaceMark(Vec3 point, long expireTick, int phase) {}
}
