package dev.q673118.stevecrawler.entity;

import dev.q673118.stevecrawler.SteveCrawlerMod;
import net.minecraft.network.syncher.EntityDataAccessor;
import net.minecraft.network.syncher.EntityDataSerializers;
import net.minecraft.network.syncher.SynchedEntityData;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.world.level.storage.ValueInput;
import net.minecraft.world.level.storage.ValueOutput;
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
import net.minecraft.world.phys.Vec3;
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
    private static final double DETECTION_RANGE = 160.0D;
    private static final double ATTACK_RANGE_SQR = 20.25D; // 4.5 blocks, including point-blank overlap
    private static final int ATTACK_COOLDOWN_TICKS = 20;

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
    private float lockedYaw;
    private float lockedPitch;
    private float lockedHeadYaw;
    private float lockedBodyYaw;

    public MysticalSteveEntity(EntityType<? extends PathfinderMob> type, Level level) {
        super(type, level);
        // The crawler is extremely durable, but must remain killable in Survival.
        this.setInvulnerable(false);
    }

    public static AttributeSupplier.Builder createAttributes() {
        return Mob.createMobAttributes()
                .add(Attributes.MAX_HEALTH, 500.0D)
                .add(Attributes.MOVEMENT_SPEED, 0.36D)
                .add(Attributes.ATTACK_DAMAGE, 12.0D)
                .add(Attributes.FOLLOW_RANGE, DETECTION_RANGE)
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
    protected void addAdditionalSaveData(ValueOutput output) {
        super.addAdditionalSaveData(output);
        output.putInt("SteveCrawlerMode", getMode());
        output.putInt("SteveCrawlerVariant", getVariant());
        output.putLong("SteveCrawlerTransformStart", this.entityData.get(DATA_TRANSFORM_START));
        output.putInt("SteveCrawlerTransformRemaining", this.transformationTicks);
        output.putFloat("SteveCrawlerLockedYaw", this.lockedYaw);
        output.putFloat("SteveCrawlerLockedPitch", this.lockedPitch);
        output.putFloat("SteveCrawlerLockedHeadYaw", this.lockedHeadYaw);
        output.putFloat("SteveCrawlerLockedBodyYaw", this.lockedBodyYaw);
    }

    @Override
    protected void readAdditionalSaveData(ValueInput input) {
        super.readAdditionalSaveData(input);
        int mode = input.getIntOr("SteveCrawlerMode", NORMAL);
        if (mode < NORMAL || mode > CRAWLER) mode = NORMAL;

        // WATCHING is transient: its PlayerWatchGoal target is not serialized.
        // Restoring this mode would leave the entity without a target and block
        // both wandering and watch-goal reacquisition after a world reload.
        // Return to NORMAL so the AI can select a visible Survival player again.
        if (mode == WATCHING) mode = NORMAL;

        int variant = input.getIntOr("SteveCrawlerVariant", 0) == 1 ? 1 : 0;

        this.entityData.set(DATA_MODE, mode);
        this.entityData.set(DATA_VARIANT, variant);
        this.entityData.set(DATA_TRANSFORM_START,
                input.getLongOr("SteveCrawlerTransformStart", -1L));
        this.transformationTicks = Math.max(0,
                input.getIntOr("SteveCrawlerTransformRemaining", 0));
        this.lockedYaw = input.getFloatOr("SteveCrawlerLockedYaw", getYRot());
        this.lockedPitch = input.getFloatOr("SteveCrawlerLockedPitch", getXRot());
        this.lockedHeadYaw = input.getFloatOr("SteveCrawlerLockedHeadYaw", getYHeadRot());
        this.lockedBodyYaw = input.getFloatOr("SteveCrawlerLockedBodyYaw", this.yBodyRot);

        // GeckoLib starts a newly loaded controller at the beginning of its clip.
        // Restart an in-progress transform with a matching full server timer so the
        // animation and AI cannot become desynchronized after a world reload.
        if (mode == TRANSFORMING) {
            if (this.transformationTicks <= 0) {
                this.setMode(CRAWLER);
            } else {
                this.transformationTicks = variant == 1 ? 236 : 208;
                this.entityData.set(DATA_TRANSFORM_START, this.level().getGameTime());
            }
        }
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
        this.goalSelector.addGoal(6, new LookAtPlayerGoal(this, Player.class, 8.0F) {
            @Override
            public boolean canUse() {
                return getMode() == NORMAL && super.canUse();
            }
        });
        this.goalSelector.addGoal(7, new RandomLookAroundGoal(this) {
            @Override
            public boolean canUse() {
                return getMode() == NORMAL && super.canUse();
            }
        });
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
            // Restore the exact orientation every server tick, after AI/look control updates.
            setYRot(lockedYaw);
            setXRot(lockedPitch);
            setYHeadRot(lockedHeadYaw);
            setYBodyRot(lockedBodyYaw);
            // Lock interpolation endpoints as well, preventing a one-frame client-side turn.
            yRotO = lockedYaw;
            xRotO = lockedPitch;
            yHeadRotO = lockedHeadYaw;
            yBodyRotO = lockedBodyYaw;
            getNavigation().stop();
            setDeltaMovement(0.0D, getDeltaMovement().y, 0.0D);
            if (transformationTicks > 0) transformationTicks--;
            if (transformationTicks <= 0) {
                setMode(CRAWLER);
                SteveCrawlerMod.LOGGER.debug("Mystical Steve finished transformation; variant={}", getVariant());
            }
        }
    }

    private void beginTransformation() {
        if (getMode() == TRANSFORMING || getMode() == CRAWLER) return;
        lockedYaw = getYRot();
        lockedPitch = getXRot();
        lockedHeadYaw = getYHeadRot();
        lockedBodyYaw = this.yBodyRot;
        int variant = this.random.nextBoolean() ? 1 : 0;
        this.entityData.set(DATA_VARIANT, variant);
        this.entityData.set(DATA_TRANSFORM_START, this.level().getGameTime());
        this.entityData.set(DATA_MODE, TRANSFORMING);
        this.transformationTicks = variant == 0 ? 208 : 236;
        getNavigation().stop();
        setDeltaMovement(0.0D, 0.0D, 0.0D);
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
        private int lostSightTicks;

        private PlayerWatchGoal() {
            setFlags(EnumSet.of(Goal.Flag.MOVE, Goal.Flag.LOOK));
        }

        @Override
        public boolean canUse() {
            if (getMode() >= TRANSFORMING) return false;
            target = level().getEntitiesOfClass(Player.class, getBoundingBox().inflate(DETECTION_RANGE),
                            player -> isSurvivalPlayer(player)
                                    && distanceToSqr(player) <= DETECTION_RANGE * DETECTION_RANGE
                                    && hasLineOfSight(player))
                    .stream().min(Comparator.comparingDouble(MysticalSteveEntity.this::distanceToSqr))
                    .orElse(null);
            return target != null;
        }

        @Override
        public boolean canContinueToUse() {
            return target != null && target.isAlive() && isSurvivalPlayer(target)
                    && distanceToSqr(target) <= DETECTION_RANGE * DETECTION_RANGE
                    && lostSightTicks <= 40 && getMode() < TRANSFORMING;
        }

        @Override
        public void start() {
            getNavigation().stop();
            lostSightTicks = 0;
            setMode(WATCHING);
        }

        @Override
        public void tick() {
            if (target == null) return;
            getNavigation().stop();
            if (hasLineOfSight(target)) {
                lostSightTicks = 0;
                getLookControl().setLookAt(target, 30.0F, 30.0F);
                if (distanceToSqr(target) <= 6.25D) beginTransformation();
            } else {
                lostSightTicks++;
            }
        }

        @Override
        public void stop() {
            target = null;
            lostSightTicks = 0;
            if (getMode() == WATCHING) setMode(NORMAL);
        }
    }

    private final class CrawlerHuntGoal extends Goal {
        private Player target;
        private Vec3 lastKnownPosition;
        private int lostSightTicks;
        private int repathDelay;
        private int stuckRecoveryCooldown;
        private int attackCooldown;

        private CrawlerHuntGoal() {
            setFlags(EnumSet.of(Goal.Flag.MOVE, Goal.Flag.LOOK));
        }

        @Override
        public boolean canUse() {
            if (getMode() != CRAWLER) return false;
            target = level().getEntitiesOfClass(Player.class, getBoundingBox().inflate(DETECTION_RANGE),
                            player -> isSurvivalPlayer(player)
                                    && distanceToSqr(player) <= DETECTION_RANGE * DETECTION_RANGE
                                    && hasLineOfSight(player))
                    .stream().min(Comparator.comparingDouble(MysticalSteveEntity.this::distanceToSqr))
                    .orElse(null);
            return target != null;
        }

        @Override
        public boolean canContinueToUse() {
            return getMode() == CRAWLER && target != null && isSurvivalPlayer(target)
                    && distanceToSqr(target) <= DETECTION_RANGE * DETECTION_RANGE
                    && lostSightTicks <= 100;
        }

        @Override
        public void start() {
            repathDelay = 0;
            attackCooldown = 10;
            lostSightTicks = 0;
            lastKnownPosition = target.position();
        }

        @Override
        public void tick() {
            if (target == null) return;
            boolean visible = hasLineOfSight(target);
            if (visible) {
                lostSightTicks = 0;
                lastKnownPosition = target.position();
                getLookControl().setLookAt(target, 35.0F, 35.0F);
            } else {
                lostSightTicks++;
            }
            // Use bounding-box centers so contact-range attacks still register when the
            // crawler and player are pressed against each other.
            double distanceSqr = getBoundingBox().getCenter().distanceToSqr(target.getBoundingBox().getCenter());

            // Minecraft's navigation detects when the mob remains near the path start.
            // Recompute with a cooldown so a blocked route does not cause per-tick path work.
            if (stuckRecoveryCooldown > 0) stuckRecoveryCooldown--;
            if (getNavigation().isStuck() && stuckRecoveryCooldown <= 0) {
                getNavigation().recomputePath();
                stuckRecoveryCooldown = 40;
                repathDelay = 0;
            }

            // Keep full chase speed at every distance; briefly search the last visible position.
            if (repathDelay-- <= 0) {
                if (visible) {
                    getNavigation().moveTo(target, 1.45D);
                } else if (lastKnownPosition != null) {
                    getNavigation().moveTo(lastKnownPosition.x, lastKnownPosition.y, lastKnownPosition.z, 1.45D);
                }
                repathDelay = 5;
            }

            if (attackCooldown > 0) attackCooldown--;
            if (visible && target.isAlive() && distanceSqr <= ATTACK_RANGE_SQR && attackCooldown <= 0) {
                // Do not let navigation's zero-distance collision prevent the melee hit.
                doHurtTarget((ServerLevel) level(), target);
                attackCooldown = ATTACK_COOLDOWN_TICKS;
            }
        }

        @Override
        public void stop() {
            getNavigation().stop();
            target = null;
            lastKnownPosition = null;
            lostSightTicks = 0;
        }
    }
}
