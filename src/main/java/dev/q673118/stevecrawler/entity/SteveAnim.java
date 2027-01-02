package dev.q673118.stevecrawler.entity;

/**
 * Server-authoritative animation state machine.
 * Movement-sensitive transitions are decided on the server and their state id
 * is synchronized to clients, so animation timing and navigation cannot diverge.
 */
public final class SteveAnim {
    public enum State {
        POSE_STEVE("steve_pose", true, 20, false),
        STEVE_IDLE("steve_idle", true, 0, false),
        STEVE_START("steve_walk_start", false, 16, false),
        STEVE_WALK("steve_walk", true, 0, false),
        STEVE_STOP("steve_walk_stop", false, 20, false),

        TRANSFORM("steve_transform", false, 148, true),
        IDLE("crawler_idle", true, 0, true),
        WALK("crawler_walk", true, 0, true),
        WALK_START("crawler_walk_start", false, 8, true),
        WALK_STOP("crawler_walk_stop", false, 12, true),
        RUN_START("crawler_run_start", false, 8, true),
        WALK_TO_RUN("crawler_walk_to_run", false, 6, true),
        RUN("crawler_run", true, 0, true),
        RUN_TO_WALK("crawler_run_to_walk", false, 8, true),
        RUN_STOP("crawler_run_stop", false, 16, true),
        DEATH("crawler_death", false, 0, true);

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
            return crawlerClip && secondVariant ? animation + "_2" : animation;
        }

        int durationTicks(boolean secondVariant) {
            return this == TRANSFORM && secondVariant ? 216 : durationTicks;
        }

        boolean isTransition() {
            return !loop && this != TRANSFORM;
        }
    }

    public record Frame(String name, boolean loop, int blend, int stateId,
                        boolean locksMovement) {}

    private State state = State.STEVE_IDLE;
    private State pendingState;
    private int ticks;
    private int blend = 0;
    private double smoothedSpeed;
    private boolean secondVariant;
    private boolean lockRunStart;
    private int movementGraceTicks;
    private int stationaryTicks;

    public Frame tick(double dx, double dz, long sinceTransform,
                      boolean secondVariant, double nearestPlayerDistance) {
        this.secondVariant = secondVariant;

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

        if (sinceTransform >= 0L) {
            if (sinceTransform < State.TRANSFORM.durationTicks(secondVariant)) {
                return enter(State.TRANSFORM, nearestPlayerDistance);
            }
            if (state == State.TRANSFORM || !state.crawlerClip) {
                return enter(State.IDLE, nearestPlayerDistance);
            }
        }

        if (state.isTransition()) {
            // Steve's short start/stop clips must react to a direction change
            // instead of finishing into a loop that no longer matches movement.
            if (state == State.STEVE_START && !moving) {
                return enter(State.STEVE_STOP, nearestPlayerDistance);
            }
            if (state == State.STEVE_STOP && moving) {
                return enter(State.STEVE_START, nearestPlayerDistance);
            }

            ticks++;
            if (ticks < state.durationTicks(secondVariant)) return frame();

            State next;
            if (state == State.STEVE_START || state == State.STEVE_STOP) {
                next = moving ? State.STEVE_WALK : State.STEVE_IDLE;
            } else {
                next = pendingState != null
                        ? pendingState
                        : afterTransition(state, moving, running);
            }
            pendingState = null;
            return enter(next, nearestPlayerDistance);
        }

        State next = state;
        switch (state) {
            case STEVE_IDLE -> {
                if (moving) next = State.STEVE_START;
            }
            case STEVE_WALK -> {
                if (!moving) next = State.STEVE_STOP;
            }
            case IDLE -> {
                if (moving) {
                    if (playerClose) {
                        // Close-range chase skips both the run-start clip and its pause.
                        next = State.RUN;
                    } else if (running) {
                        next = State.RUN_START;
                    } else {
                        next = State.WALK_START;
                    }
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
            default -> {
                // Transform and finite transition clips are handled above.
            }
        }

        return next == state ? frame() : enter(next, nearestPlayerDistance);
    }

    private static State afterTransition(State completed, boolean moving, boolean running) {
        return switch (completed) {
            case STEVE_START -> State.STEVE_WALK;
            case STEVE_STOP -> State.STEVE_IDLE;
            case RUN_STOP, WALK_STOP -> State.IDLE;
            case WALK_START -> State.WALK;
            case RUN_START, WALK_TO_RUN -> State.RUN;
            case RUN_TO_WALK -> State.WALK;
            default -> completed;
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

    private Frame enter(State next, double nearestPlayerDistance) {
        if (next != state) {
            blend = blendTicks(state, next);
            state = next;
            ticks = 0;
            if (next == State.RUN || next == State.WALK) {
                movementGraceTicks = 8;
                stationaryTicks = 0;
            }
            pendingState = switch (next) {
                case STEVE_START -> State.STEVE_WALK;
                case STEVE_STOP -> State.STEVE_IDLE;
            case RUN_STOP -> State.IDLE;
                case RUN_START, WALK_TO_RUN -> State.RUN;
                case RUN_TO_WALK -> State.WALK;
                default -> null;
            };
            lockRunStart = next == State.RUN_START && nearestPlayerDistance > 10.0D;
        }
        return frame();
    }

    private Frame frame() {
        boolean locksMovement = switch (state) {
            case TRANSFORM, RUN_STOP, WALK_START, WALK_STOP -> true;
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
            case TRANSFORM, RUN_STOP -> true;
            case RUN_START -> true;
            default -> false;
        };
        // Keep the short Steve start clip readable; blend idle/walk loops smoothly.
        int blend = switch (state) {
            case TRANSFORM, DEATH -> 0;
            case STEVE_START -> 1;
            case STEVE_STOP -> 2;
            case STEVE_IDLE, STEVE_WALK -> 5;
            default -> 2;
        };
        return new Frame(state.animationName(secondVariant), state.loop,
                blend, state.ordinal(), lock);
    }

    private static int blendTicks(State from, State to) {
        return switch (to) {
            case TRANSFORM -> 0;
            case STEVE_START -> 1; // 0.3 s clip: avoid blending away most of its motion.
            case STEVE_STOP -> 2;
            case STEVE_IDLE, STEVE_WALK -> 5;
            case RUN, RUN_START, WALK_TO_RUN -> 1;
            case RUN_STOP, WALK_STOP -> 2;
            case IDLE -> from == State.TRANSFORM ? 0 : 2;
            case WALK, WALK_START -> 2;
            default -> 1;
        };
    }
}
