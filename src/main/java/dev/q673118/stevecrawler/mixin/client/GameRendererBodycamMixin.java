package dev.q673118.stevecrawler.mixin.client;

import dev.q673118.stevecrawler.client.BodycamConfig;
import net.minecraft.client.Camera;
import net.minecraft.client.Minecraft;
import net.minecraft.client.renderer.GameRenderer;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.phys.Vec3;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

@Mixin(GameRenderer.class)
public abstract class GameRendererBodycamMixin {
    @Inject(method = "getFov", at = @At("RETURN"), cancellable = true)
    private void happy$addBodycamFov(Camera camera, float partialTick, boolean changingFov,
                                     CallbackInfoReturnable<Float> cir) {
        Minecraft client = Minecraft.getInstance();
        if (!BodycamConfig.isBodycamEnabled() || client.player == null
                || camera.getFocusedEntity() != client.player || camera.isDetached()) {
            return;
        }

        Entity player = client.player;
        Vec3 velocity = player.getDeltaMovement();
        double speed = Math.sqrt(velocity.x * velocity.x + velocity.z * velocity.z);
        float movementBoost = (float) Math.min(2.4D, speed * 5.0D);
        if (player.isSprinting()) {
            movementBoost = Math.max(movementBoost, 2.4F);
        }

        cir.setReturnValue(cir.getReturnValue() + movementBoost);
    }
}
