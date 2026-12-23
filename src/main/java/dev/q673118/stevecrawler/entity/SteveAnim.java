package dev.q673118.stevecrawler.entity;

/**
 * Client-side state machine for the complete 25-clip animation set.
 * Crawler states select the matching suffix for transformation variant 2.
 */
public final class SteveAnim {
    public enum State {
        // Original Steve: the short pose is deliberately shown on spawn.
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

        final String animation;
        final boolean loop;
        final int durationTicks;
        final boolean crawlerClip;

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
            if (this == TRANSFORM && secondVariant) return 236;
            return durationTicks;
        }
    }

    public record Frame(String name, boolean loop, int blend) {}

    private State state = State.POSE_STEVE;
    private int ticks;
    private int blend = 2;
    private double speed;

    public Frame tick(double dx, double dz, long sinceTransform, boolean secondVariant) {
        speed = (speed + Math.sqrt(dx * dx + dz * dz) * 20.0D) / 2.0D;
        boolean stillState = state == State.POSE_STEVE || state == State.STEVE_IDLE
                || state == State.STEVE_STOP || state == State.IDLE
                || state == State.WALK_STOP || state == State.RUN_STOP;
        boolean runState = state == State.RUN || state == State.RUN_START
                || state == State.WALK_TO_RUN;
        boolean moving = speed > (stillState ? 0.15D : 0.05D);
        boolean running = speed > (runState ? 2.2D : 2.7D);
        boolean finished = ++ticks >= state.durationTicks(secondVariant);
        State next = state;

        // A server-synchronized timestamp owns the entire transformation window.
        if (sinceTransform >= 0L
                && sinceTransform < State.TRANSFORM.durationTicks(secondVariant)) {
            next = State.TRANSFORM;
        } else if (sinceTransform >= 0L && !state.crawlerClip) {
            // A late client update must still enter the crawler form, not resume Steve.
            next = State.IDLE;
        } else if (state == State.TRANSFORM) {
            next = State.IDLE;
        } else {
            switch (state) {
                case POSE_STEVE -> {
                    if (moving) next = State.STEVE_START;
                    else if (finished) next = State.STEVE_IDLE;
                }
                case STEVE_IDLE -> {
                    if (moving) next = State.STEVE_START;
                }
                case STEVE_START -> {
                    if (!moving) next = State.STEVE_STOP;
                    else if (finished) next = State.STEVE_WALK;
                }
                case STEVE_WALK -> {
                    if (!moving) next = State.STEVE_STOP;
                }
                case STEVE_STOP -> {
                    if (moving) next = State.STEVE_START;
                    else if (finished) next = State.STEVE_IDLE;
                }
                case TRANSFORM -> {
                    if (finished) next = State.IDLE;
                }
                case IDLE -> {
                    if (running) next = State.RUN_START;
                    else if (moving) next = State.WALK_START;
                }
                case WALK_START -> {
                    if (!moving) next = State.WALK_STOP;
                    else if (running) next = State.WALK_TO_RUN;
                    else if (finished) next = State.WALK;
                }
                case WALK -> {
                    if (!moving) next = State.WALK_STOP;
                    else if (running) next = State.WALK_TO_RUN;
                }
                case WALK_STOP -> {
                    if (moving && running) next = State.RUN_START;
                    else if (moving) next = State.WALK_START;
                    else if (finished) next = State.IDLE;
                }
                case RUN_START -> {
                    if (!moving) next = State.RUN_STOP;
                    else if (!running) next = State.RUN_TO_WALK;
                    else if (finished) next = State.RUN;
                }
                case WALK_TO_RUN -> {
                    if (!moving) next = State.RUN_STOP;
                    else if (!running) next = State.RUN_TO_WALK;
                    else if (finished) next = State.RUN;
                }
                case RUN -> {
                    if (!moving) next = State.RUN_STOP;
                    else if (!running) next = State.RUN_TO_WALK;
                }
                case RUN_TO_WALK -> {
                    if (!moving) next = State.RUN_STOP;
                    else if (running) next = State.WALK_TO_RUN;
                    else if (finished) next = State.WALK;
                }
                case RUN_STOP -> {
                    if (running) next = State.RUN_START;
                    else if (moving) next = State.WALK_START;
                    else if (finished) next = State.IDLE;
                }
            }
        }

        if (next != state) {
            blend = blendTicks(state, next);
            state = next;
            ticks = 0;
        }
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
