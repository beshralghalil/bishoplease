import type { Color } from '../api';
import { play } from '../board/sound';
import { Clock } from '../play/clock';
import type { Values } from '../settings/definitions';
import { settings } from '../settings/settings.svelte';

const TICK = 100;
/** When a player hears that time is short, in milliseconds. */
const LOW = 10_000;

const other = (side: Color): Color => (side === 'white' ? 'black' : 'white');

type Pace = Pick<
  Values,
  'clockMinutes' | 'clockSeconds' | 'clockMode' | 'clockUneven' | 'clockOtherMinutes'
>;

const clockOf = (pace: Pace) =>
  new Clock(pace.clockMinutes, pace.clockSeconds, {
    isDelay: pace.clockMode === 'delay',
    blackMinutes: pace.clockUneven ? pace.clockOtherMinutes : pace.clockMinutes,
  });

/**
 * A chess clock for a real board. It knows no chess, so `white` is only the player at the bottom or
 * on the right.
 */
export class TableClock {
  state = $state<'ready' | 'running' | 'paused' | 'over'>('ready');
  /** Whose time runs, or would run without the pause. */
  side = $state<Color>('white');
  moves = $state<Record<Color, number>>({ white: 0, black: 0 });
  #time = $state.raw<Record<Color, number>>();
  #clock: Clock | undefined;
  #timer: ReturnType<typeof setInterval> | undefined;
  #warned = new Set<Color>();

  /** Before the start, what the settings say. */
  readonly time = $derived.by(() => {
    const clock = clockOf(settings.values);
    return this.#time ?? { white: clock.left('white', 0), black: clock.left('black', 0) };
  });

  /** Ends the turn of this player. The first one to press gives the first move away. */
  press(side: Color) {
    if (this.state === 'ready') {
      this.#clock = clockOf(settings.values);
      this.side = other(side);
      this.#run();
    } else if (this.state === 'running' && side === this.side) {
      this.#clock?.press(performance.now());
      this.moves[side] += 1;
      this.side = other(side);
      this.#tick();
    } else return;
    void play('move');
  }

  pause() {
    if (this.state !== 'running') return;
    this.#clock?.stop(performance.now());
    this.#halt('paused');
  }

  resume() {
    if (this.state === 'paused') this.#run();
  }

  reset() {
    this.#halt('ready');
    this.#time = undefined;
    this.moves = { white: 0, black: 0 };
    this.#warned.clear();
  }

  #run() {
    this.state = 'running';
    this.#clock?.start(this.side, performance.now());
    this.#timer = setInterval(() => this.#tick(), TICK);
    this.#tick();
  }

  #halt(state: 'ready' | 'paused' | 'over') {
    clearInterval(this.#timer);
    this.state = state;
  }

  #tick() {
    const now = performance.now();
    if (!this.#clock) return;
    this.#time = { white: this.#clock.left('white', now), black: this.#clock.left('black', now) };
    const left = this.#time[this.side];
    if (left === 0) {
      this.#clock.stop(now);
      this.#halt('over');
      void play('win');
    } else if (left < LOW && !this.#warned.has(this.side)) {
      this.#warned.add(this.side);
      void play('low');
    }
  }
}
