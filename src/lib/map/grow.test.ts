import { expect, it } from 'vitest';
import type { Color, Eval } from '../api';
import { grow, type Sources } from './grow';

/** Positions are the moves so far, such as `best a best`. People play a, b, c or d. */
const fenOf = (line: string[]) => `${line.join('/')} ${line.length % 2 ? 'b' : 'w'} - - 0 1`;
const movesOf = (fen: string) => fen.split(' ')[0]!.split('/').filter(Boolean);
const shares = { a: 0.6, b: 0.25, c: 0.09, d: 0.06 };

const sources: Sources = {
  judge: async () => ({ moves: ['best'] }) as Eval,
  guess: async () => Object.entries(shares).map(([uci, share]) => ({ uci, san: uci, share })),
  play: async (fen, uci) => fenOf([...movesOf(fen), uci]),
};
const run = async (size: number, side: Color = 'white', changed: Partial<Sources> = {}) => {
  const lines = await grow(fenOf([]), side, size, { ...sources, ...changed }, () => {});
  return lines.map((line) => line.join(' '));
};

it('answers what people often reply, the likeliest first', async () => {
  expect(await run(6)).toEqual([
    'best',
    'best a',
    'best b',
    'best a best',
    'best a best a',
    'best a best b',
  ]);
});

it('starts with their replies when it is their turn', async () => {
  expect(await run(3, 'black')).toEqual(['a', 'b', 'a best']);
});

it('always has one reply, even if nobody agrees on it', async () => {
  const guess = async () => ['a', 'b'].map((uci) => ({ uci, san: uci, share: 0.05 }));
  expect(await run(3, 'white', { guess })).toEqual(['best', 'best a', 'best a best']);
});

it('stops where the game is over', async () => {
  const judge = async (fen: string) => (movesOf(fen).length ? null : sources.judge(fen));
  expect(await run(10, 'white', { judge })).toEqual(['best']);
  expect(await run(10, 'white', { judge: async () => null })).toEqual([]);
});

it('follows a position only once', async () => {
  // Both replies lead to the same place.
  const play: Sources['play'] = async (fen, uci) => sources.play(fen, uci === 'b' ? 'a' : uci);
  const found = await run(4, 'white', { play });
  expect(found).toEqual(['best', 'best a', 'best b', 'best a best']);
  expect(await run(8, 'white', { play })).not.toContain('best b best');
});

it('leaves room for other lines beside a forced one', async () => {
  const guess = async () => [{ uci: 'a', san: 'a', share: 1 }];
  expect(await run(50, 'white', { guess })).toHaveLength(12);
});
