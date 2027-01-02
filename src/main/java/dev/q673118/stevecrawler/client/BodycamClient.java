package dev.q673118.stevecrawler.client;

import com.mojang.blaze3d.platform.InputConstants;
import dev.q673118.stevecrawler.mixin.client.GameRendererInvoker;
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientTickEvents;
import net.fabricmc.fabric.api.client.keybinding.v1.KeyBindingHelper;
import net.minecraft.client.KeyMapping;
import net.minecraft.client.Minecraft;
import net.minecraft.resources.Identifier;
import org.lwjgl.glfw.GLFW;

public final class BodycamClient {
    private static final Identifier EFFECT = Identifier.fromNamespaceAndPath("stevecrawler", "bodycam");
    private static final KeyMapping OPEN_SETTINGS = KeyBindingHelper.registerKeyBinding(new KeyMapping(
            "key.stevecrawler.open_settings",
            InputConstants.Type.KEYSYM,
            GLFW.GLFW_KEY_B,
            KeyMapping.Category.register(Identifier.fromNamespaceAndPath("stevecrawler", "general"))
    ));

    private BodycamClient() {}

    public static void initialize() {
        BodycamConfig.load();
        ClientTickEvents.END_CLIENT_TICK.register(BodycamClient::tick);
    }

    private static void tick(Minecraft client) {
        while (OPEN_SETTINGS.consumeClick()) {
            if (client.screen == null) {
                client.setScreen(new BodycamSettingsScreen(null));
            }
        }

        if (client.gameRenderer == null || GlitchVfxClient.isActive()) return;

        Identifier active = client.gameRenderer.currentPostEffect();
        boolean isBodycamActive = EFFECT.equals(active);

        if (BodycamConfig.isBodycamEnabled()) {
            if (!isBodycamActive) {
                ((GameRendererInvoker) client.gameRenderer).happy$setPostEffect(EFFECT);
            }
        } else if (isBodycamActive) {
            client.gameRenderer.clearPostEffect();
        }
    }
}
