package dev.q673118.stevecrawler.entity;

/** Client-side animation state machine converted from the source Bedrock animation controller. */
public final class SteveAnim {
    public enum State {
        STEVE_IDLE("idle_steve", true, 0, 2), STEVE_START("steve_walk_start", false, 6, 2),
        STEVE_WALK("walk_steve", true, 0, 2), STEVE_STOP("steve_walk_stop", false, 6, 2),
        TRANSFORM("transform", false, 208, 3), IDLE("idle_crawler", true, 0, 5),
        WALK("walk_crawler", true, 0, 5), RUN_START("run_start", false, 8, 2),
        WALK_TO_RUN("walk_to_run", false, 6, 2), RUN("run_crawler", true, 0, 2),
        RUN_STOP("run_stop", false, 10, 2), RUN_TO_WALK("run_to_walk", false, 8, 2);

        final String anim;
        public final boolean loop;
        final int length;
        final int blend;

        State(String anim, boolean loop, int length, int blend) {
            this.anim = anim;
            this.loop = loop;
            this.length = length;
            this.blend = blend;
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
    private int blend = 2;
    private double speed;

    public Frame tick(double dx, double dz, long sinceTransform, boolean second) {
        speed = (speed + Math.sqrt(dx * dx + dz * dz) * 20) / 2;
        boolean move = speed > 0.04;
        // dx/dz are measured per tick and converted to blocks per second above.
        // The old 2.5 threshold caused ordinary pathfinding movement to be misclassified.
        boolean run = speed > 3.5;
        boolean done = ++ticks >= state.length(second);
        State next = state;

        if (state.ordinal() < State.TRANSFORM.ordinal() && sinceTransform >= 0) {
            next = sinceTransform < State.TRANSFORM.length(second) ? State.TRANSFORM : State.IDLE;
        } else {
            switch (state) {
                case STEVE_IDLE -> { if (move) next = State.STEVE_START; }
                case STEVE_START -> { if (done) next = State.STEVE_WALK; else if (!move) next = State.STEVE_STOP; }
                case STEVE_WALK -> { if (!move) next = State.STEVE_STOP; }
                case STEVE_STOP -> { if (done) next = State.STEVE_IDLE; else if (move) next = State.STEVE_START; }
                case TRANSFORM -> { if (done) next = State.IDLE; }
                case IDLE -> { if (run) next = State.RUN_START; else if (move) next = State.WALK; }
                case WALK -> { if (run) next = State.WALK_TO_RUN; else if (!move) next = State.IDLE; }
                case RUN_START -> { if (done) next = State.RUN; else if (!move) next = State.IDLE; }
                case WALK_TO_RUN -> { if (done) next = State.RUN; else if (!run) next = State.WALK; }
                case RUN -> { if (!move) next = State.RUN_STOP; else if (!run) next = State.RUN_TO_WALK; }
                case RUN_STOP -> { if (run) next = State.RUN_START; else if (done) next = State.IDLE; else if (move) next = State.WALK; }
                case RUN_TO_WALK -> { if (run) next = State.WALK_TO_RUN; else if (done) next = State.WALK; else if (!move) next = State.IDLE; }
            }
        }

        if (next != state) {
            blend = state.blend;
            state = next;
            ticks = 0;
        }
        return new Frame(state.anim(second), state.loop, blend);
    }
}
