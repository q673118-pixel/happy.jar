package dev.q673118.stevecrawler;

import dev.q673118.stevecrawler.entity.ModEntities;
import dev.q673118.stevecrawler.item.ModItems;
import net.fabricmc.api.ModInitializer;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

public final class SteveCrawlerMod implements ModInitializer {
    public static final String MOD_ID = "stevecrawler";
    public static final Logger LOGGER = LoggerFactory.getLogger(MOD_ID);

    @Override
    public void onInitialize() {
        ModEntities.initialize();
        ModItems.initialize();
        LOGGER.info("SteveCrawler initialized.");
    }
}
