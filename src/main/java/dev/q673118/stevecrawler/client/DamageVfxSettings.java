package dev.q673118.stevecrawler.client;

import dev.q673118.stevecrawler.SteveCrawlerMod;
import net.fabricmc.loader.api.FabricLoader;

import java.io.IOException;
import java.io.Reader;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Properties;

/** Client-side damage VFX settings, read from config/happy-damage-vfx.properties. */
public final class DamageVfxSettings {
    private static final String FILE_NAME = "happy-damage-vfx.properties";
    private static final String DEFAULTS = """
            # Happy damage visual effects (client settings)
            # enabled: true or false
            enabled=true
            # density: particle amount, 0.1 to 1.0
            density=0.5
            # range: effects farther than this many blocks are skipped, 8 to 128
            range=48
            # markSeconds: how long surface marks stay, 0 to 60
            markSeconds=10
            """;

    private static DamageVfxSettings current = new DamageVfxSettings(true, 0.5F, 48, 10);

    private final boolean enabled;
    private final float density;
    private final int range;
    private final int markSeconds;

    private DamageVfxSettings(boolean enabled, float density, int range, int markSeconds) {
        this.enabled = enabled;
        this.density = density;
        this.range = range;
        this.markSeconds = markSeconds;
    }

    public static DamageVfxSettings get() {
        return current;
    }

    static void load() {
        Path path = FabricLoader.getInstance().getConfigDir().resolve(FILE_NAME);
        Properties props = new Properties();
        try {
            if (Files.exists(path)) {
                try (Reader reader = Files.newBufferedReader(path)) {
                    props.load(reader);
                }
            } else {
                Files.writeString(path, DEFAULTS);
            }
        } catch (IOException error) {
            SteveCrawlerMod.LOGGER.warn("Cannot read {}, using defaults: {}", FILE_NAME, error.toString());
        }
        current = new DamageVfxSettings(
                parseBoolean(props.getProperty("enabled"), true),
                clamp(parseFloat(props.getProperty("density"), 0.5F), 0.1F, 1.0F),
                Math.round(clamp(parseFloat(props.getProperty("range"), 48F), 8F, 128F)),
                Math.round(clamp(parseFloat(props.getProperty("markSeconds"), 10F), 0F, 60F)));
    }

    public boolean enabled() {
        return enabled;
    }

    public float density() {
        return density;
    }

    public double rangeSquared() {
        return (double) range * range;
    }

    /** Hard per-tick particle budget, scaled by density. */
    public int particlesPerTick() {
        return Math.round(160F * density);
    }

    public int markTicks() {
        return markSeconds * 20;
    }

    private static boolean parseBoolean(String value, boolean fallback) {
        return value == null ? fallback : Boolean.parseBoolean(value.trim());
    }

    private static float parseFloat(String value, float fallback) {
        if (value == null) {
            return fallback;
        }
        try {
            return Float.parseFloat(value.trim());
        } catch (NumberFormatException error) {
            return fallback;
        }
    }

    private static float clamp(float value, float min, float max) {
        return Math.max(min, Math.min(max, value));
    }
}
