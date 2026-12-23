package dev.q673118.stevecrawler.entity;

import dev.q673118.stevecrawler.SteveCrawlerMod;
import net.minecraft.network.syncher.EntityDataAccessor;
import net.minecraft.network.syncher.EntityDataSerializers;
import net.minecraft.network.syncher.SynchedEntityData;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.Mob;
import net.minecraft.world.entity.ai.attributes.AttributeSupplier;
import net.minecraft.world.entity.ai.attributes.Attributes;
import net.minecraft.world.entity.ai.goal.FloatGoal;
import net.minecraft.world.entity.ai.goal.Goal;
import net.minecraft.world.entity.ai.goal.LookAtPlayerGoal;
import net.minecraft.world.entity.ai.goal.RandomLookAroundGoal;
import net.minecraft.world.entity.ai.goal.RandomStrollGoal;
import net.minecraft.world.entity.PathfinderMob;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.level.GameType;
import net.minecraft.world.level.Level;
import software.bernie.geckolib.animatable.GeoEntity;
import software.bernie.geckolib.animatable.instance.AnimatableInstanceCache;
import software.bernie.geckolib.animatable.manager.AnimatableManager;
import software.bernie.geckolib.animation.AnimationController;
import software.bernie.geckolib.animation.state.AnimationTest;
import software.bernie.geckolib.animation.object.PlayState;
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
    private static final EntityDataAccessor<Long> DATA_TRANSFORM_START =
            SynchedEntityData.defineId(MysticalSteveEntity.class, EntityDataSerializers.LONG);

    private final AnimatableInstanceCache geoCache = GeckoLibUtil.createInstanceCache(this);
    private final SteveAnim animationState = new SteveAnim();
    private SteveAnim.Frame animationFrame = new SteveAnim.Frame("idle_steve", true, 2);
    private int transformationTicks;

    public MysticalSteveEntity(EntityType<? extends PathfinderMob> type, Level level) {
        super(type, level);
        // Players cannot damage the entity. It remains removable with /kill.
        this.setInvulnerable(true);
    }

    public static AttributeSupplier.Builder createAttributes() {
        return Mob.createMobAttributes()
                .add(Attributes.MAX_HEALTH, 32.0D)
                .add(Attributes.MOVEMENT_SPEED, 0.20D)
                .add(Attributes.ATTACK_DAMAGE, 2.0D)
                .add(Attributes.FOLLOW_RANGE, 28.0D)
                .add(Attributes.STEP_HEIGHT, 1.0D);
    }

    @Override
    protected void defineSynchedData(SynchedEntityData.Builder builder) {
        super.defineSynchedData(builder);
        builder.define(DATA_MODE, NORMAL);
        builder.define(DATA_VARIANT, 0);
        builder.define(DATA_TRANSFORM_START, -1L);
    }

    @Override
    protected void registerGoals() {
        this.goalSelector.addGoal(0, new FloatGoal(this));
        this.goalSelector.addGoal(1, new PlayerWatchGoal());
        this.goalSelector.addGoal(2, new CrawlerHuntGoal());
        this.goalSelector.addGoal(5, new RandomStrollGoal(this, 0.55D) {
            @Override
            public boolean canUse() {
                return getMode() == NORMAL && super.canUse();
            }

            @Override
            public boolean canContinueToUse() {
                return getMode() == NORMAL && super.canContinueToUse();
            }
        });
        this.goalSelector.addGoal(6, new LookAtPlayerGoal(this, Player.class, 8.0F));
        this.goalSelector.addGoal(7, new RandomLookAroundGoal(this));
    }

    @Override
    public void tick() {
        super.tick();
        if (this.level().isClientSide()) {
            long startedAt = this.entityData.get(DATA_TRANSFORM_START);
            long sinceTransform = startedAt < 0L ? -1L
                    : Math.max(0L, this.level().getGameTime() - startedAt);
            this.animationFrame = this.animationState.tick(
                    this.getX() - this.xo,
                    this.getZ() - this.zo,
                    sinceTransform,
                    getVariant() == 1);
        } else if (getMode() == TRANSFORMING) {
            // Freeze every source of horizontal movement for the full animation.
            this.getNavigation().stop();
            this.setDeltaMovement(0.0D, this.getDeltaMovement().y, 0.0D);
            if (transformationTicks > 0) transformationTicks--;
            if (transformationTicks <= 0) {
                setMode(CRAWLER);
                SteveCrawlerMod.LOGGER.debug("Mystical Steve finished transformation; variant={}", getVariant());
            }
        }
    }

    private void beginTransformation() {
        if (getMode() == TRANSFORMING || getMode() == CRAWLER) return;
        int variant = this.random.nextBoolean() ? 1 : 0;
        this.entityData.set(DATA_VARIANT, variant);
        this.entityData.set(DATA_TRANSFORM_START, this.level().getGameTime());
        this.entityData.set(DATA_MODE, TRANSFORMING);
        this.transformationTicks = variant == 0 ? 208 : 236;
        this.getNavigation().stop();
        this.setDeltaMovement(0.0D, 0.0D, 0.0D);
    }

    private int getMode() { return this.entityData.get(DATA_MODE); }
    private int getVariant() { return this.entityData.get(DATA_VARIANT); }
    private void setMode(int mode) { this.entityData.set(DATA_MODE, mode); }

    private boolean isSurvivalPlayer(Player player) {
        if (!player.isAlive() || player.isCreative() || player.isSpectator()) return false;
        return !(player instanceof ServerPlayer serverPlayer)
                || serverPlayer.gameMode.getGameModeForPlayer() == GameType.SURVIVAL;
    }

    @Override
    public void registerControllers(AnimatableManager.ControllerRegistrar controllers) {
        controllers.add(new AnimationController<>("main", 2, this::animationPredicate));
    }

    private PlayState animationPredicate(AnimationTest<MysticalSteveEntity> state) {
        SteveAnim.Frame frame = this.animationFrame;
        state.controller().setTransitionTicks(frame.blend());
        RawAnimation animation = RawAnimation.begin();
        return state.setAndContinue(frame.loop()
                ? animation.thenLoop(frame.name())
                : animation.thenPlayAndHold(frame.name()));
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
            if (getMode() >= TRANSFORMING) return false;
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
            if (this.target == null) return;
            getNavigation().stop();
            getLookControl().setLookAt(this.target, 30.0F, 30.0F);
            if (distanceToSqr(this.target) <= 6.25D) beginTransformation();
        }

        @Override
        public void stop() {
            this.target = null;
            if (getMode() == WATCHING) setMode(NORMAL);
        }
    }

    private final class CrawlerHuntGoal extends Goal {
        private Player target;
        private int repathDelay;
        private int attackCooldown;

        private CrawlerHuntGoal() {
            setFlags(EnumSet.of(Goal.Flag.MOVE, Goal.Flag.LOOK));
        }

        @Override
        public boolean canUse() {
            if (getMode() != CRAWLER) return false;
            this.target = level().getEntitiesOfClass(Player.class,
                            getBoundingBox().inflate(28.0D),
                            MysticalSteveEntity.this::isSurvivalPlayer)
                    .stream()
                    .min(Comparator.comparingDouble(MysticalSteveEntity.this::distanceToSqr))
                    .orElse(null);
            return this.target != null;
        }

        @Override
        public boolean canContinueToUse() {
            return getMode() == CRAWLER && this.target != null
                    && isSurvivalPlayer(this.target)
                    && distanceToSqr(this.target) <= 784.0D;
        }

        @Override
        public void start() {
            this.repathDelay = 0;
            this.attackCooldown = 20;
        }

        @Override
        public void tick() {
            if (this.target == null) return;
            getLookControl().setLookAt(this.target, 35.0F, 35.0F);

            double distance = distanceToSqr(this.target);
            if (this.repathDelay-- <= 0) {
                // Slow, deliberate approach nearby; a sudden faster pursuit at range.
                double chaseSpeed = distance > 64.0D ? 1.30D : 0.65D;
                getNavigation().moveTo(this.target, chaseSpeed);
                this.repathDelay = 8;
            }

            if (distance <= 3.2D && hasLineOfSight(this.target)) {
                if (this.attackCooldown > 0) this.attackCooldown--;
                if (this.attackCooldown <= 0) {
                    doHurtTarget((ServerLevel) level(), this.target);
                    this.attackCooldown = 28;
                }
            }
        }

        @Override
        public void stop() {
            getNavigation().stop();
            this.target = null;
        }
    }
}
