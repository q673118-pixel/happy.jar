package dev.q673118.stevecrawler.damage;

import net.minecraft.world.entity.LivingEntity;

import java.util.List;
import java.util.concurrent.CopyOnWriteArrayList;

public final class DamageVfxRegistry {
    private static final DamageVfxHandler DEFAULT = new DamageVfxHandler() {
        @Override
        public boolean appliesTo(LivingEntity entity) {
            return true;
        }
    };
    private static final List<DamageVfxHandler> HANDLERS = new CopyOnWriteArrayList<>();

    private DamageVfxRegistry() {}

    /** Later registrations take priority over earlier ones and over the default handler. */
    public static void register(DamageVfxHandler handler) {
        HANDLERS.add(0, handler);
    }

    public static DamageVfxHandler find(LivingEntity entity) {
        for (DamageVfxHandler handler : HANDLERS) {
            if (handler.appliesTo(entity)) {
                return handler;
            }
        }
        return DEFAULT;
    }
}
