package dev.q673118.stevecrawler.client;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import net.fabricmc.loader.api.FabricLoader;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;

public final class BodycamConfig {
    private static final Gson GSON = new GsonBuilder().setPrettyPrinting().create();
    private static final Path FILE = FabricLoader.getInstance().getConfigDir().resolve("happy-client.json");
    private static boolean bodycamEnabled = true;

    private BodycamConfig() {}

    public static void load() {
        if (!Files.exists(FILE)) {
            save();
            return;
        }
        try {
            Data data = GSON.fromJson(Files.readString(FILE), Data.class);
            bodycamEnabled = data == null || data.bodycamEnabled == null || data.bodycamEnabled;
        } catch (Exception exception) {
            bodycamEnabled = true;
        }
    }

    public static boolean isBodycamEnabled() {
        return bodycamEnabled;
    }

    public static void setBodycamEnabled(boolean enabled) {
        bodycamEnabled = enabled;
        save();
    }

    private static void save() {
        try {
            Files.createDirectories(FILE.getParent());
            Files.writeString(FILE, GSON.toJson(new Data(bodycamEnabled)));
        } catch (IOException exception) {
            // Keep the in-memory setting if the config directory is temporarily unavailable.
        }
    }

    private static final class Data {
        private final Boolean bodycamEnabled;

        private Data(Boolean bodycamEnabled) {
            this.bodycamEnabled = bodycamEnabled;
        }
    }
}
