package dev.q673118.stevecrawler.entity;

/**
 * Client-side animation state machine.
 *
 * Non-looping transition durations are synchronized with the smooth animation
 * archive (20 game ticks per second). Transform timing is driven by the
 * server-synchronized world start tick, not by client frame count.
 */
public final class SteveAnim {
    public enum State {
        STEVE_IDLE("idle_steve", true, 0),
        STEVE_START("steve_walk_start", false, 6),
        STEVE_WALK("walk_steve", true, 0),
        STEVE_STOP("steve_walk_stop", false, 12),

        TRANSFORM("transform", false, 208),
        IDLE("idle_crawler", true, 0),
        WALK_START("walk_start", false, 8),
        WALK("walk_crawler", true, 0),
        WALK_STOP("walk_stop", false, 12),
        RUN_START("run_start", false, 8),
        WALK_TO_RUN("walk_to_run", false, 6),
        RUN("run_crawler", true, 0),
        RUN_TO_WALK("run_to_walk", false, 8),
        RUN_STOP("run_stop", false, 16);

        final String anim;
        public final boolean loop;
        final int length;

        State(String anim, boolean loop, int length) {
            this.anim = anim;
            this.loop = loop;
            this.length = length;
        }

        public String anim(boolean second) {
            return second && ordinal() >= TRANSFORM.ordinal() ? anim + "_2" : anim;
        }

        int length(boolean second) {
            return this == TRANSFORM && second ? 236 : length;
        }
    }

    public record Frame(String name, boolean loop, int blend) {}

    private State state = State.STEVE_IDLE;
    private int ticks;
    private int blend = 4;
    private double speed;

    public Frame tick(double dx, double dz, long sinceTransform, boolean second) {
        // Smooth per-tick displacement into blocks per second.
        speed = (speed + Math.sqrt(dx * dx + dz * dz) * 20.0D) / 2.0D;
        boolean stillState = state == State.STEVE_IDLE || state == State.STEVE_STOP
                || state == State.IDLE || state == State.WALK_STOP || state == State.RUN_STOP;
        boolean runState = state == State.RUN || state == State.RUN_START
                || state == State.WALK_TO_RUN;
        boolean moving = speed > (stillState ? 0.15D : 0.05D);
        boolean running = speed > (runState ? 2.2D : 2.7D);
        boolean done = ++ticks >= state.length(second); // clip duration is exact; blend is only the crossfade.
        State next = state;

        // Both transform variants end in their matching crawler idle animation.
        if (sinceTransform >= 0L && state.ordinal() <= State.TRANSFORM.ordinal()) {
            next = sinceTransform < State.TRANSFORM.length(second) ? State.TRANSFORM : State.IDLE;
        } else {
            switch (state) {
                case STEVE_IDLE -> {
                    if (moving) next = State.STEVE_START;
                }
                case STEVE_START -> {
                    if (!moving) next = State.STEVE_STOP;
                    else if (done) next = State.STEVE_WALK;
                }
                case STEVE_WALK -> {
                    if (!moving) next = State.STEVE_STOP;
                }
                case STEVE_STOP -> {
                    if (moving) next = State.STEVE_START;
                    else if (done) next = State.STEVE_IDLE;
                }
                case TRANSFORM -> {
                    if (done) next = State.IDLE;
                }
                case IDLE -> {
                    if (running) next = State.RUN_START;
                    else if (moving) next = State.WALK_START;
                }
                case WALK_START -> {
                    if (!moving) next = State.WALK_STOP;
                    else if (running) next = State.WALK_TO_RUN;
                    else if (done) next = State.WALK;
                }
                case WALK -> {
                    if (!moving) next = State.WALK_STOP;
                    else if (running) next = State.WALK_TO_RUN;
                }
                case WALK_STOP -> {
                    if (running) next = State.RUN_START;
                    else if (moving) next = State.WALK_START;
                    else if (done) next = State.IDLE;
                }
                case RUN_START -> {
                    if (!moving) next = State.RUN_STOP;
                    else if (!running) next = State.RUN_TO_WALK;
                    else if (done) next = State.RUN;
                }
                case WALK_TO_RUN -> {
                    if (!moving) next = State.RUN_STOP;
                    else if (!running) next = State.RUN_TO_WALK;
                    else if (done) next = State.RUN;
                }
                case RUN -> {
                    if (!moving) next = State.RUN_STOP;
                    else if (!running) next = State.RUN_TO_WALK;
                }
                case RUN_TO_WALK -> {
                    if (!moving) next = State.WALK_STOP;
                    else if (running) next = State.WALK_TO_RUN;
                    else if (done) next = State.WALK;
                }
                case RUN_STOP -> {
                    if (running) next = State.RUN_START;
                    else if (moving) next = State.WALK_START;
                    else if (done) next = State.IDLE;
                }
            }
        }

        if (next != state) {
            blend = blendTicks(state, next);
            state = next;
            ticks = 0;
        }
        return new Frame(state.anim(second), state.loop, blend);
    }

    private static int blendTicks(State from, State to) {
        return switch (to) {
            case TRANSFORM -> 6;
            case RUN, RUN_START, WALK_TO_RUN -> 3;
            case STEVE_STOP, WALK_STOP, RUN_STOP -> 6;
            case STEVE_IDLE, IDLE -> from == State.TRANSFORM ? 6 : 3;
            case STEVE_WALK, WALK -> from == State.STEVE_START || from == State.WALK_START
                    || from == State.RUN_TO_WALK ? 2 : 5;
            default -> 5;
        };
    }
}
