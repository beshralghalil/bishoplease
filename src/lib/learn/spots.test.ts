import { expect, it } from 'vitest';
import type { Patterns, Rate } from '../api';
import { THEMES } from '../train/themes';
import { REASONS, weakSpots } from './spots';

const rate = (name: string, slips: number, of: number): Rate => ({ name, slips, of, you: 'white' });
const patterns = (change: Partial<Patterns>): Patterns => ({
  ...{
    games: 9,
    waiting: 0,
    accuracy: 80,
    phases: [],
    reasons: [],
    openings: [],
    paces: [],
    repeated: [],
  },
  ...change,
});

it('names the worst of each kind', () => {
  const spots = weakSpots(
    patterns({
      phases: [rate('opening', 1, 100), rate('endgame', 9, 100)],
      reasons: [rate('other', 20, 30), rate('lostPiece', 6, 30), rate('missedMate', 4, 30)],
      openings: [rate('Pirc Defense', 9, 6), rate('Scotch Game', 9, 4), rate('Rare', 9, 1)],
    }),
  );
  expect(spots.map(({ title }) => title)).toEqual([
    'Let a piece be taken',
    'Endgame',
    'Scotch Game',
  ]);
  expect(spots[1]?.about).toContain('9 mistakes in 100 moves');
});

it('says nothing without enough games', () => {
  expect(weakSpots(patterns({}))).toEqual([]);
  expect(weakSpots(patterns({ phases: [rate('endgame', 2, 5)] }))).toEqual([]);
});

it('only asks for themes that exist', () => {
  const known = new Set(THEMES.flatMap(({ themes }) => Object.keys(themes)));
  for (const name of Object.keys(REASONS)) {
    const [spot] = weakSpots(patterns({ reasons: [rate(name, 5, 5)] }));
    expect(spot?.themes?.filter((theme) => !known.has(theme)) ?? []).toEqual([]);
  }
});
