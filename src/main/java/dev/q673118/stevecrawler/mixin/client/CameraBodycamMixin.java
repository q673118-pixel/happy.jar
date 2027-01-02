package dev.q673118.stevecrawler.mixin.client;

import dev.q673118.stevecrawler.client.BodycamConfig;
import net.minecraft.client.Camera;
import net.minecraft.client.Minecraft;
import net.minecraft.util.Mth;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.phys.Vec3;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Shadow;
import org.spongepowered.asm.mixin.Unique;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

@Mixin(Camera.class)
public abstract class CameraBodycamMixin {
    @Shadow
    protected abstract void setRotation(float yaw, float pitch);

    @Shadow
    protected abstract void move(float forward, float up, float sideways);

    @Unique private float happy$lastYaw;
    @Unique private float happy$lastPitch;
    @Unique private float happy$yawLag;
    @Unique private float happy$pitchLag;
    @Unique private boolean happy$hasPreviousRotation;

    @Inject(method = "setup", at = @At("TAIL"))
    private void happy$applyBodycamMotion(net.minecraft.world.level.Level level, Entity focusedEntity,
                                           boolean thirdPerson, boolean inverseView, float partialTick,
                                           CallbackInfo ci) {
        Minecraft client = Minecraft.getInstance();
        if (!BodycamConfig.isBodycamEnabled() || client.player == null
                || focusedEntity != client.player || thirdPerson) {
            happy$hasPreviousRotation = false;
            happy$yawLag = 0.0F;
            happy$pitchLag = 0.0F;
            return;
        }

        Camera camera = (Camera) (Object) this;
        float yaw = camera.yRot();
        float pitch = camera.xRot();

        if (happy$hasPreviousRotation) {
            float yawDelta = Mth.wrapDegrees(yaw - happy$lastYaw);
            float pitchDelta = pitch - happy$lastPitch;

            float wantedYawLag = Mth.clamp(-yawDelta * 0.055F, -1.1F, 1.1F);
            float wantedPitchLag = Mth.clamp(-pitchDelta * 0.045F, -0.75F, 0.75F);
            happy$yawLag = Mth.lerp(0.28F, happy$yawLag, wantedYawLag);
            happy$pitchLag = Mth.lerp(0.28F, happy$pitchLag, wantedPitchLag);
        } else {
            happy$hasPreviousRotation = true;
            happy$yawLag = 0.0F;
            happy$pitchLag = 0.0F;
        }

        happy$lastYaw = yaw;
        happy$lastPitch = pitch;

        Entity player = client.player;
        Vec3 velocity = player.getDeltaMovement();
        double horizontalSpeed = Math.sqrt(velocity.x * velocity.x + velocity.z * velocity.z);
        float movement = player.isOnGround()
                ? Mth.clamp((float) (horizontalSpeed * 5.0), 0.0F, 1.0F)
                : 0.0F;
        float phase = (player.tickCount + partialTick) * 0.48F;
        float verticalBob = (float) Math.sin(phase * 2.0F) * 0.018F * movement;
        float horizontalSway = (float) Math.sin(phase) * 0.10F * movement;

        setRotation(yaw + happy$yawLag + horizontalSway,
                pitch + happy$pitchLag);
        if (movement > 0.0F) {
            move(0.0F, verticalBob, 0.0F);
        }
    }
}
