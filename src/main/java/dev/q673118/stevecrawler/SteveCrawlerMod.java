package dev.q673118.stevecrawler;

import dev.q673118.stevecrawler.damage.DamageVfx;
import dev.q673118.stevecrawler.damage.DamageVfxRegistry;
import dev.q673118.stevecrawler.damage.HappyDamageVfxHandler;
import dev.q673118.stevecrawler.entity.ModEntities;
import dev.q673118.stevecrawler.item.ModItems;
import dev.q673118.stevecrawler.vfx.GlitchVfx;
import net.fabricmc.api.ModInitializer;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

public final class SteveCrawlerMod implements ModInitializer {
    public static final String MOD_ID = "stevecrawler";
    public static final Logger LOGGER = LoggerFactory.getLogger("Happy");

    @Override
    public void onInitialize() {
        ModEntities.initialize();
        ModItems.initialize();
        DamageVfx.initialize();
        GlitchVfx.initialize();
        DamageVfxRegistry.register(new HappyDamageVfxHandler());
        LOGGER.info("Happy initialized.");
    }
}
