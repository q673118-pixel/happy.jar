package dev.q673118.stevecrawler.mixin.client;

import net.minecraft.client.Camera;
import org.joml.Quaternionf;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.gen.Accessor;
import org.spongepowered.asm.mixin.gen.Invoker;

@Mixin(Camera.class)
public interface CameraAccessor {
    @Accessor("rotation")
    Quaternionf happy$getRotation();

    @Invoker("move")
    void happy$move(float distanceOffset, float verticalOffset, float horizontalOffset);
}
