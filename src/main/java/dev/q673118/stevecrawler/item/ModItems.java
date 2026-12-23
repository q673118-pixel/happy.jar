package dev.q673118.stevecrawler.item;

import dev.q673118.stevecrawler.SteveCrawlerMod;
import dev.q673118.stevecrawler.entity.ModEntities;
import net.fabricmc.fabric.api.itemgroup.v1.ItemGroupEvents;
import net.minecraft.core.Registry;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.Identifier;
import net.minecraft.resources.ResourceKey;
import net.minecraft.world.item.CreativeModeTabs;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.SpawnEggItem;

public final class ModItems {
    public static final ResourceKey<Item> MYSTICAL_STEVE_SPAWN_EGG_KEY =
            ResourceKey.create(Registries.ITEM,
                    Identifier.fromNamespaceAndPath(SteveCrawlerMod.MOD_ID, "mystical_steve_spawn_egg"));

    public static final Item MYSTICAL_STEVE_SPAWN_EGG =
            Registry.register(BuiltInRegistries.ITEM, MYSTICAL_STEVE_SPAWN_EGG_KEY,
                    new SpawnEggItem(new Item.Properties()
                            .setId(MYSTICAL_STEVE_SPAWN_EGG_KEY)
                            .spawnEgg(ModEntities.MYSTICAL_STEVE)));

    private ModItems() {}

    public static void initialize() {
        ItemGroupEvents.modifyEntriesEvent(CreativeModeTabs.SPAWN_EGGS)
                .register(entries -> entries.accept(MYSTICAL_STEVE_SPAWN_EGG));
    }
}
