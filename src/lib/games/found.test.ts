import { expect, it } from 'vitest';
import { outcomeOf, showDay } from './found';

it('tells your result from your side', () => {
  expect(outcomeOf('1-0', 'white')).toBe('Won');
  expect(outcomeOf('1-0', 'black')).toBe('Lost');
  expect(outcomeOf('1/2-1/2', 'black')).toBe('Draw');
  expect(outcomeOf('0-1', null)).toBe('0-1');
  expect(outcomeOf('*', 'white')).toBe('');
});

it('shows dates as far as they are known', () => {
  expect(showDay('1858')).toBe('1858');
  expect(showDay('')).toBe('');
  expect(showDay('2026-12-24')).toMatch(/2026/);
  expect(showDay('2026-12-24 11:41:27')).toMatch(/24/);
  expect(showDay('2026-99-99')).toBe('2026-99-99');
});
