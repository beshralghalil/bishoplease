import { expect, it } from 'vitest';
import { isDue } from './due';

const DAY = 86_400_000;
const NOW = 100 * DAY;

it('looks once at the start by default', () => {
  expect(isDue('start', NOW, NOW, true)).toBe(true);
  expect(isDue('start', 0, NOW)).toBe(false);
});

it('looks after a number of days, also while the app stays open', () => {
  expect(isDue('1', NOW - DAY, NOW)).toBe(true);
  expect(isDue('7', NOW - 6 * DAY, NOW, true)).toBe(false);
  expect(isDue('7', 0, NOW, true)).toBe(true);
});

it('never looks when it is turned off', () => {
  expect(isDue('never', 0, NOW, true)).toBe(false);
});
