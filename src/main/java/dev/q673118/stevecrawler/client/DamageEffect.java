package dev.q673118.stevecrawler.client;

import dev.q673118.stevecrawler.damage.DamageVfxPayload;
import net.minecraft.client.multiplayer.ClientLevel;
import net.minecraft.util.RandomSource;
import net.minecraft.world.phys.Vec3;

/** One hit or death effect. Ticks on the client and ends when its duration passes. */
final class DamageEffect {
    private static final int HIT_DURATION_TICKS = 12;
    private static final int DEATH_SETTLE_TICKS = 24;

    private final int kind;
    private final Vec3 origin;
    private final float width;
    private final float height;
    private final float intensity;
    private final int fallTicks;
    private final int durationTicks;
    private int age;

    DamageEffect(int kind, Vec3 origin, float width, float height, float intensity, int ticks) {
        this.kind = kind;
        this.origin = origin;
        this.width = width;
        this.height = height;
        this.intensity = intensity;
        this.fallTicks = kind == DamageVfxPayload.DEATH ? Math.max(1, ticks) : 0;
        this.durationTicks = kind == DamageVfxPayload.DEATH
                ? fallTicks + DEATH_SETTLE_TICKS : HIT_DURATION_TICKS;
    }

    /** Returns true when the effect has finished and should be removed. */
    boolean tick(ClientLevel level, RandomSource random, DamageVfxSettings settings) {
        if (kind == DamageVfxPayload.HIT) {
            tickHit(level, random, settings);
        } else {
            tickDeath(level, random, settings);
        }
        age++;
        return age >= durationTicks;
    }

    private void tickHit(ClientLevel level, RandomSource random, DamageVfxSettings settings) {
        if (age == 0) {
            Vec3 center = origin.add(0, height * 0.5, 0);
            int count = Math.round((8 + 12 * intensity) * settings.density());
            double radius = Math.max(0.35, Math.max(width, height) * 0.45);
            for (int i = 0; i < count; i++) {
                Vec3 dir = randomUnit(random);
                Vec3 pos = center.add(dir.scale(radius * random.nextFloat()));
                DamageVfxClient.emit(level, pos, dir.scale(0.05 * intensity));
            }
            double length = Math.max(width, height) * 0.8 + 1.0;
            for (int i = 0; i < 2; i++) {
                DamageVfxClient.addMark(level, center, randomUnit(random), length, settings.markTicks());
            }
        }
    }

    private void tickDeath(ClientLevel level, RandomSource random, DamageVfxSettings settings) {
        if (age <= fallTicks) {
            // The body falls with gravity-like easing; drips follow its current height.
            float t = Math.min(1.0F, (float) age / fallTicks);
            double standing = origin.y + height * 0.5;
            double lying = origin.y + Math.min(0.3F, height * 0.25F);
            double centerY = standing + (lying - standing) * t * t;
            Vec3 center = new Vec3(origin.x, centerY, origin.z);
            if (age < fallTicks) {
                int drips = Math.round((1 + 3 * intensity) * settings.density() * 2.0F);
                double radius = Math.max(0.3, width * 0.5);
                for (int i = 0; i < drips; i++) {
                    Vec3 pos = center.add(randomUnit(random).scale(radius * random.nextFloat()));
                    DamageVfxClient.emit(level, pos, new Vec3(0, -0.02, 0));
                }
            }
        }

        if (age == fallTicks) {
            Vec3 ground = DamageVfxClient.groundBelow(level, origin.add(0, height * 0.25, 0));
            int splat = Math.round(28 * settings.density() * intensity);
            double spread = Math.max(0.4, width * 0.8);
            for (int i = 0; i < splat; i++) {
                Vec3 dir = randomUnit(random);
                Vec3 pos = ground.add(dir.x * spread * random.nextFloat(), 0.05, dir.z * spread * random.nextFloat());
                DamageVfxClient.emit(level, pos, Vec3.ZERO);
            }
            double length = width * 1.2 + 0.6;
            for (int i = 0; i < 4; i++) {
                Vec3 flat = randomUnit(random);
                DamageVfxClient.addMark(level, ground.add(0, 0.1, 0),
                        new Vec3(flat.x, 0, flat.z).normalize(), length, settings.markTicks());
            }
        }
    }

    private static Vec3 randomUnit(RandomSource random) {
        while (true) {
            Vec3 v = new Vec3(random.nextGaussian(), random.nextGaussian(), random.nextGaussian());
            if (v.lengthSqr() > 1.0E-4) {
                return v.normalize();
            }
        }
    }
}
