package dev.q673118.stevecrawler.client;

import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.components.Button;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.network.chat.Component;

public final class BodycamSettingsScreen extends Screen {
    private final Screen parent;
    private Button bodycamButton;

    public BodycamSettingsScreen(Screen parent) {
        super(Component.translatable("screen.stevecrawler.settings.title"));
        this.parent = parent;
    }

    @Override
    protected void init() {
        bodycamButton = addRenderableWidget(Button.builder(bodycamLabel(), button -> {
            BodycamConfig.setBodycamEnabled(!BodycamConfig.isBodycamEnabled());
            button.setMessage(bodycamLabel());
        }).bounds(width / 2 - 100, height / 2 - 10, 200, 20).build());

        addRenderableWidget(Button.builder(Component.translatable("gui.done"), button -> onClose())
                .bounds(width / 2 - 100, height / 2 + 20, 200, 20).build());
    }

    private static Component bodycamLabel() {
        return Component.translatable(
                BodycamConfig.isBodycamEnabled() ? "screen.stevecrawler.settings.bodycam_on"
                        : "screen.stevecrawler.settings.bodycam_off");
    }

    @Override
    public void render(GuiGraphics graphics, int mouseX, int mouseY, float partialTick) {
        renderBackground(graphics, mouseX, mouseY, partialTick);
        super.render(graphics, mouseX, mouseY, partialTick);
    }

    @Override
    public void onClose() {
        minecraft.setScreen(parent);
    }
}
