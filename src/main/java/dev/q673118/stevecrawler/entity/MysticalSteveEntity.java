package dev.q673118.stevecrawler.entity;

import dev.q673118.stevecrawler.SteveCrawlerMod;
import dev.q673118.stevecrawler.damage.DamageVfx;
import net.minecraft.network.syncher.EntityDataAccessor;
import net.minecraft.network.syncher.EntityDataSerializers;
import net.minecraft.network.syncher.SynchedEntityData;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.world.damagesource.DamageSource;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.world.level.storage.ValueInput;
import net.minecraft.world.level.storage.ValueOutput;
import net.minecraft.world.entity.Entity;
import net.minecraft.core.BlockPos;
import net.minecraft.tags.BlockTags;
import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.Mob;
import net.minecraft.world.entity.ai.attributes.AttributeSupplier;
import net.minecraft.world.entity.ai.attributes.Attributes;
import net.minecraft.world.entity.ai.goal.FloatGoal;
import net.minecraft.world.entity.ai.goal.Goal;
import net.minecraft.world.entity.ai.goal.RandomStrollGoal;
import net.minecraft.world.entity.PathfinderMob;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.level.GameType;
import net.minecraft.world.level.ClipContext;
import net.minecraft.world.level.Level;
import net.minecraft.world.phys.Vec3;
import net.minecraft.world.phys.HitResult;
import net.minecraft.util.Mth;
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
    private static final double STEVE_DETECTION_RANGE = 50.0D;
    private static final double CRAWLER_DETECTION_RANGE = 160.0D;
    private static final int ATTACK_COOLDOWN_TICKS = 10;

    private static final EntityDataAccessor<Integer> DATA_MODE =
            SynchedEntityData.defineId(MysticalSteveEntity.class, EntityDataSerializers.INT);
    private static final EntityDataAccessor<Integer> DATA_VARIANT =
            SynchedEntityData.defineId(MysticalSteveEntity.class, EntityDataSerializers.INT);
    private static final EntityDataAccessor<Long> DATA_TRANSFORM_START =
            SynchedEntityData.defineId(MysticalSteveEntity.class, EntityDataSerializers.LONG);
    private static final EntityDataAccessor<Integer> DATA_ANIMATION_STATE =
            SynchedEntityData.defineId(MysticalSteveEntity.class, EntityDataSerializers.INT);
    private static final EntityDataAccessor<Long> DATA_DEATH_START =
            SynchedEntityData.defineId(MysticalSteveEntity.class, EntityDataSerializers.LONG);

    private final AnimatableInstanceCache geoCache = GeckoLibUtil.createInstanceCache(this);
    private final SteveAnim animationState = new SteveAnim();
    private SteveAnim.Frame animationFrame = new SteveAnim.Frame(
            "steve_idle", true, 0, SteveAnim.State.STEVE_IDLE.ordinal(), false);
    private boolean wasMovementLocked;
    private float lastTravelYaw;
    private boolean hasTravelYaw;
    private Player activeHuntTarget;
    private int transformationTicks;
    private float lockedYaw;
    private float lockedPitch;
    private float lockedHeadYaw;
    private float lockedBodyYaw;

    public MysticalSteveEntity(EntityType<? extends PathfinderMob> type, Level level) {
        super(type, level);
        // The crawler is extremely durable, but must remain killable in Survival.
        this.setInvulnerable(false);
        // This entity must not be removed by vanilla distance-based despawning.
        this.setPersistenceRequired();
    }

    public static AttributeSupplier.Builder createAttributes() {
        return Mob.createMobAttributes()
                .add(Attributes.MAX_HEALTH, 500.0D)
                .add(Attributes.MOVEMENT_SPEED, 0.36D)
                .add(Attributes.ATTACK_DAMAGE, 24.0D)
                .add(Attributes.FOLLOW_RANGE, CRAWLER_DETECTION_RANGE)
                .add(Attributes.STEP_HEIGHT, 1.0D);
    }

    @Override
    protected void defineSynchedData(SynchedEntityData.Builder builder) {
        super.defineSynchedData(builder);
        builder.define(DATA_MODE, NORMAL);
        builder.define(DATA_VARIANT, 0);
        builder.define(DATA_TRANSFORM_START, -1L);
        builder.define(DATA_ANIMATION_STATE, SteveAnim.State.STEVE_IDLE.ordinal());
        builder.define(DATA_DEATH_START, -1L);
    }

    @Override
    protected void addAdditionalSaveData(ValueOutput output) {
        super.addAdditionalSaveData(output);
        output.putInt("SteveCrawlerMode", getMode());
        output.putInt("SteveCrawlerVariant", getVariant());
        output.putLong("SteveCrawlerTransformStart", this.entityData.get(DATA_TRANSFORM_START));
        output.putLong("SteveCrawlerDeathStart", this.entityData.get(DATA_DEATH_START));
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
        long deathStart = input.getLongOr("SteveCrawlerDeathStart", -1L);
        if (deathStart >= 0L || this.isDeadOrDying()) {
            // Resume an in-progress death sequence after chunk/world reload.
            // Legacy already-dead saves are restored directly at the final pose.
            if (deathStart < 0L) {
                deathStart = this.level().getGameTime() - deathDurationTicks(variant);
            }
            boolean deathFinished = this.isDeadOrDying()
                    || this.level().getGameTime() - deathStart >= deathDurationTicks(variant);
            this.entityData.set(DATA_ANIMATION_STATE, (deathFinished
                    ? SteveAnim.State.CORPSE : SteveAnim.State.DEATH).ordinal());
            this.entityData.set(DATA_DEATH_START, deathStart);
            setNoAi(true);
            setNoGravity(true);
            setDeltaMovement(Vec3.ZERO);
        } else {
            this.entityData.set(DATA_DEATH_START, -1L);
        }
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
                this.transformationTicks = variant == 1 ? 216 : 148;
                this.entityData.set(DATA_ANIMATION_STATE, SteveAnim.State.TRANSFORM.ordinal());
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
    }

    @Override
    public void tick() {
        super.tick();

        long deathStart = this.entityData.get(DATA_DEATH_START);
        if (deathStart >= 0L) {
            setNoGravity(true);
            if (!this.level().isClientSide()) {
                setNoAi(true);
                getNavigation().stop();
                setDeltaMovement(Vec3.ZERO);
                boolean finished = this.level().getGameTime() - deathStart
                        >= deathDurationTicks(getVariant());
                if (finished) {
                    if (!this.isDeadOrDying()) {
                        setHealth(0.0F);
                        DamageSource source = getLastDamageSource();
                        die(source != null ? source : this.level().damageSources().generic());
                    }
                    this.entityData.set(DATA_ANIMATION_STATE, SteveAnim.State.CORPSE.ordinal());
                } else {
                    this.entityData.set(DATA_ANIMATION_STATE, SteveAnim.State.DEATH.ordinal());
                }
            }
            this.animationFrame = SteveAnim.frameForState(
                    this.entityData.get(DATA_ANIMATION_STATE), getVariant() == 1);
            return;
        }

        // Compatibility fallback for deaths caused by commands or external mods.
        if (this.isDeadOrDying()) {
            if (!this.level().isClientSide()) {
                this.entityData.set(DATA_DEATH_START,
                        this.level().getGameTime() - deathDurationTicks(getVariant()));
                this.entityData.set(DATA_ANIMATION_STATE, SteveAnim.State.CORPSE.ordinal());
                setNoAi(true);
                setNoGravity(true);
                getNavigation().stop();
                setDeltaMovement(Vec3.ZERO);
            }
            this.animationFrame = SteveAnim.frameForState(
                    SteveAnim.State.CORPSE.ordinal(), getVariant() == 1);
            return;
        }

        if (this.level().isClientSide()) {
            // The server owns transition timing; clients only render its synchronized state.
            this.animationFrame = SteveAnim.frameForState(
                    this.entityData.get(DATA_ANIMATION_STATE), getVariant() == 1);
            return;
        }

        long startedAt = this.entityData.get(DATA_TRANSFORM_START);
        long sinceTransform = startedAt < 0L ? -1L
                : Math.max(0L, this.level().getGameTime() - startedAt);
        double nearestPlayerDistance = this.level().players().stream()
                .filter(this::isSurvivalPlayer)
                .mapToDouble(this::distanceTo)
                .min()
                .orElse(Double.MAX_VALUE);

        SteveAnim.Frame previousFrame = this.animationFrame;
        this.animationFrame = this.animationState.tick(
                this.getX() - this.xo,
                this.getZ() - this.zo,
                sinceTransform,
                getVariant() == 1,
                nearestPlayerDistance);
        if (previousFrame.stateId() != this.animationFrame.stateId()) {
            this.entityData.set(DATA_ANIMATION_STATE, this.animationFrame.stateId());
        }

        if (this.animationFrame.locksMovement()) {
            // Cancel the first movement step when a stationary transition begins.
            if (!wasMovementLocked && getMode() != TRANSFORMING) {
                setPos(this.xo, getY(), this.zo);
            }
            getNavigation().stop();
            setDeltaMovement(0.0D, getDeltaMovement().y, 0.0D);
        }
        wasMovementLocked = this.animationFrame.locksMovement();

        // During a hunt, the victim is the only permitted facing direction.
        // Never derive yaw from velocity/path nodes: those can oscillate at corners.
        if (getMode() == CRAWLER && activeHuntTarget != null
                && activeHuntTarget.isAlive() && isSurvivalPlayer(activeHuntTarget)) {
            faceTarget(activeHuntTarget);
        }

        if (getMode() == TRANSFORMING) {
            setYRot(lockedYaw);
            setXRot(lockedPitch);
            setYHeadRot(lockedHeadYaw);
            setYBodyRot(lockedBodyYaw);
            yRotO = lockedYaw;
            xRotO = lockedPitch;
            yHeadRotO = lockedHeadYaw;
            yBodyRotO = lockedBodyYaw;
            getNavigation().stop();
            setDeltaMovement(0.0D, getDeltaMovement().y, 0.0D);
            if (transformationTicks > 0) transformationTicks--;
            if (transformationTicks <= 0) {
                setMode(CRAWLER);
                SteveCrawlerMod.LOGGER.debug(
                        "Mystical Steve finished transformation; variant={}", getVariant());
            }
        }
    }

    /**
     * Intercepts the lethal hit so the crawler can finish its death animation
     * before entering vanilla's dying state. The corpse is this same entity,
     * retained by tickDeath() in its final death-model pose.
     */
    @Override
    public boolean hurtServer(ServerLevel serverLevel, DamageSource source, float amount) {
        if (this.entityData.get(DATA_DEATH_START) >= 0L || this.isDeadOrDying()) {
            return false;
        }
        if (this.isInvulnerableTo(serverLevel, source)) {
            return false;
        }

        if (amount >= getHealth() + getAbsorptionAmount()) {
            // Apply a non-lethal portion through vanilla first so hit feedback,
            // attacker tracking, and combat bookkeeping still run.
            float safeDamage = Math.max(0.01F, getHealth() - 1.0F);
            if (!super.hurtServer(serverLevel, source, safeDamage)) {
                return false;
            }

            setAbsorptionAmount(0.0F);
            setHealth(1.0F);
            beginDeathSequence();
            return true;
        }

        return super.hurtServer(serverLevel, source, amount);
    }

    private void beginDeathSequence() {
        this.entityData.set(DATA_DEATH_START, this.level().getGameTime());
        this.entityData.set(DATA_ANIMATION_STATE, SteveAnim.State.DEATH.ordinal());
        setNoAi(true);
        setNoGravity(true);
        getNavigation().stop();
        this.activeHuntTarget = null;
        setDeltaMovement(Vec3.ZERO);
        DamageVfx.onDeathSequence(this);
    }

    public boolean isDeathSequenceActive() {
        return this.entityData.get(DATA_DEATH_START) >= 0L;
    }

    public int getDeathDurationTicks() {
        return deathDurationTicks(getVariant());
    }

    private static int deathDurationTicks(int variant) {
        // Exact lengths from the canonical mystical_steve.animation.json.
        return variant == 1 ? 156 : 172;
    }

    private void beginTransformation() {
        if (getMode() == TRANSFORMING || getMode() == CRAWLER) return;
        lockedYaw = getYRot();
        lockedPitch = getXRot();
        lockedHeadYaw = getYHeadRot();
        lockedBodyYaw = this.yBodyRot;
        lastTravelYaw = lockedYaw;
        hasTravelYaw = true;
        int variant = this.random.nextBoolean() ? 1 : 0;
        this.entityData.set(DATA_VARIANT, variant);
        this.entityData.set(DATA_TRANSFORM_START, this.level().getGameTime());
        this.entityData.set(DATA_MODE, TRANSFORMING);
        this.entityData.set(DATA_ANIMATION_STATE, SteveAnim.State.TRANSFORM.ordinal());
        this.transformationTicks = variant == 0 ? 148 : 216;
        getNavigation().stop();
        setDeltaMovement(0.0D, 0.0D, 0.0D);
    }

    private void faceTarget(Player target) {
        double dx = target.getX() - getX();
        double dz = target.getZ() - getZ();
        if (dx * dx + dz * dz < 1.0E-6D) return;
        float yaw = (float) (Math.atan2(dz, dx) * (180.0D / Math.PI)) - 90.0F;
        setYRot(yaw);
        setYBodyRot(yaw);
        setYHeadRot(yaw);
        yRotO = yaw;
        yBodyRotO = yaw;
        yHeadRotO = yaw;
        lastTravelYaw = yaw;
        hasTravelYaw = true;
    }

    private boolean isInCrawlerAttackRange(Player target) {
        // The rendered GeckoLib model is substantially larger than the physical
        // entity box. Expand the attack envelope so visible close contact can hit,
        // while keeping the check tied to actual target-box intersection.
        return getBoundingBox().inflate(3.5D, 2.5D, 3.5D)
                .intersects(target.getBoundingBox());
    }

    private int getMode() { return this.entityData.get(DATA_MODE); }
    private int getVariant() { return this.entityData.get(DATA_VARIANT); }
    private void setMode(int mode) { this.entityData.set(DATA_MODE, mode); }

    /**
     * Vanilla LivingEntity.hasLineOfSight(Entity) stops its ray test at 128 blocks.
     * Happy's detection radius is 160 blocks, so perform the same block ray test
     * directly to keep the configured detection range effective.
     */
    private boolean hasExtendedLineOfSight(Player target) {
        return this.level().clip(new ClipContext(
                this.getEyePosition(),
                target.getEyePosition(),
                ClipContext.Block.COLLIDER,
                ClipContext.Fluid.NONE,
                this
        )).getType() == HitResult.Type.MISS;
    }

    private boolean isPlayerLookingAtMe(Player player) {
        Vec3 toSteve = getEyePosition().subtract(player.getEyePosition());
        if (toSteve.lengthSqr() < 1.0E-6D) return true;
        Vec3 direction = toSteve.normalize();
        if (player.getViewVector(1.0F).normalize().dot(direction) < 0.94D) return false;
        return level().clip(new ClipContext(
                player.getEyePosition(), getEyePosition(),
                ClipContext.Block.COLLIDER, ClipContext.Fluid.NONE, player
        )).getType() == HitResult.Type.MISS;
    }

    /**
     * A roof alone is not enough: leaves and logs are ignored so a forest canopy
     * does not accidentally disable the outdoor stalking behaviour.
     */
    private boolean isIndoorPosition(BlockPos origin) {
        if (level().canSeeSky(origin)) return false;
        int coveredSamples = 0;
        int[][] offsets = {{0, 0}, {2, 0}, {-2, 0}, {0, 2}, {0, -2}};
        for (int[] offset : offsets) {
            Vec3 from = new Vec3(origin.getX() + 0.5D + offset[0],
                    origin.getY() + 1.6D, origin.getZ() + 0.5D + offset[1]);
            Vec3 to = from.add(0.0D, 12.0D, 0.0D);
            HitResult hit = level().clip(new ClipContext(from, to,
                    ClipContext.Block.COLLIDER, ClipContext.Fluid.NONE, this));
            if (hit.getType() != HitResult.Type.BLOCK) continue;
            BlockPos hitPos = BlockPos.containing(hit.getLocation());
            var state = level().getBlockState(hitPos);
            if (!state.is(BlockTags.LEAVES) && !state.is(BlockTags.LOGS)) {
                coveredSamples++;
            }
        }
        return coveredSamples >= 3;
    }

    private Vec3 findHiddenApproachPosition(Player player) {
        Vec3 towardPlayer = player.position().subtract(position());
        Vec3 horizontal = new Vec3(towardPlayer.x, 0.0D, towardPlayer.z);
        double distance = horizontal.length();
        if (distance <= 11.5D) return null;

        Vec3 direction = horizontal.normalize();
        double step = Math.min(8.0D, distance - 11.5D);
        Vec3 side = new Vec3(-direction.z, 0.0D, direction.x);
        double[] sideOffsets = {0.0D, 2.0D, -2.0D, 4.0D, -4.0D};

        for (double sideOffset : sideOffsets) {
            double x = getX() + direction.x * step + side.x * sideOffset;
            double z = getZ() + direction.z * step + side.z * sideOffset;
            Vec3 candidateDirection = new Vec3(x - player.getX(), 0.0D, z - player.getZ());
            if (candidateDirection.lengthSqr() < 1.0E-6D) continue;
            // Keep the destination outside the player's forward view cone.
            if (player.getViewVector(1.0F).normalize()
                    .dot(candidateDirection.normalize()) > 0.20D) continue;

            for (int yOffset : new int[]{0, -1, 1, -2, 2}) {
                double y = getY() + yOffset;
                BlockPos feet = BlockPos.containing(x, y, z);
                if (!level().hasChunkAt(feet)) continue;
                if (!level().getBlockState(feet.below()).blocksMotion()) continue;
                if (level().getBlockState(feet).blocksMotion()
                        || level().getBlockState(feet.above()).blocksMotion()) continue;
                if (!level().getFluidState(feet).isEmpty()
                        || !level().getFluidState(feet.above()).isEmpty()) continue;

                var destinationBox = getBoundingBox().move(x - getX(), y - getY(), z - getZ());
                if (level().noCollision(this, destinationBox)) {
                    return new Vec3(x, y, z);
                }
            }
        }
        return null;
    }

    private boolean isSurvivalPlayer(Player player) {
        if (!player.isAlive() || player.isCreative() || player.isSpectator()) return false;
        return !(player instanceof ServerPlayer serverPlayer)
                || serverPlayer.gameMode.getGameModeForPlayer() == GameType.SURVIVAL;
    }

    private boolean isCorpse() {
        return this.entityData.get(DATA_DEATH_START) >= 0L && this.isDeadOrDying();
    }

    @Override
    public boolean isPushable() {
        return isCorpse() || super.isPushable();
    }

    @Override
    public boolean canBeCollidedWith(Entity other) {
        return isCorpse() || super.canBeCollidedWith(other);
    }

    @Override
    protected void tickDeath() {
        // Keep the corpse in the world. GeckoLib plays death_crawler / death_crawler_2
        // and holds its final pose instead of vanilla removing the entity after 20 ticks.
    }

    @Override
    public void registerControllers(AnimatableManager.ControllerRegistrar controllers) {
        // The main controller always owns a valid living/death clip.
        // Blood visibility is controlled by the selected animation, not a second controller.
        controllers.add(new AnimationController<>("main", 0, this::animationPredicate));
    }

    private PlayState animationPredicate(AnimationTest<MysticalSteveEntity> state) {
        SteveAnim.Frame frame = SteveAnim.frameForState(
                this.entityData.get(DATA_ANIMATION_STATE), getVariant() == 1);
        state.controller().setTransitionTicks(frame.blend());
        RawAnimation animation = RawAnimation.begin();
        PlayState result = state.setAndContinue(frame.loop()
                ? animation.thenLoop(frame.name())
                : animation.thenPlayAndHold(frame.name()));

        // Resume a corpse animation at its absolute server-synchronized age
        // if GeckoLib rebuilds the controller after the entity was out of view.
        if (frame.stateId() == SteveAnim.State.DEATH.ordinal()) {
            long deathStart = this.entityData.get(DATA_DEATH_START);
            if (deathStart >= 0L) {
                double elapsedSeconds = Math.max(0L,
                        this.level().getGameTime() - deathStart) / 20.0D;
                state.controller().setAnimationTime(elapsedSeconds);
            }
        }

        return result;
    }

    @Override
    public AnimatableInstanceCache getAnimatableInstanceCache() {
        return this.geoCache;
    }

    private final class PlayerWatchGoal extends Goal {
        private Player target;
        private Vec3 lastKnownPosition;
        private int lostSightTicks;
        private int notWatchedTicks;
        private int repathTicks;

        private PlayerWatchGoal() {
            setFlags(EnumSet.of(Goal.Flag.MOVE, Goal.Flag.LOOK));
        }

        @Override
        public boolean canUse() {
            if (getMode() >= TRANSFORMING) return false;
            target = level().getEntitiesOfClass(Player.class,
                            getBoundingBox().inflate(STEVE_DETECTION_RANGE),
                            player -> isSurvivalPlayer(player)
                                    && distanceToSqr(player) <= STEVE_DETECTION_RANGE * STEVE_DETECTION_RANGE
                                    && hasExtendedLineOfSight(player))
                    .stream().min(Comparator.comparingDouble((Player candidate) -> MysticalSteveEntity.this.distanceToSqr(candidate)))
                    .orElse(null);
            return target != null;
        }

        @Override
        public boolean canContinueToUse() {
            if (target == null || !target.isAlive() || !isSurvivalPlayer(target)
                    || distanceToSqr(target) > STEVE_DETECTION_RANGE * STEVE_DETECTION_RANGE
                    || getMode() >= TRANSFORMING) {
                return false;
            }
            return isIndoorPosition(target.blockPosition()) ? lostSightTicks <= 200 : lostSightTicks <= 40;
        }

        @Override
        public void start() {
            getNavigation().stop();
            lostSightTicks = 0;
            notWatchedTicks = 0;
            repathTicks = 0;
            lastKnownPosition = target.position();
            setMode(WATCHING);
        }

        @Override
        public void tick() {
            if (target == null) return;

            double distanceSqr = distanceToSqr(target);
            if (distanceSqr <= 100.0D) {
                beginTransformation();
                return;
            }

            boolean visible = hasExtendedLineOfSight(target);
            if (visible) {
                lostSightTicks = 0;
                lastKnownPosition = target.position();
            } else {
                lostSightTicks++;
            }

            boolean indoors = isIndoorPosition(target.blockPosition());
            if (indoors) {
                // Indoors the entity approaches on foot, even while the player watches.
                notWatchedTicks = 0;
                getLookControl().setLookAt(target, 30.0F, 30.0F);
                if (repathTicks-- <= 0) {
                    getNavigation().stop();
                    Vec3 destination = visible ? target.position() : lastKnownPosition;
                    if (destination != null) {
                        getNavigation().moveTo(destination.x, destination.y, destination.z, 0.85D);
                    }
                    repathTicks = 10;
                }
                return;
            }

            getNavigation().stop();
            setDeltaMovement(0.0D, getDeltaMovement().y, 0.0D);

            // Keep Elliot's head tracking the selected player outdoors as well as indoors.
            // LOOK is owned by this goal, so no other goal should overwrite this target.
            getLookControl().setLookAt(target, 30.0F, 30.0F);

            if (isPlayerLookingAtMe(target)) {
                // Outside, Elliot freezes completely while the player is watching him,
                // but continues looking directly at the player.
                notWatchedTicks = 0;
                return;
            }

            notWatchedTicks++;
            if (notWatchedTicks >= 200) {
                Vec3 destination = findHiddenApproachPosition(target);
                if (destination != null) {
                    teleportTo(destination.x, destination.y, destination.z);
                    getNavigation().stop();
                    setDeltaMovement(Vec3.ZERO);
                    faceTarget(target);
                    notWatchedTicks = 0;
                    lastKnownPosition = target.position();
                    if (target instanceof ServerPlayer serverPlayer) {
                        dev.q673118.stevecrawler.vfx.GlitchVfx.send(serverPlayer);
                    }
                } else {
                    // Retry occasionally rather than recalculating a destination every tick.
                    notWatchedTicks = 180;
                }
            }
        }

        @Override
        public void stop() {
            getNavigation().stop();
            target = null;
            lastKnownPosition = null;
            lostSightTicks = 0;
            notWatchedTicks = 0;
            repathTicks = 0;
            if (getMode() == WATCHING) setMode(NORMAL);
        }
    }

    private final class CrawlerHuntGoal extends Goal {
        private static final double REPATH_DISTANCE_SQR = 0.5D;
        private static final int MIN_REPATH_INTERVAL = 5;
        private static final int STUCK_RECOVERY_INTERVAL = 10;

        private Player target;
        private Vec3 lastKnownPosition;
        private Vec3 lastPathTarget;
        private int lostSightTicks;
        private int repathCooldown;
        private int stuckRecoveryCooldown;
        private int attackCooldown;
        private boolean animationPaused;

        private CrawlerHuntGoal() {
            // Hunting exclusively owns both movement and look. No other goal or
            // look controller may redirect the crawler away from its current victim.
            setFlags(EnumSet.of(Goal.Flag.MOVE, Goal.Flag.LOOK));
        }

        @Override
        public boolean canUse() {
            if (getMode() != CRAWLER) return false;
            target = level().getEntitiesOfClass(Player.class,
                            getBoundingBox().inflate(CRAWLER_DETECTION_RANGE),
                            player -> isSurvivalPlayer(player)
                                    && distanceToSqr(player) <= CRAWLER_DETECTION_RANGE * CRAWLER_DETECTION_RANGE
                                    && hasExtendedLineOfSight(player))
                    .stream()
                    .min(Comparator.comparingDouble(MysticalSteveEntity.this::distanceToSqr))
                    .orElse(null);
            return target != null;
        }

        @Override
        public boolean canContinueToUse() {
            return getMode() == CRAWLER
                    && target != null
                    && target.isAlive()
                    && isSurvivalPlayer(target)
                    && distanceToSqr(target) <= CRAWLER_DETECTION_RANGE * CRAWLER_DETECTION_RANGE
                    && lostSightTicks <= 100;
        }

        @Override
        public void start() {
            lostSightTicks = 0;
            repathCooldown = 0;
            stuckRecoveryCooldown = 0;
            attackCooldown = 10;
            lastKnownPosition = target.position();
            lastPathTarget = null;
            activeHuntTarget = target;
            updateHuntPath(true);
        }

        @Override
        public void tick() {
            if (target == null) return;

            activeHuntTarget = target;
            // Face the victim every tick, including while moving around obstacles.
            // This deliberately ignores navigation velocity and intermediate nodes.
            faceTarget(target);
            getLookControl().setLookAt(target, 360.0F, 360.0F);

            boolean visible = hasExtendedLineOfSight(target);
            if (visible) {
                lostSightTicks = 0;
                lastKnownPosition = target.position();
            } else {
                lostSightTicks++;
            }

            if (repathCooldown > 0) repathCooldown--;
            if (stuckRecoveryCooldown > 0) stuckRecoveryCooldown--;

            // Start/stop clips marked as stationary own the movement lock.
            // Conversion clips (walk_to_run/run_to_walk) deliberately do not.
            if (animationFrame.locksMovement()) {
                getNavigation().stop();
                setDeltaMovement(0.0D, getDeltaMovement().y, 0.0D);
                animationPaused = true;
                return;
            }
            if (animationPaused) {
                animationPaused = false;
                lastPathTarget = null;
                updateHuntPath(true);
            }

            // Use Minecraft's native melee hitbox test instead of measuring the
            // distance between entity centers. Center-distance checks can allow
            // hits through vertical gaps and behave poorly when hitboxes overlap.
            boolean inAttackRange = visible && isInCrawlerAttackRange(target);

            // At melee distance, stop pathing instead of repeatedly asking the
            // navigator to reach the target's occupied block. This prevents tiny
            // corrective paths from making the crawler pivot around the victim.
            if (inAttackRange) {
                getNavigation().stop();
                faceTarget(target);
            } else {
                boolean stuck = getNavigation().isStuck();
                if (stuck) {
                    // A stuck path is not allowed to persist: discard it and
                    // calculate a fresh route to the victim/last known position.
                    if (stuckRecoveryCooldown <= 0) {
                        getNavigation().stop();
                        lastPathTarget = null;
                        updateHuntPath(true);
                        stuckRecoveryCooldown = STUCK_RECOVERY_INTERVAL;
                    }
                } else {
                    updateHuntPath(false);
                }
            }

            if (attackCooldown > 0) attackCooldown--;
            if (visible && target.isAlive()
                    && isInCrawlerAttackRange(target)
                    && attackCooldown <= 0) {
                if (doHurtTarget((ServerLevel) level(), target)) {
                    attackCooldown = ATTACK_COOLDOWN_TICKS;
                } else {
                    // Retry soon if the target was temporarily invulnerable or the
                    // vanilla attack was rejected; do not silently consume a full cooldown.
                    attackCooldown = 5;
                }
            }
        }

        private double getHuntSpeed() {
            double distance = target == null ? Double.MAX_VALUE : distanceTo(target);
            if (distance <= 10.0D || distance > 24.0D) return 1.45D;
            return 0.35D;
        }

        private void updateHuntPath(boolean force) {
            if (target == null) return;

            Vec3 destination = hasExtendedLineOfSight(target) ? target.position() : lastKnownPosition;
            if (destination == null) return;

            boolean destinationMoved = lastPathTarget == null
                    || lastPathTarget.distanceToSqr(destination) >= REPATH_DISTANCE_SQR;
            boolean pathFinished = getNavigation().isDone();

            // Once the crawler reaches the last position where it saw the player,
            // do not keep issuing an identical path every cooldown. Hold that point
            // while the sight-loss timer runs; a newly visible target will refresh it.
            boolean reachedLastKnownPosition = !hasExtendedLineOfSight(target)
                    && pathFinished
                    && lastPathTarget != null
                    && lastPathTarget.distanceToSqr(destination) < 0.25D;
            if (!force && reachedLastKnownPosition) return;

            if (!force && repathCooldown > 0) return;
            if (!force && !pathFinished && !destinationMoved) return;

            if (hasExtendedLineOfSight(target)) {
                getNavigation().moveTo(target, getHuntSpeed());
                lastPathTarget = target.position();
            } else if (lastKnownPosition != null && (force || pathFinished || destinationMoved)) {
                getNavigation().moveTo(lastKnownPosition.x, lastKnownPosition.y,
                        lastKnownPosition.z, getHuntSpeed());
                lastPathTarget = lastKnownPosition;
            }
            repathCooldown = MIN_REPATH_INTERVAL;
        }

        @Override
        public void stop() {
            getNavigation().stop();
            target = null;
            activeHuntTarget = null;
            lastKnownPosition = null;
            lastPathTarget = null;
            lostSightTicks = 0;
            repathCooldown = 0;
            stuckRecoveryCooldown = 0;
            animationPaused = false;
        }
    }
}
