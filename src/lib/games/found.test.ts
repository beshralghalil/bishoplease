import { expect, it } from 'vitest';
import type { Color, FoundGame, SavedGame } from '../api';
import { matchesGame, outcomeOf, ratingTrends, showDay, titleOf } from './found';

it('tells your result from your side', () => {
  expect(outcomeOf('1-0', 'white')).toBe('Won');
  expect(outcomeOf('1-0', 'black')).toBe('Lost');
  expect(outcomeOf('1/2-1/2', 'black')).toBe('Draw');
  expect(outcomeOf('0-1', null)).toBe('0-1');
  expect(outcomeOf('*', 'white')).toBe('');
});

it('names the players with what is known about them', () => {
  const players = { white: 'Ann', whiteElo: 2500, whiteTitle: 'GM', black: 'Bo' };
  const game = { ...players, blackElo: null, blackTitle: null } as FoundGame;
  expect(titleOf(game)).toBe('GM Ann (2500) – Bo');
});

it('shows dates as far as they are known', () => {
  expect(showDay('1858')).toBe('1858');
  expect(showDay('')).toBe('');
  expect(showDay('2026-12-24')).toMatch(/2026/);
  expect(showDay('2026-12-24 11:41:27')).toMatch(/24/);
  expect(showDay('2026-99-99')).toBe('2026-99-99');
});

it('follows your rating at each speed, the most played first', () => {
  const game = (speed: string, you: Color | null, whiteElo: number, blackElo: number) =>
    ({ source: 1, speed, you, whiteElo, blackElo }) as FoundGame;
  const games = [
    game('blitz', 'white', 1520, 1400),
    game('rapid', 'black', 1000, 1600),
    game('blitz', null, 1, 1),
    game('blitz', 'black', 1000, 1510),
    game('rapid', 'white', 1590, 1000),
    game('blitz', 'white', 1500, 1000),
    game('bullet', 'white', 1300, 1000),
  ];
  expect(ratingTrends(games)).toEqual([
    { source: 1, speed: 'blitz', ratings: [1500, 1510, 1520] },
    { source: 1, speed: 'rapid', ratings: [1590, 1600] },
  ]);
});

it('finds saved games by any words', () => {
  const game = { name: 'Paris/Opera', white: 'Morphy', black: 'Duke', date: '1858' } as SavedGame;
  expect(matchesGame(game, '')).toBe(true);
  expect(matchesGame(game, 'opera 1858 ')).toBe(true);
  expect(matchesGame(game, 'opera carlsen')).toBe(false);
});
