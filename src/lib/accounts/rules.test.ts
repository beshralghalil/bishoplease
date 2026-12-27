import { expect, it } from 'vitest';
import type { Rules } from '../api';
import { describeRules, isDue, NO_RULES } from './rules';

const NOW = 1_800_000_000;
const account = (every: Rules['every'], minutesAgo?: number) => ({
  rules: { ...NO_RULES, every },
  synced: minutesAgo === undefined ? null : NOW - minutesAgo * 60,
});

it('reads an account as often as it says, or as the settings say', () => {
  expect(isDue(account('10', 11), 'never', NOW)).toBe(true);
  expect(isDue(account('10', 9), '10', NOW)).toBe(false);
  expect(isDue(account(null, 61), '60', NOW)).toBe(true);
  expect(isDue(account('60', 11), '10', NOW)).toBe(false);
});

it('reads an account when the app opens, unless it is only read by hand', () => {
  expect(isDue(account('start', 1), 'never', NOW, 0, true)).toBe(true);
  expect(isDue(account('start', 9999), 'never', NOW)).toBe(false);
  expect(isDue(account('never'), '10', NOW, 0, true)).toBe(false);
});

it('waits after a round that failed', () => {
  expect(isDue(account('10'), 'never', NOW, NOW - 60)).toBe(false);
  expect(isDue(account('10'), 'never', NOW, NOW - 600)).toBe(true);
});

it('says what an account keeps', () => {
  expect(describeRules(NO_RULES)).toBe('');
  expect(
    describeRules({
      ...NO_RULES,
      keep: { kind: 'newest', value: 1300 },
      speeds: ['blitz', 'rapid'],
      ratedOnly: true,
    }),
  ).toBe('The newest 1,300 games, blitz and rapid, rated');
  expect(describeRules({ ...NO_RULES, speeds: ['blitz'] })).toBe('Blitz');
});
