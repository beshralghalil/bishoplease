import { describe, expect, it } from 'vitest';
import { chosenClock, Clock, formatTime, thinkingTime } from './clock';

describe('Clock', () => {
  it('counts only the side to move and adds the increment', () => {
    const clock = new Clock(1, 5);
    clock.start('white', 0);
    expect(clock.left('white', 10_000)).toBe(50_000);
    clock.press(10_000);
    expect(clock.left('white', 40_000)).toBe(55_000);
    expect(clock.left('black', 40_000)).toBe(30_000);
  });

  it('knows who ran out of time', () => {
    const clock = new Clock(1, 0);
    clock.start('black', 0);
    expect(clock.flagged(59_999)).toBeUndefined();
    expect(clock.flagged(60_000)).toBe('black');
  });

  it('waits before it runs with a delay, and adds nothing', () => {
    const clock = new Clock(1, 5, { isDelay: true, blackMinutes: 2 });
    clock.start('white', 0);
    expect(clock.left('white', 4000)).toBe(60_000);
    expect(clock.left('white', 7000)).toBe(58_000);
    clock.press(7000);
    expect(clock.left('white', 7000)).toBe(58_000);
    expect(clock.left('black', 13_000)).toBe(119_000);
  });

  it('stands still once stopped', () => {
    const clock = new Clock(1, 0);
    clock.start('white', 0);
    clock.stop(1000);
    expect(clock.left('white', 99_000)).toBe(59_000);
  });
});

it.each([
  [600_000, '10:00'],
  [65_000, '1:05'],
  [7_250, '0:07.3'],
  [0, '0:00.0'],
])('shows %i ms as %s', (time, text) => {
  expect(formatTime(time)).toBe(text);
});

it('knows the chosen clock', () => {
  const own = { botMinutes: 45, botIncrement: 0 };
  expect(chosenClock({ ...own, botClock: 'none' })).toBeUndefined();
  expect(chosenClock({ ...own, botClock: '5+3' })).toEqual([5, 3]);
  expect(chosenClock({ ...own, botClock: 'custom' })).toEqual([45, 0]);
});

it('leaves the bot time for the rest of the game', () => {
  expect(thinkingTime(undefined)).toBe(1000);
  expect(thinkingTime(600_000)).toBe(1500);
  expect(thinkingTime(4_000)).toBe(100);
  expect(thinkingTime(0)).toBe(50);
});
