package dev.q673118.stevecrawler.damage;

import dev.q673118.stevecrawler.entity.MysticalSteveEntity;
import dev.q673118.stevecrawler.entity.ModEntities;
import net.minecraft.world.entity.LivingEntity;

/** Happy's crawler fakes its death, so its fall time comes from the real death clip. */
public final class HappyDamageVfxHandler implements DamageVfxHandler {
    @Override
    public boolean appliesTo(LivingEntity entity) {
        return entity.getType() == ModEntities.MYSTICAL_STEVE;
    }

    @Override
    public int deathFallTicks(LivingEntity entity) {
        return entity instanceof MysticalSteveEntity steve ? steve.getDeathDurationTicks() : 20;
    }

    @Override
    public boolean dispatchesOwnDeath() {
        return true;
    }

    @Override
    public float intensityScale(LivingEntity entity) {
        return 1.3F;
    }
}
