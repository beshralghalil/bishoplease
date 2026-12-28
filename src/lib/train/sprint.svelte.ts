import * as api from '../api';
import type { Exercise, SprintMode } from '../api';
import { notices } from '../ui/notices.svelte';

const MINUTE = 60_000;
const TICK = 100;

export const SPRINTS: Record<
  SprintMode,
  { name: string; about: string; time?: number; misses: number }
> = {
  three: { name: '3 minutes', about: 'Three misses end it', time: 3 * MINUTE, misses: 3 },
  five: { name: '5 minutes', about: 'Three misses end it', time: 5 * MINUTE, misses: 3 },
  survival: { name: 'Three lives', about: 'No clock, three misses', misses: 3 },
  streak: { name: 'One life', about: 'No clock, no misses', misses: 1 },
  coordinates: {
    name: 'Coordinates',
    about: 'Find squares for 30 seconds',
    time: MINUTE / 2,
    misses: Infinity,
  },
  vision: {
    name: 'Without a board',
    about: 'One minute, three misses end it',
    time: MINUTE,
    misses: 3,
  },
};

/** The ones with puzzles. */
export const PUZZLE_SPRINTS = ['three', 'five', 'survival', 'streak'] as const;

/** The same for everybody, so scores can be compared. There are few puzzles above the last. */
export const ratingAt = (index: number) => Math.min(2500, 500 + 40 * index);

/** Counts one run. The trainer asks the puzzles. */
export class Sprint {
  readonly mode: SprintMode;
  score = $state(0);
  misses = $state(0);
  missed = $state.raw<Exercise[]>([]);
  /** Milliseconds. Missing without a clock. */
  left = $state<number>();
  /** Before this run. Missing until it is known. */
  best = $state<number>();
  isOver = $state(false);
  #timer: ReturnType<typeof setInterval> | undefined;
  #onend = () => {};

  constructor(mode: SprintMode) {
    this.mode = mode;
    this.left = SPRINTS[mode].time;
  }

  start(onend: () => void) {
    this.#onend = onend;
    const { time } = SPRINTS[this.mode];
    void notices.attempt(async () => {
      const bests = await api.sprintBests();
      this.best = bests.find(({ mode }) => mode === this.mode)?.score ?? 0;
    });
    if (time === undefined) return;
    const end = performance.now() + time;
    this.#timer = setInterval(() => {
      this.left = Math.max(0, end - performance.now());
      if (this.left === 0) this.finish();
    }, TICK);
  }

  /** Returns whether it goes on. */
  count(isRight: boolean, exercise?: Exercise): boolean {
    if (isRight) this.score += 1;
    else {
      this.misses += 1;
      if (exercise) this.missed = [...this.missed, exercise];
    }
    return this.misses < SPRINTS[this.mode].misses;
  }

  /** Ends the run and keeps the score. */
  finish = () => {
    if (this.isOver) return;
    this.stop();
    this.#onend();
    if (this.score) void notices.attempt(() => api.keepSprint(this.mode, this.score));
  };

  /** Ends it without a score. */
  stop() {
    clearInterval(this.#timer);
    this.isOver = true;
  }
}
