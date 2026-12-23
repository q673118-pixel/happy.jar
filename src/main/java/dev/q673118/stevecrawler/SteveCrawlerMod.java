package dev.q673118.stevecrawler;

import net.fabricmc.api.ModInitializer;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

public final class SteveCrawlerMod implements ModInitializer {
    public static final String MOD_ID = "stevecrawler";
    public static final Logger LOGGER = LoggerFactory.getLogger(MOD_ID);

    @Override
    public void onInitialize() {
        LOGGER.info("SteveCrawler Fabric bootstrap initialized.");
    }
}
