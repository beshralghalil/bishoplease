import { expect, it } from 'vitest';
import type { Eval, Exercise } from '../api';
import { DEFAULTS } from '../settings/definitions';
import rust from '../../../crates/training/src/puzzles.rs?raw';
import { describe as describeDay, planFor, streak } from './plan';
import { looseNode, phaseOf, readTitle, reasonOf, reviewOf } from './slips';
import { THEMES } from './themes';

const START = 'rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1';
const E4 = 'rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1';

const says = (kind: 'centipawns' | 'mate', value: number, uci = '', san = ''): Eval => ({
  score: { kind, value },
  depth: 12,
  moves: uci ? [uci] : [],
  san: san ? [san] : [],
  second: null,
  others: [],
});
const played = (san: string, uci: string, fen: string) => ({
  ...{ san, uci, fen },
  ...{ sacrifice: false, opening: null },
});

it('knows the parts of a game', () => {
  expect(phaseOf(START)).toBe('opening');
  expect(phaseOf(START.replace(/1$/, '11'))).toBe('middlegame');
  expect(phaseOf('4k3/pppp4/8/8/8/8/PPPP4/R3K2R w KQ - 0 9')).toBe('endgame');
});

it('says what kind of mistake a move was', () => {
  // White moved the queen to e4, where the knight on f6 can take it.
  const queen = looseNode(played('Qe4', 'd3e4', '4k3/8/5n2/8/4Q3/8/8/4K3 b - - 1 20'), 1);
  const even = says('centipawns', 0, 'd3d8', 'Qd8+');
  const lost = says('centipawns', -900, 'f6e4', 'Nxe4');
  expect(reasonOf(queen, even, lost)).toBe('lostPiece');
  expect(reasonOf(queen, even, says('mate', -2))).toBe('allowedMate');
  expect(reasonOf(queen, says('mate', 3), lost)).toBe('missedMate');
  const quiet = says('centipawns', -200, 'e8e7', 'Ke7');
  expect(reasonOf(queen, says('centipawns', 0, 'd3f3', 'Qxf3'), quiet)).toBe('missedCapture');
  expect(reasonOf(queen, even, quiet)).toBe('other');
});

it('keeps your bad moves and leaves out the other side', () => {
  const moves = [
    played('', '', START),
    played('e4', 'e2e4', E4),
    played('g5', 'g7g5', START.replace(/1$/, '2')),
  ];
  const evals = [
    says('centipawns', 30, 'd2d4', 'd4'),
    says('centipawns', -400, 'd7d5', 'd5'),
    says('centipawns', 300),
  ];
  const line = moves.map(looseNode);
  const as = (you: 'white' | 'black') =>
    reviewOf(line, (node) => evals[node.id], you, 'Ann vs Bob', 7);
  const { review, mistakes } = as('white');
  expect(review).toMatchObject({ opening: 1, middlegame: 0, endgame: 0 });
  expect(review.slips).toEqual([
    { fen: START, san: 'e4', best: 'd4', phase: 'opening', reason: 'other' },
  ]);
  expect(mistakes).toMatchObject([{ fen: START, best: 'd2d4', san: 'e4', game: 7 }]);
  expect(as('black').mistakes).toMatchObject([{ fen: E4, best: 'd7d5', san: 'g5' }]);
});

it('starts the day at midnight where you are', () => {
  const plan = planFor({ ...DEFAULTS, puzzleLevel: 'harder' }, new Date(2026, 11, 25, 14, 20));
  expect(plan.day).toBe(new Date(2026, 11, 25).getTime() / 1000);
  expect(plan.rating).toBe(1800);
});

it('describes a day in words', () => {
  const kinds = (...kinds: Exercise['kind'][]) => kinds.map((kind) => ({ kind }) as Exercise);
  expect(describeDay(kinds('puzzle', 'opening', 'mistake', 'opening'))).toBe(
    '2 openings, 1 mistake of yours, and 1 puzzle',
  );
  expect(describeDay([])).toBe('');
});

it('offers only themes that Rust knows', () => {
  const known = new Set([...rust.matchAll(/^ {4}"(\w+)",$/gm)].map(([, name]) => name));
  const offered = THEMES.flatMap(({ themes }) => Object.keys(themes));
  expect(offered.filter((theme) => !known.has(theme))).toEqual([]);
});

it('counts days in a row, and today is not lost yet', () => {
  const days = (text: string) =>
    [...text].map((mark) => ({ right: mark === 'x' ? 1 : 0, wrong: 0 }));
  expect(['x.xx', 'x.xx.', 'xx', '....', 'x..', ''].map((text) => streak(days(text)))).toEqual([
    2, 2, 2, 0, 0, 0,
  ]);
});

it('takes the name of a game apart', () => {
  expect(readTitle('Ann vs Bob, 2026-12-24')).toEqual({
    white: 'Ann',
    black: 'Bob',
    played: '2026-12-24',
  });
  expect(readTitle('Li, Wei vs Bo, ')).toEqual({ white: 'Li, Wei', black: 'Bo', played: '' });
});
