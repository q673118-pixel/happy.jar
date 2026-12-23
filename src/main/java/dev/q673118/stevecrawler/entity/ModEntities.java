package dev.q673118.stevecrawler.entity;

import dev.q673118.stevecrawler.SteveCrawlerMod;
import net.fabricmc.fabric.api.object.builder.v1.entity.FabricDefaultAttributeRegistry;
import net.minecraft.core.Registry;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.Identifier;
import net.minecraft.resources.ResourceKey;
import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.MobCategory;

public final class ModEntities {
    public static final ResourceKey<EntityType<?>> MYSTICAL_STEVE_KEY =
            ResourceKey.create(Registries.ENTITY_TYPE,
                    Identifier.fromNamespaceAndPath(SteveCrawlerMod.MOD_ID, "mystical_steve"));

    public static final EntityType<MysticalSteveEntity> MYSTICAL_STEVE =
            Registry.register(BuiltInRegistries.ENTITY_TYPE, MYSTICAL_STEVE_KEY,
                    EntityType.Builder.of(MysticalSteveEntity::new, MobCategory.MONSTER)
                            .sized(1.0F, 2.25F)
                            .clientTrackingRange(10)
                            .build(MYSTICAL_STEVE_KEY));

    private ModEntities() {}

    public static void initialize() {
        FabricDefaultAttributeRegistry.register(MYSTICAL_STEVE, MysticalSteveEntity.createAttributes());
        SteveCrawlerMod.LOGGER.info("Registered Mystical Steve.");
    }
}
