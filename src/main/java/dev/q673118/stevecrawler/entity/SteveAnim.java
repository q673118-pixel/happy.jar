package dev.q673118.stevecrawler.entity;

/** Server-authoritative GeckoLib state machine; state and variant sync via entity data. */
public final class SteveAnim {
    public enum State {
        POSE_STEVE("steve_pose", true, 0, false),
        STEVE_IDLE("steve_idle", true, 0, false),
        STEVE_START("steve_walk_start", false, 16, false),
        STEVE_WALK("steve_walk", true, 0, false),
        STEVE_STOP("steve_walk_stop", false, 20, false),
        TRANSFORM("steve_transform", false, 148, false),
        IDLE("crawler_idle", true, 0, true),
        WALK_START("crawler_walk_start", false, 8, true),
        WALK("crawler_walk", true, 0, true),
        WALK_STOP("crawler_walk_stop", false, 12, true),
        RUN_START("crawler_run_start", false, 8, true),
        RUN("crawler_run", true, 0, true),
        RUN_STOP("crawler_run_stop", false, 16, true),
        WALK_TO_RUN("crawler_walk_to_run", false, 6, true),
        RUN_TO_WALK("crawler_run_to_walk", false, 8, true),
        DEATH("crawler_death", false, 172, true),
        CORPSE("crawler_corpse", false, 0, true);

        private final String animation;
        private final boolean loop;
        private final int durationTicks;
        private final boolean crawlerClip;

        State(String animation, boolean loop, int durationTicks, boolean crawlerClip) {
            this.animation = animation;
            this.loop = loop;
            this.durationTicks = durationTicks;
            this.crawlerClip = crawlerClip;
        }

        public String animationName(boolean secondVariant) {
            if (this == TRANSFORM && secondVariant) return "steve_transform_2";
            return crawlerClip && secondVariant ? animation + "_2" : animation;
        }

        int durationTicks(boolean secondVariant) {
            if (this == TRANSFORM && secondVariant) return 216;
            if (this == DEATH && secondVariant) return 156;
            return durationTicks;
        }

        boolean isTransition() {
            return !loop && this != TRANSFORM && this != DEATH && this != CORPSE;
        }
    }

    public record Frame(String name, boolean loop, int blend, int stateId,
                        boolean locksMovement) {}

    private State state = State.STEVE_IDLE;
    private int ticks;
    private int blend;
    private double smoothedSpeed;
    private int movementGraceTicks;
    private int stationaryTicks;
    private boolean lockRunStart;

    public Frame tick(double dx, double dz, long sinceTransform,
                      boolean secondVariant, double nearestPlayerDistance) {
        double instantaneousSpeed = Math.sqrt(dx * dx + dz * dz) * 20.0D;
        smoothedSpeed += (instantaneousSpeed - smoothedSpeed) * 0.5D;
        boolean physicallyMoving = smoothedSpeed > (isStationaryState() ? 0.15D : 0.05D);
        if (physicallyMoving) stationaryTicks = 0;
        else stationaryTicks++;
        boolean grace = movementGraceTicks > 0;
        if (grace) movementGraceTicks--;
        boolean moving = physicallyMoving || grace;
        boolean running = smoothedSpeed > (isRunState() ? 2.2D : 2.7D)
                || (grace && state == State.RUN);
        boolean playerClose = nearestPlayerDistance <= 10.0D;

        // Transformation is server-timed and cannot be interrupted by movement.
        if (sinceTransform >= 0L) {
            if (sinceTransform < State.TRANSFORM.durationTicks(secondVariant))
                return enter(State.TRANSFORM, nearestPlayerDistance, secondVariant);
            if (state == State.TRANSFORM || !state.crawlerClip)
                return enter(State.IDLE, nearestPlayerDistance, secondVariant);
        }

        if (state.isTransition()) {
            State interrupted = interruptedTransition(moving, running, playerClose);
            if (interrupted != state)
                return enter(interrupted, nearestPlayerDistance, secondVariant);
            ticks++;
            if (ticks < state.durationTicks(secondVariant)) return frame(secondVariant);
            return enter(completedTransition(moving, running, playerClose),
                    nearestPlayerDistance, secondVariant);
        }

        State next = state;
        switch (state) {
            case STEVE_IDLE -> { if (moving) next = State.STEVE_START; }
            case STEVE_WALK -> { if (!moving) next = State.STEVE_STOP; }
            case IDLE -> {
                if (moving) {
                    if (playerClose) next = State.RUN;
                    else if (running) next = State.RUN_START;
                    else next = State.WALK_START;
                }
            }
            case WALK -> {
                if (!moving && stationaryTicks >= 4) next = State.WALK_STOP;
                else if (moving && running) next = State.WALK_TO_RUN;
            }
            case RUN -> {
                if (!moving && stationaryTicks >= 4) next = State.RUN_STOP;
                else if (moving && !running) next = State.RUN_TO_WALK;
            }
            default -> { }
        }
        return next == state ? frame(secondVariant)
                : enter(next, nearestPlayerDistance, secondVariant);
    }

    private State interruptedTransition(boolean moving, boolean running, boolean playerClose) {
        return switch (state) {
            case STEVE_START -> moving ? state : State.STEVE_STOP;
            case STEVE_STOP -> moving ? State.STEVE_START : state;
            case WALK_START -> !moving ? State.IDLE
                    : running ? (playerClose ? State.RUN : State.WALK_TO_RUN) : state;
            case WALK_STOP -> moving ? (running ? State.RUN_START : State.WALK_START) : state;
            case RUN_START -> !moving ? State.IDLE : !running ? State.WALK_START : state;
            case RUN_STOP -> moving ? (running ? State.RUN_START : State.WALK_START) : state;
            case WALK_TO_RUN -> !moving ? State.IDLE : !running ? State.WALK : state;
            case RUN_TO_WALK -> !moving ? State.IDLE : running ? State.RUN : state;
            default -> state;
        };
    }

    private State completedTransition(boolean moving, boolean running, boolean playerClose) {
        return switch (state) {
            case STEVE_START -> moving ? State.STEVE_WALK : State.STEVE_IDLE;
            case STEVE_STOP -> moving ? State.STEVE_START : State.STEVE_IDLE;
            case WALK_START -> running && !playerClose ? State.WALK_TO_RUN : State.WALK;
            case WALK_STOP, RUN_STOP -> State.IDLE;
            case RUN_START, WALK_TO_RUN -> State.RUN;
            case RUN_TO_WALK -> State.WALK;
            default -> state;
        };
    }

    private boolean isStationaryState() {
        return state == State.POSE_STEVE || state == State.STEVE_IDLE
                || state == State.STEVE_STOP || state == State.IDLE
                || state == State.RUN_STOP || state == State.WALK_STOP;
    }

    private boolean isRunState() {
        return state == State.RUN || state == State.RUN_START
                || state == State.WALK_TO_RUN || state == State.RUN_TO_WALK;
    }

    private Frame enter(State next, double nearestPlayerDistance, boolean secondVariant) {
        if (next != state) {
            blend = blendTicks(next);
            state = next;
            ticks = 0;
            if (next == State.RUN || next == State.WALK) {
                movementGraceTicks = 8;
                stationaryTicks = 0;
            }
            lockRunStart = next == State.RUN_START && nearestPlayerDistance > 10.0D;
        }
        return frame(secondVariant);
    }

    private Frame frame(boolean secondVariant) {
        boolean locksMovement = switch (state) {
            case TRANSFORM, WALK_START, WALK_STOP, RUN_STOP -> true;
            case RUN_START -> lockRunStart;
            default -> false;
        };
        return new Frame(state.animationName(secondVariant), state.loop, blend,
                state.ordinal(), locksMovement);
    }

    public static Frame frameForState(int stateId, boolean secondVariant) {
        State[] values = State.values();
        State state = stateId >= 0 && stateId < values.length
                ? values[stateId] : State.STEVE_IDLE;
        boolean lock = switch (state) {
            case TRANSFORM, WALK_START, WALK_STOP, RUN_START, RUN_STOP -> true;
            default -> false;
        };
        int blend = switch (state) {
            case TRANSFORM, DEATH, CORPSE -> 0;
            case RUN, RUN_START, WALK_TO_RUN, RUN_TO_WALK -> 1;
            case STEVE_IDLE, STEVE_WALK, IDLE, WALK -> 4;
            default -> 2;
        };
        return new Frame(state.animationName(secondVariant), state.loop,
                blend, state.ordinal(), lock);
    }

    private static int blendTicks(State next) {
        return switch (next) {
            case TRANSFORM, DEATH, CORPSE -> 0;
            case RUN, RUN_START, WALK_TO_RUN, RUN_TO_WALK -> 1;
            case STEVE_IDLE, STEVE_WALK, IDLE, WALK -> 4;
            default -> 2;
        };
    }
}
