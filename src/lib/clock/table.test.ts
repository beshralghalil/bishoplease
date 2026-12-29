import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { settings } from '../settings/settings.svelte';
import { TableClock } from './table.svelte';

vi.mock('../board/sound', () => ({ play: vi.fn() }));

beforeEach(() => {
  vi.useFakeTimers();
  settings.preview({ clockMinutes: 1, clockSeconds: 0 });
});
afterEach(() => vi.useRealTimers());

it('gives the first move to the player who did not press', () => {
  const clock = new TableClock();
  clock.press('black');
  vi.advanceTimersByTime(10_000);
  expect(clock.time).toEqual({ white: 50_000, black: 60_000 });
  // It is not their turn.
  clock.press('black');
  expect(clock.side).toBe('white');
  clock.press('white');
  vi.advanceTimersByTime(5000);
  expect(clock.time).toEqual({ white: 50_000, black: 55_000 });
  expect(clock.moves).toEqual({ white: 1, black: 0 });
});

it('stands still while paused, and goes on with the same player', () => {
  const clock = new TableClock();
  clock.press('white');
  vi.advanceTimersByTime(1000);
  clock.pause();
  vi.advanceTimersByTime(30_000);
  clock.press('black');
  clock.resume();
  vi.advanceTimersByTime(1000);
  expect(clock.time).toEqual({ white: 60_000, black: 58_000 });
});

it('ends when the time is over, until it is reset', () => {
  const clock = new TableClock();
  clock.press('black');
  vi.advanceTimersByTime(60_000);
  expect(clock.state).toBe('over');
  clock.press('white');
  expect(clock.time.white).toBe(0);
  clock.reset();
  expect(clock).toMatchObject({ state: 'ready', time: { white: 60_000, black: 60_000 } });
});
