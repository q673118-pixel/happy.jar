package dev.q673118.stevecrawler.mixin.client;

import dev.q673118.stevecrawler.client.BodycamMotion;
import net.minecraft.client.Camera;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.level.Level;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

@Mixin(Camera.class)
public abstract class CameraMixin {
    @Inject(method = "setup", at = @At("TAIL"))
    private void happy$applyBodycam(Level level, Entity entity, boolean detached,
                                    boolean thirdPersonReverse, float partialTick, CallbackInfo ci) {
        BodycamMotion.apply((Camera) (Object) this, entity, detached);
    }
}
