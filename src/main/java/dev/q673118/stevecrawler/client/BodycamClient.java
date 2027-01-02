package dev.q673118.stevecrawler.client;

import com.mojang.blaze3d.platform.InputConstants;
import net.fabricmc.api.ClientModInitializer;
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientTickEvents;
import net.fabricmc.fabric.api.client.keybinding.v1.KeyBindingHelper;
import net.minecraft.client.KeyMapping;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.Identifier;
import org.lwjgl.glfw.GLFW;

public final class BodycamClient {
    private static final KeyMapping.Category CATEGORY = KeyMapping.Category.register(
            Identifier.fromNamespaceAndPath("stevecrawler", "bodycam"));
    private static final KeyMapping TOGGLE_KEY = KeyBindingHelper.registerKeyBinding(
            new KeyMapping("key.stevecrawler.bodycam_toggle",
                    InputConstants.Type.KEYSYM, GLFW.GLFW_KEY_B, CATEGORY));

    private BodycamClient() {}

    public static void initialize() {
        BodycamConfig.load();
        BodycamHud.initialize();
        ClientTickEvents.END_CLIENT_TICK.register(client -> {
            while (TOGGLE_KEY.consumeClick()) {
                boolean enabled = !BodycamConfig.isBodycamEnabled();
                BodycamConfig.setBodycamEnabled(enabled);
                BodycamMotion.reset();
                if (client.player != null) {
                    client.player.displayClientMessage(Component.translatable(
                            enabled ? "message.stevecrawler.bodycam_on"
                                    : "message.stevecrawler.bodycam_off"), true);
                }
            }
        });
    }
}
