package dev.q673118.stevecrawler.entity;

import dev.q673118.stevecrawler.SteveCrawlerMod;
import net.minecraft.network.syncher.EntityDataAccessor;
import net.minecraft.network.syncher.EntityDataSerializers;
import net.minecraft.network.syncher.SynchedEntityData;
import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.Mob;
import net.minecraft.world.entity.ai.attributes.AttributeSupplier;
import net.minecraft.world.entity.ai.attributes.Attributes;
import net.minecraft.world.entity.ai.goal.FloatGoal;
import net.minecraft.world.entity.ai.goal.LookAtPlayerGoal;
import net.minecraft.world.entity.ai.goal.RandomLookAroundGoal;
import net.minecraft.world.entity.ai.goal.RandomStrollGoal;
import net.minecraft.world.entity.ai.goal.Goal;
import net.minecraft.world.entity.monster.PathfinderMob;
import net.minecraft.world.entity.player.Player;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.world.level.GameType;
import net.minecraft.world.level.Level;
import software.bernie.geckolib.animatable.GeoEntity;
import software.bernie.geckolib.animatable.instance.AnimatableInstanceCache;
import software.bernie.geckolib.animation.AnimatableManager;
import software.bernie.geckolib.animation.AnimationController;
import software.bernie.geckolib.animation.AnimationState;
import software.bernie.geckolib.animation.PlayState;
import software.bernie.geckolib.animation.RawAnimation;
import software.bernie.geckolib.util.GeckoLibUtil;

import java.util.Comparator;
import java.util.EnumSet;

public final class MysticalSteveEntity extends PathfinderMob implements GeoEntity {
    private static final int NORMAL = 0;
    private static final int WATCHING = 1;
    private static final int TRANSFORMING = 2;
    private static final int CRAWLER = 3;

    private static final EntityDataAccessor<Integer> DATA_MODE =
            SynchedEntityData.defineId(MysticalSteveEntity.class, EntityDataSerializers.INT);
    private static final EntityDataAccessor<Integer> DATA_VARIANT =
            SynchedEntityData.defineId(MysticalSteveEntity.class, EntityDataSerializers.INT);

    private static final RawAnimation STEVE_IDLE =
            RawAnimation.begin().thenLoop("animation.stevecrawler.idle_steve");
    private static final RawAnimation STEVE_WALK =
            RawAnimation.begin().thenLoop("animation.stevecrawler.walk_steve");
    private static final RawAnimation TRANSFORM_A =
            RawAnimation.begin().thenPlay("animation.stevecrawler.transform");
    private static final RawAnimation TRANSFORM_B =
            RawAnimation.begin().thenPlay("animation.stevecrawler.transform_2");
    private static final RawAnimation CRAWLER_IDLE_A =
            RawAnimation.begin().thenLoop("animation.stevecrawler.idle_crawler");
    private static final RawAnimation CRAWLER_WALK_A =
            RawAnimation.begin().thenLoop("animation.stevecrawler.walk_crawler");
    private static final RawAnimation CRAWLER_IDLE_B =
            RawAnimation.begin().thenLoop("animation.stevecrawler.idle_crawler_2");
    private static final RawAnimation CRAWLER_WALK_B =
            RawAnimation.begin().thenLoop("animation.stevecrawler.walk_crawler_2");

    private final AnimatableInstanceCache geoCache = GeckoLibUtil.createInstanceCache(this);
    private int transformationTicks;

    public MysticalSteveEntity(EntityType<? extends PathfinderMob> type, Level level) {
        super(type, level);
        this.xpReward = 0;
    }

    public static AttributeSupplier.Builder createAttributes() {
        return Mob.createMobAttributes()
                .add(Attributes.MAX_HEALTH, 24.0D)
                .add(Attributes.MOVEMENT_SPEED, 0.23D)
                .add(Attributes.FOLLOW_RANGE, 16.0D)
                .add(Attributes.STEP_HEIGHT, 1.0D);
    }

    @Override
    protected void defineSynchedData(SynchedEntityData.Builder builder) {
        super.defineSynchedData(builder);
        builder.define(DATA_MODE, NORMAL);
        builder.define(DATA_VARIANT, 0);
    }

    @Override
    protected void registerGoals() {
        this.goalSelector.addGoal(0, new FloatGoal(this));
        this.goalSelector.addGoal(1, new PlayerWatchGoal());
        this.goalSelector.addGoal(5, new RandomStrollGoal(this, 0.55D));
        this.goalSelector.addGoal(6, new LookAtPlayerGoal(this, Player.class, 8.0F));
        this.goalSelector.addGoal(7, new RandomLookAroundGoal(this));
    }

    @Override
    public void tick() {
        super.tick();
        if (!this.level().isClientSide && getMode() == TRANSFORMING) {
            if (transformationTicks > 0) {
                transformationTicks--;
            }
            if (transformationTicks <= 0) {
                setMode(CRAWLER);
                SteveCrawlerMod.LOGGER.debug("Mystical Steve finished transformation; variant={}", getVariant());
            }
        }
    }

    private void beginTransformation() {
        if (getMode() == TRANSFORMING || getMode() == CRAWLER) {
            return;
        }
        int variant = this.random.nextBoolean() ? 1 : 0;
        this.entityData.set(DATA_VARIANT, variant);
        this.entityData.set(DATA_MODE, TRANSFORMING);
        this.transformationTicks = variant == 0 ? 208 : 236;
        this.getNavigation().stop();
    }

    private int getMode() {
        return this.entityData.get(DATA_MODE);
    }

    private int getVariant() {
        return this.entityData.get(DATA_VARIANT);
    }

    private void setMode(int mode) {
        this.entityData.set(DATA_MODE, mode);
    }

    @Override
    public void registerControllers(AnimatableManager.ControllerRegistrar controllers) {
        controllers.add(new AnimationController<>(this, "main", 5, this::animationPredicate));
    }

    private <E extends MysticalSteveEntity> PlayState animationPredicate(AnimationState<E> state) {
        int mode = getMode();
        if (mode == TRANSFORMING) {
            return state.setAndContinue(getVariant() == 0 ? TRANSFORM_A : TRANSFORM_B);
        }
        if (mode == CRAWLER) {
            if (state.isMoving()) {
                return state.setAndContinue(getVariant() == 0 ? CRAWLER_WALK_A : CRAWLER_WALK_B);
            }
            return state.setAndContinue(getVariant() == 0 ? CRAWLER_IDLE_A : CRAWLER_IDLE_B);
        }
        if (state.isMoving() && mode != WATCHING) {
            return state.setAndContinue(STEVE_WALK);
        }
        return state.setAndContinue(STEVE_IDLE);
    }

    @Override
    public AnimatableInstanceCache getAnimatableInstanceCache() {
        return this.geoCache;
    }

    private final class PlayerWatchGoal extends Goal {
        private Player target;

        private PlayerWatchGoal() {
            setFlags(EnumSet.of(Goal.Flag.MOVE, Goal.Flag.LOOK));
        }

        @Override
        public boolean canUse() {
            if (getMode() >= TRANSFORMING) {
                return false;
            }
            this.target = level().getEntitiesOfClass(Player.class,
                            getBoundingBox().inflate(10.0D),
                            player -> isSurvivalPlayer(player) && hasLineOfSight(player))
                    .stream()
                    .min(Comparator.comparingDouble(MysticalSteveEntity.this::distanceToSqr))
                    .orElse(null);
            return this.target != null;
        }

        @Override
        public boolean canContinueToUse() {
            return this.target != null && this.target.isAlive()
                    && isSurvivalPlayer(this.target)
                    && distanceToSqr(this.target) <= 100.0D
                    && getMode() < TRANSFORMING;
        }

        @Override
        public void start() {
            getNavigation().stop();
            setMode(WATCHING);
        }

        @Override
        public void tick() {
            if (this.target == null) {
                return;
            }
            getNavigation().stop();
            getLookControl().setLookAt(this.target, 30.0F, 30.0F);
            if (distanceToSqr(this.target) <= 6.25D) {
                beginTransformation();
            }
        }

        @Override
        public void stop() {
            this.target = null;
            if (getMode() == WATCHING) {
                setMode(NORMAL);
            }
        }

        private boolean isSurvivalPlayer(Player player) {
            if (player.isCreative() || player.isSpectator()) {
                return false;
            }
            return !(player instanceof ServerPlayer serverPlayer)
                    || serverPlayer.gameMode.getGameModeForPlayer() == GameType.SURVIVAL;
        }
    }
}
