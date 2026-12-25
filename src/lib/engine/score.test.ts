import { describe, expect, it } from 'vitest';
import type { Score } from '../api';
import { betterSide, formatScore, whiteAdvantage } from './score';

const centipawns = (value: number): Score => ({ kind: 'centipawns', value });
const mate = (value: number): Score => ({ kind: 'mate', value });

describe('formatScore', () => {
  it.each([
    [centipawns(35), 'white', '+0.35'],
    [centipawns(35), 'black', '-0.35'],
    [centipawns(0), 'black', '+0.00'],
    [mate(3), 'white', '+M3'],
    [mate(-3), 'white', '-M3'],
    [mate(-3), 'black', '+M3'],
    [mate(0), 'white', '-M0'],
  ] as const)('shows %o with %s to move as %s', (score, turn, expected) => {
    expect(formatScore(score, turn)).toBe(expected);
  });
});

describe('whiteAdvantage', () => {
  it('ranks a faster mate higher', () => {
    expect(whiteAdvantage(mate(1), 'white')).toBeGreaterThan(whiteAdvantage(mate(5), 'white'));
    expect(whiteAdvantage(mate(5), 'white')).toBeGreaterThan(
      whiteAdvantage(centipawns(900), 'white'),
    );
  });
});

describe('betterSide', () => {
  it('calls half a pawn or less even', () => {
    expect(betterSide(centipawns(50), 'white')).toBe('even');
    expect(betterSide(centipawns(51), 'black')).toBe('black');
    expect(betterSide(mate(-2), 'black')).toBe('white');
  });
});
