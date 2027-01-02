package dev.q673118.stevecrawler.client;

import net.minecraft.client.Camera;
import net.minecraft.client.Minecraft;
import net.minecraft.client.player.LocalPlayer;
import net.minecraft.util.Mth;
import dev.q673118.stevecrawler.mixin.client.CameraAccessor;
import net.minecraft.world.entity.Entity;
import org.joml.Quaternionf;

public final class BodycamMotion {
    private static final Spring rollSpring = new Spring(185.0F, 25.0F);
    private static final Spring pitchSpring = new Spring(155.0F, 23.0F);
    private static final Spring bobSpring = new Spring(145.0F, 22.0F);

    private static long lastFrameNanos;
    private static float lastYaw;
    private static float phase;
    private static int lastHurtTime;
    private static boolean wasOnGround = true;
    private static boolean initialized;

    private BodycamMotion() {}

    public static void apply(Camera camera, Entity entity, boolean detached) {
        if (!BodycamConfig.isBodycamEnabled() || detached || !(entity instanceof LocalPlayer player)) {
            reset();
            return;
        }

        Minecraft minecraft = Minecraft.getInstance();
        if (minecraft.isPaused() || player.isPassenger() || player.isSleeping()) {
            lastFrameNanos = System.nanoTime();
            return;
        }

        long now = System.nanoTime();
        float dt = lastFrameNanos == 0L ? 1.0F / 60.0F
                : Mth.clamp((now - lastFrameNanos) / 1_000_000_000.0F, 0.0F, 0.05F);
        lastFrameNanos = now;

        if (!initialized) {
            lastYaw = player.getYRot();
            lastHurtTime = player.hurtTime;
            wasOnGround = player.onGround();
            initialized = true;
        }

        float yawDelta = Mth.wrapDegrees(player.getYRot() - lastYaw);
        lastYaw = player.getYRot();

        double yaw = player.getYRot() * Mth.DEG_TO_RAD;
        double sin = Mth.sin((float) yaw);
        double cos = Mth.cos((float) yaw);
        double vx = player.getDeltaMovement().x;
        double vz = player.getDeltaMovement().z;
        float strafe = (float) (vx * cos + vz * sin);
        float forward = (float) (-vx * sin + vz * cos);
        float horizontalSpeed = (float) Math.sqrt(vx * vx + vz * vz);

        float movementScale = player.isSprinting() ? 1.0F : 0.72F;
        float targetRoll = Mth.clamp(-strafe * 11.0F * movementScale
                + yawDelta * 0.13F, -3.2F, 3.2F);
        float targetPitch = Mth.clamp(-forward * 4.2F
                - (float) player.getDeltaMovement().y * 1.4F, -2.4F, 2.4F);

        phase += horizontalSpeed * dt * (player.isSprinting() ? 31.0F : 23.0F);
        if (phase > Mth.TWO_PI * 100.0F) phase %= Mth.TWO_PI;

        float bobAmplitude = Mth.clamp(horizontalSpeed * 0.13F, 0.0F, 0.035F);
        float targetBob = (float) Math.sin(phase * 2.0F) * bobAmplitude;

        if (player.hurtTime > lastHurtTime) {
            float impactDirection = yawDelta == 0.0F ? 1.0F : Math.signum(yawDelta);
            rollSpring.addVelocity(-impactDirection * 2.2F);
            pitchSpring.addVelocity(1.7F);
        }
        lastHurtTime = player.hurtTime;

        if (!wasOnGround && player.onGround()) {
            bobSpring.addVelocity(-0.12F);
            pitchSpring.addVelocity(-1.0F);
        }
        wasOnGround = player.onGround();

        float roll = rollSpring.update(targetRoll, dt);
        float pitch = pitchSpring.update(targetPitch, dt);
        float bob = bobSpring.update(targetBob, dt);

        Quaternionf rotation = ((CameraAccessor) (Object) camera).happy$getRotation();
        if (Math.abs(pitch) > 0.0001F) rotation.rotateX(pitch * Mth.DEG_TO_RAD);
        if (Math.abs(roll) > 0.0001F) rotation.rotateZ(roll * Mth.DEG_TO_RAD);
        if (Math.abs(bob) > 0.00001F) {
            ((CameraAccessor) (Object) camera).happy$move(0.0F, bob, 0.0F);
        }
    }

    public static void reset() {
        rollSpring.reset();
        pitchSpring.reset();
        bobSpring.reset();
        lastFrameNanos = 0L;
        phase = 0.0F;
        initialized = false;
        lastHurtTime = 0;
        wasOnGround = true;
    }

    private static final class Spring {
        private final float stiffness;
        private final float damping;
        private float position;
        private float velocity;

        private Spring(float stiffness, float damping) {
            this.stiffness = stiffness;
            this.damping = damping;
        }

        private float update(float target, float dt) {
            if (dt <= 0.0F) return position;
            int steps = Math.max(1, (int) Math.ceil(dt * 120.0F));
            float step = dt / steps;
            for (int i = 0; i < steps; i++) {
                float acceleration = (target - position) * stiffness - velocity * damping;
                velocity += acceleration * step;
                position += velocity * step;
            }
            return position;
        }

        private void addVelocity(float impulse) {
            velocity += impulse;
        }

        private void reset() {
            position = 0.0F;
            velocity = 0.0F;
        }
    }
}
