import { expect, it } from 'vitest';
import type { Gain, Score } from '../api';
import { reasonsFor, type Facts } from './reasons';

const pawns = (value: number): Score => ({ kind: 'centipawns', value });
const mate = (value: number): Score => ({ kind: 'mate', value });
const gain = (yours: boolean, san: string, more: Partial<Gain> = {}): Gain => ({
  yours,
  san,
  loot: { kind: 'piece', role: 'knight' },
  trick: null,
  ...more,
});
const reasons = (facts: Partial<Facts>) =>
  reasonsFor(
    {
      color: 'white',
      isBad: true,
      isAnswer: false,
      before: pawns(0),
      after: pawns(-300),
      done: null,
      best: null,
      bestSan: 'Nf3',
      ...facts,
    },
    (san) => san,
  );

it('says how a bad move is punished and what was better', () => {
  const targets = [
    { role: 'king', square: 'e1' },
    { role: 'rook', square: 'a1' },
  ];
  const done = gain(false, 'Nc2+', {
    loot: { kind: 'piece', role: 'rook' },
    trick: { kind: 'fork', targets },
  });
  expect(reasons({ done, best: gain(true, 'Nxd5') })).toEqual([
    'Nc2+ attacks the king and the rook on a1, and wins a rook.',
    'After Nxd5, White wins a knight.',
  ]);
});

it('does not blame a move for what was lost already', () => {
  expect(reasons({ done: gain(false, 'Bxd5'), best: gain(false, 'cxd5') })).toEqual([]);
});

it('speaks of mate before anything else', () => {
  const lost = { after: mate(-2), done: gain(false, 'Qh4+') };
  expect(reasons(lost)).toEqual(['Now Black mates in 2.']);
  expect(reasons({ ...lost, before: mate(-5) })).toEqual([]);
  expect(reasons({ before: mate(3) })).toEqual(['Nf3 mates in 3.']);
});

it('calls taking back what it is', () => {
  expect(reasons({ isAnswer: true, best: gain(true, 'Nf3') })).toEqual(['Nf3 wins back a knight.']);
  expect(
    reasons({ isBad: false, after: pawns(300), isAnswer: true, done: gain(true, 'Nxd5') }),
  ).toEqual([]);
});

it('says what a good move wins', () => {
  const trick = { kind: 'loose', target: { role: 'knight', square: 'd5' } } as const;
  const good = { isBad: false, done: gain(true, 'Bxd5', { trick }) };
  expect(reasons({ ...good, after: pawns(310) })).toEqual([
    'Nothing protects the knight on d5. Bxd5 wins a knight.',
  ]);
  expect(reasons({ ...good, after: pawns(10) })).toEqual([]);
});
