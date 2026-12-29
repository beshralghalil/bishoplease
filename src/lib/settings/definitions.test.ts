import { expect, it } from 'vitest';
import { ALL_LABELS } from '../review/judge';
import schemes from '../../schemes.css?raw';
import { DEFAULTS, DEFINITIONS, matches, readValues } from './definitions';

it('has valid defaults and no key twice', () => {
  expect(readValues(DEFAULTS)).toEqual(DEFAULTS);
  expect(new Set(DEFINITIONS.map(({ key }) => key)).size).toBe(DEFINITIONS.length);
});

it('has a switch for each label', () => {
  const labels = DEFINITIONS.filter(({ area }) => area === 'Move labels');
  expect(labels.map(({ key }) => key)).toEqual(ALL_LABELS.map((label) => `label-${label}`));
  expect(readValues({ 'label-book': false })).toEqual({ 'label-book': false });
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

it('has colours for every scheme it offers', () => {
  const names = DEFINITIONS.flatMap((definition) =>
    definition.key === 'scheme' ? definition.options.map(({ value }) => value) : [],
  );
  const styled = [...schemes.matchAll(/^\[data-scheme='(\w+)'\]/gm)].map(([, name]) => name);
  expect([DEFAULTS.scheme, ...styled]).toEqual(names);
});
