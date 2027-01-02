package dev.q673118.stevecrawler.client;

import net.fabricmc.fabric.api.client.rendering.v1.hud.HudElementRegistry;
import net.fabricmc.fabric.api.client.rendering.v1.hud.VanillaHudElements;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.resources.Identifier;
import net.minecraft.util.Util;

public final class BodycamHud {
    private static final int WHITE = 0xB8E6E6E6;
    private static final int DIM = 0x65000000;

    private BodycamHud() {}

    public static void initialize() {
        HudElementRegistry.attachElementAfter(VanillaHudElements.MISC_OVERLAYS,
                Identifier.fromNamespaceAndPath("stevecrawler", "bodycam_hud"),
                BodycamHud::render);
    }

    private static void render(GuiGraphics graphics, net.minecraft.client.DeltaTracker tickCounter) {
        Minecraft minecraft = Minecraft.getInstance();
        if (!BodycamConfig.isBodycamEnabled() || minecraft.player == null
                || !minecraft.options.getCameraType().isFirstPerson()) return;

        int width = graphics.guiWidth();
        int height = graphics.guiHeight();
        if (width < 160 || height < 100) return;

        graphics.fill(0, 0, width, 2, DIM);
        graphics.fill(0, height - 2, width, height, DIM);

        int inset = Math.max(8, width / 90);
        int length = Math.max(12, width / 34);
        int thickness = 1;
        graphics.fill(inset, inset, inset + length, inset + thickness, WHITE);
        graphics.fill(inset, inset, inset + thickness, inset + length, WHITE);
        graphics.fill(width - inset - length, inset, width - inset, inset + thickness, WHITE);
        graphics.fill(width - inset - thickness, inset, width - inset, inset + length, WHITE);
        graphics.fill(inset, height - inset - thickness, inset + length, height - inset, WHITE);
        graphics.fill(inset, height - inset - length, inset + thickness, height - inset, WHITE);
        graphics.fill(width - inset - length, height - inset - thickness, width - inset, height - inset, WHITE);
        graphics.fill(width - inset - thickness, height - inset - length, width - inset, height - inset, WHITE);

        int textColor = 0xFFD9E1E1;
        int top = inset + 5;
        graphics.fill(inset + 1, top + 2, inset + 6, top + 7,
                (Util.getMillis() / 700L) % 2L == 0L ? 0xFFFF3434 : 0xFF8A2525);
        graphics.drawString(minecraft.font, "REC", inset + 10, top, textColor, false);
        graphics.drawString(minecraft.font, "HAPPY  //  CAM-01", inset, height - inset - 12,
                0xB8C8D0D0, false);
        String time = String.format(java.util.Locale.ROOT, "%02d:%02d:%02d",
                (Util.getMillis() / 3_600_000L) % 24L,
                (Util.getMillis() / 60_000L) % 60L,
                (Util.getMillis() / 1_000L) % 60L);
        int timeWidth = minecraft.font.width(time);
        graphics.drawString(minecraft.font, time, width - inset - timeWidth,
                height - inset - 12, 0xB8C8D0D0, false);
    }
}
