import { expect, it } from 'vitest';
import { anySquare, ask, canReach, isLight, SQUARES } from './questions';

it('knows the colour of every square', () => {
  expect(['a1', 'h8', 'd4'].map(isLight)).toEqual([false, false, false]);
  expect(['h1', 'a8', 'e4', 'd5'].every(isLight)).toBe(true);
  expect(SQUARES.filter(isLight)).toHaveLength(32);
});

it('knows how pieces move', () => {
  expect(canReach('knight', 'g1', 'f3')).toBe(true);
  expect(canReach('knight', 'g1', 'g3')).toBe(false);
  expect(canReach('bishop', 'c1', 'h6')).toBe(true);
  expect(canReach('rook', 'a1', 'a8')).toBe(true);
  expect(canReach('rook', 'a1', 'b2')).toBe(false);
  expect(canReach('queen', 'd1', 'h5')).toBe(true);
  expect(canReach('queen', 'd1', 'd1')).toBe(false);
});

it('asks as many questions with yes as with no', () => {
  const answers = Array.from({ length: 4000 }, () => ask());
  const share = answers.filter(({ answer }) => answer).length / answers.length;
  expect(Math.abs(share - 0.5)).toBeLessThan(0.05);
  expect(answers.every(({ text, fact }) => !/undefined/.test(text + fact))).toBe(true);
});

it('never names the same square twice in a row', () => {
  for (const random of [0, 0.5, 0.999]) expect(anySquare(() => random, 'a8')).not.toBe('a8');
});
