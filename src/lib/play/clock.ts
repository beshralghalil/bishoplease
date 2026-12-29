import type { Color } from '../api';
import type { Values } from '../settings/definitions';

/** Minutes and extra seconds of the chosen clock, if there is one. */
export function chosenClock(
  values: Pick<Values, 'botClock' | 'botMinutes' | 'botIncrement'>,
): [minutes: number, increment: number] | undefined {
  if (values.botClock === 'custom') return [values.botMinutes, values.botIncrement];
  const [minutes, increment] = values.botClock.split('+').map(Number);
  return minutes && increment !== undefined ? [minutes, increment] : undefined;
}

/** Chess clock arithmetic. The caller says what time it is, so it is easy to test. */
export class Clock {
  readonly #left: Record<Color, number>;
  readonly #increment: number;
  readonly #delay: number;
  #running: { color: Color; since: number } | undefined;

  /** The seconds are added after a move. As a delay, they pass before the clock runs. */
  constructor(minutes: number, seconds: number, { isDelay = false, blackMinutes = minutes } = {}) {
    this.#left = { white: minutes * 60_000, black: blackMinutes * 60_000 };
    this.#increment = isDelay ? 0 : seconds * 1000;
    this.#delay = isDelay ? seconds * 1000 : 0;
  }

  left(color: Color, now: number): number {
    const since = this.#running?.color === color ? this.#running.since : now;
    return Math.max(0, this.#left[color] - Math.max(0, now - since - this.#delay));
  }

  start(color: Color, now: number) {
    this.stop(now);
    this.#running = { color, since: now };
  }

  /** Ends a turn: adds the increment and starts the other side. */
  press(now: number) {
    if (!this.#running) return;
    const { color } = this.#running;
    this.stop(now);
    this.#left[color] += this.#increment;
    this.start(color === 'white' ? 'black' : 'white', now);
  }

  stop(now: number) {
    if (!this.#running) return;
    const { color } = this.#running;
    this.#left[color] = this.left(color, now);
    this.#running = undefined;
  }

  /** Who ran out of time. */
  flagged(now: number): Color | undefined {
    return (['white', 'black'] as const).find((color) => this.left(color, now) === 0);
  }
}

/** `9:05`, or `0:07.3` when it gets close. */
export function formatTime(milliseconds: number): string {
  const tenths = Math.ceil(milliseconds / 100);
  const minutes = Math.floor(tenths / 600);
  const seconds = (tenths % 600) / 10;
  if (tenths < 200) return `${minutes}:${seconds.toFixed(1).padStart(4, '0')}`;
  const whole = Math.floor(seconds);
  return `${minutes}:${String(whole).padStart(2, '0')}`;
}

/** How long a bot may think, so it neither rushes nor loses on time. */
export function thinkingTime(left: number | undefined): number {
  return left === undefined ? 1000 : Math.round(Math.min(1500, Math.max(50, left / 40)));
}
