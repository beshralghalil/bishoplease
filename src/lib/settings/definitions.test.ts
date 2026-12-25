import { expect, it } from 'vitest';
import { DEFAULTS, DEFINITIONS, matches, readValues } from './definitions';

it('has valid defaults and no key twice', () => {
  expect(readValues(DEFAULTS)).toEqual(DEFAULTS);
  expect(new Set(DEFINITIONS.map(({ key }) => key)).size).toBe(DEFINITIONS.length);
});

it('drops saved values that no longer make sense', () => {
  const saved = {
    boardTheme: 'marble',
    boardSize: 900,
    accent: 'red; background: url(x)',
    sounds: 'yes',
    coordinates: false,
    gone: 1,
  };
  expect(readValues(saved)).toEqual({ coordinates: false });
  expect(readValues(null)).toEqual({});
});

it('finds settings by any words in them', () => {
  expect(matches('move last', 'Highlight the last move')).toBe(true);
  expect(matches('', 'Anything')).toBe(true);
  expect(matches('threads', 'Highlight the last move')).toBe(false);
});
