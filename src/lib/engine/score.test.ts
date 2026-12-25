import { describe, expect, it } from 'vitest';
import type { Score } from '../api';
import { betterSide, describeScore, formatScore, whiteShare } from './score';

const centipawns = (value: number): Score => ({ kind: 'centipawns', value });
const mate = (value: number): Score => ({ kind: 'mate', value });

it.each([
  [centipawns(35), '+0.35'],
  [centipawns(-35), '−0.35'],
  [centipawns(0), '+0.00'],
  [centipawns(-1234), '−12'],
  [mate(3), '+M3'],
  [mate(-3), '−M3'],
])('shows %o as %s', (score, expected) => {
  expect(formatScore(score)).toBe(expected);
});

it('gives a mate the whole bar', () => {
  expect([mate(5), centipawns(0), mate(-1)].map(whiteShare)).toEqual([1, 0.5, 0]);
});

it('calls half a pawn or less even', () => {
  expect([centipawns(50), centipawns(-51), mate(2)].map(betterSide)).toEqual([
    'even',
    'black',
    'white',
  ]);
});

describe('describeScore', () => {
  it('says who is better in words', () => {
    expect(describeScore(centipawns(120))).toBe('White is better by 1.2 pawns');
    expect(describeScore(mate(-2))).toBe('Black mates in 2');
    expect(describeScore(centipawns(10))).toBe('About even');
  });
});
