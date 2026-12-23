package dev.q673118.stevecrawler.entity;

/** Client-side animation state machine for Steve and crawler locomotion. */
public final class SteveAnim {
    public enum State {
        STEVE_IDLE("idle_steve", true, 0), STEVE_START("steve_walk_start", false, 6),
        STEVE_WALK("walk_steve", true, 0), STEVE_STOP("steve_walk_stop", false, 12),
        TRANSFORM("transform", false, 208), IDLE("idle_crawler", true, 0),
        WALK("walk_crawler", true, 0), RUN_START("run_start", false, 8),
        WALK_TO_RUN("walk_to_run", false, 6), RUN("run_crawler", true, 0),
        RUN_STOP("run_stop", false, 16), RUN_TO_WALK("run_to_walk", false, 8),
        WALK_STOP("walk_stop", false, 12), WALK_START("walk_start", false, 8);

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
        // dx/dz are per-tick displacement; convert to blocks per second and smooth it.
        speed = (speed + Math.sqrt(dx * dx + dz * dz) * 20.0D) / 2.0D;
        boolean wasStill = state == State.STEVE_IDLE || state == State.STEVE_STOP
                || state == State.IDLE || state == State.WALK_STOP || state == State.RUN_STOP;
        boolean wasRun = state == State.RUN || state == State.RUN_START || state == State.WALK_TO_RUN;
        boolean move = speed > (wasStill ? 0.15D : 0.05D);
        boolean run = speed > (wasRun ? 2.2D : 2.7D);
        boolean done = ++ticks >= state.length(second) + blend;
        State next = state;

        // Keep the transform animation active for its exact variant duration.
        // As soon as that duration expires, enter the matching crawler idle clip.
        if (sinceTransform >= 0L && state.ordinal() <= State.TRANSFORM.ordinal()) {
            next = sinceTransform < State.TRANSFORM.length(second) ? State.TRANSFORM : State.IDLE;
        } else {
            switch (state) {
                case STEVE_IDLE -> { if (move) next = State.STEVE_START; }
                case STEVE_START -> { if (done) next = State.STEVE_WALK; else if (!move) next = State.STEVE_STOP; }
                case STEVE_WALK -> { if (!move) next = State.STEVE_STOP; }
                case STEVE_STOP -> { if (done) next = State.STEVE_IDLE; else if (move) next = State.STEVE_START; }
                case TRANSFORM -> { if (done) next = State.IDLE; }
                case IDLE -> { if (run) next = State.RUN_START; else if (move) next = State.WALK_START; }
                case WALK_START -> { if (run) next = State.WALK_TO_RUN; else if (!move) next = State.WALK_STOP; else if (done) next = State.WALK; }
                case WALK -> { if (run) next = State.WALK_TO_RUN; else if (!move) next = State.WALK_STOP; }
                case WALK_STOP -> { if (run) next = State.RUN_START; else if (move) next = State.WALK; else if (done) next = State.IDLE; }
                case RUN_START -> { if (done) next = State.RUN; else if (!move) next = State.RUN_STOP; }
                case WALK_TO_RUN -> { if (done) next = State.RUN; else if (!move) next = State.RUN_STOP; else if (!run) next = State.WALK; }
                case RUN -> { if (!move) next = State.RUN_STOP; else if (!run) next = State.RUN_TO_WALK; }
                case RUN_STOP -> { if (run) next = State.RUN_START; else if (done) next = State.IDLE; else if (move) next = State.WALK; }
                case RUN_TO_WALK -> { if (run) next = State.WALK_TO_RUN; else if (done) next = State.WALK; else if (!move) next = State.WALK_STOP; }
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
