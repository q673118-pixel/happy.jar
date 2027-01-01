package dev.q673118.stevecrawler.damage;

import net.minecraft.world.entity.LivingEntity;

/**
 * Extension point for the damage VFX system. Register a handler through
 * {@link DamageVfxRegistry#register} to tune how a given entity presents hits and death.
 */
public interface DamageVfxHandler {
    /** Whether this handler should be used for the entity. */
    boolean appliesTo(LivingEntity entity);

    /** Ticks the body takes to fall; the death effect is timed to this value. */
    default int deathFallTicks(LivingEntity entity) {
        return 20;
    }

    /**
     * True when the entity fakes its death and calls {@link DamageVfx#onDeathSequence}
     * itself, so the generic AFTER_DEATH event must not send a second death effect.
     */
    default boolean dispatchesOwnDeath() {
        return false;
    }

    /** Multiplier applied on top of the size- and damage-based intensity. */
    default float intensityScale(LivingEntity entity) {
        return 1.0F;
    }
}
