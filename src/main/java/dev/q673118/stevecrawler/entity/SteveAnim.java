package dev.q673118.stevecrawler.entity;

/**
 * Client-side animation state machine for the complete 25-clip set.
 *
 * Transition clips are atomic: once entered, they play for their full source
 * duration. Movement changes are sampled again when the clip finishes.
 */
public final class SteveAnim {
    public enum State {
        POSE_STEVE("pose_steve", true, 20, false),
        STEVE_IDLE("idle_steve", true, 0, false),
        STEVE_START("steve_walk_start", false, 6, false),
        STEVE_WALK("walk_steve", true, 0, false),
        STEVE_STOP("steve_walk_stop", false, 12, false),

        TRANSFORM("transform", false, 208, true),
        IDLE("idle_crawler", true, 0, true),
        WALK_START("walk_start", false, 8, true),
        WALK("walk_crawler", true, 0, true),
        WALK_STOP("walk_stop", false, 12, true),
        RUN_START("run_start", false, 8, true),
        WALK_TO_RUN("walk_to_run", false, 6, true),
        RUN("run_crawler", true, 0, true),
        RUN_TO_WALK("run_to_walk", false, 8, true),
        RUN_STOP("run_stop", false, 16, true);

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
            return this == TRANSFORM && secondVariant ? 236 : durationTicks;
        }

        boolean isTransition() {
            return !loop && this != TRANSFORM;
        }
    }

    public record Frame(String name, boolean loop, int blend) {}

    private State state = State.POSE_STEVE;
    private int ticks;
    private int blend = 2;
    private double smoothedSpeed;
    private boolean secondVariant;

    public Frame tick(double dx, double dz, long sinceTransform, boolean secondVariant) {
        this.secondVariant = secondVariant;
        // Entity displacement is measured per game tick; convert it to blocks/sec.
        double instantaneousSpeed = Math.sqrt(dx * dx + dz * dz) * 20.0D;
        smoothedSpeed += (instantaneousSpeed - smoothedSpeed) * 0.5D;

        boolean moving = smoothedSpeed > (isStationaryState() ? 0.15D : 0.05D);
        // Hysteresis prevents rapid walk/run oscillation around the threshold.
        boolean running = smoothedSpeed > (isRunState() ? 2.2D : 2.7D);

        // The synchronized server timestamp is authoritative for transformation.
        if (sinceTransform >= 0L) {
            int transformDuration = State.TRANSFORM.durationTicks(secondVariant);
            if (sinceTransform < transformDuration) {
                return enter(State.TRANSFORM);
            }
            if (state == State.TRANSFORM || !state.crawlerClip) {
                return enter(State.IDLE);
            }
        }

        // The initial pose is a looping source clip, intentionally shown for 1 sec.
        if (state == State.POSE_STEVE) {
            ticks++;
            if (moving) return enter(State.STEVE_START);
            if (ticks >= state.durationTicks) return enter(State.STEVE_IDLE);
            return frame();
        }

        // Never interrupt a finite transition clip. Queue no stale target: when it
        // finishes, choose the next state from the latest measured movement.
        if (state.isTransition()) {
            ticks++;
            if (ticks < state.durationTicks(secondVariant)) return frame();
            return enter(afterTransition(state, moving, running));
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
                if (running) next = State.RUN_START;
                else if (moving) next = State.WALK_START;
            }
            case WALK -> {
                if (!moving) next = State.WALK_STOP;
                else if (running) next = State.WALK_TO_RUN;
            }
            case RUN -> {
                if (!moving) next = State.RUN_STOP;
                else if (!running) next = State.RUN_TO_WALK;
            }
            default -> {
                // TRANSFORM is handled above; finite states are handled before this switch.
            }
        }

        return next == state ? frame() : enter(next);
    }

    private static State afterTransition(State completed, boolean moving, boolean running) {
        return switch (completed) {
            case STEVE_START -> moving ? State.STEVE_WALK : State.STEVE_STOP;
            case STEVE_STOP -> moving ? State.STEVE_START : State.STEVE_IDLE;

            case WALK_START -> {
                if (!moving) yield State.WALK_STOP;
                yield running ? State.WALK_TO_RUN : State.WALK;
            }
            case WALK_STOP -> {
                if (!moving) yield State.IDLE;
                yield running ? State.RUN_START : State.WALK_START;
            }
            case RUN_START -> {
                if (!moving) yield State.RUN_STOP;
                yield running ? State.RUN : State.RUN_TO_WALK;
            }
            case WALK_TO_RUN -> {
                if (!moving) yield State.RUN_STOP;
                yield running ? State.RUN : State.RUN_TO_WALK;
            }
            case RUN_TO_WALK -> {
                if (!moving) yield State.RUN_STOP;
                yield running ? State.WALK_TO_RUN : State.WALK;
            }
            case RUN_STOP -> {
                if (!moving) yield State.IDLE;
                yield running ? State.RUN_START : State.WALK_START;
            }
            default -> completed;
        };
    }

    private boolean isStationaryState() {
        return state == State.POSE_STEVE || state == State.STEVE_IDLE
                || state == State.STEVE_STOP || state == State.IDLE
                || state == State.WALK_STOP || state == State.RUN_STOP;
    }

    private boolean isRunState() {
        return state == State.RUN || state == State.RUN_START
                || state == State.WALK_TO_RUN || state == State.RUN_TO_WALK;
    }

    private Frame enter(State next) {
        if (next != state) {
            blend = blendTicks(state, next);
            state = next;
            ticks = 0;
        }
        return frame();
    }

    private Frame frame() {
        return new Frame(state.animationName(secondVariant), state.loop, blend);
    }

    private static int blendTicks(State from, State to) {
        return switch (to) {
            case TRANSFORM -> 4;
            case RUN, RUN_START, WALK_TO_RUN -> 2;
            case STEVE_STOP, WALK_STOP, RUN_STOP -> 3;
            case STEVE_IDLE, IDLE -> from == State.TRANSFORM ? 4 : 3;
            case STEVE_WALK, WALK, WALK_START -> 3;
            default -> 2;
        };
    }
}
