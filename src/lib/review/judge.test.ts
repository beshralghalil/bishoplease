import { expect, it } from 'vitest';
import type { Eval, MoveNode } from '../api';
import { buildReport, judge, moveAccuracy } from './judge';

const START = 'rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1';

/** Only the side to move and the number matter here. */
const move = (id: number, san: string, uci: string): MoveNode => {
  const fen = START.replace('w', id % 2 ? 'b' : 'w').replace(/1$/, String(1 + (id >> 1)));
  const node = { id, parent: id - 1, children: [], san, uci, name: '', eval: null, twin: null };
  return { ...node, fen: id ? fen : START, comment: '', symbols: [], shapes: [] };
};
const says = (value: number, best = '', depth = 20): Eval => ({
  score: { kind: 'centipawns', value },
  depth,
  moves: best ? [best] : [],
  san: best ? [best.toUpperCase()] : [],
});

it('labels a move by the winning chances it gives away', () => {
  const e4 = move(1, 'e4', 'e2e4');
  const verdict = judge(e4, says(0, 'd2d4', 22), says(-300, '', 18));
  expect(verdict).toMatchObject({ label: 'blunder', before: 50, best: 'D2D4', depth: 18 });
  expect(verdict?.drop).toBeCloseTo(25.1, 1);
  expect(judge(e4, says(0, 'd2d4'), says(-60))?.label).toBe('inaccuracy');
  expect(judge(e4, says(0, 'd2d4'), says(-20))?.label).toBe('good');
});

it('sees the game from the side that moved', () => {
  const e5 = move(2, 'e5', 'e7e5');
  expect(judge(e5, says(0), says(300))?.label).toBe('blunder');
  expect(judge(e5, says(0), says(-300))?.label).toBe('good');
});

it('gives the best move and checkmate no blame', () => {
  expect(judge(move(1, 'e4', 'e2e4'), says(100, 'e2e4'), says(20))).toMatchObject({
    label: 'best',
    drop: 0,
  });
  expect(judge(move(1, 'Qh7#', 'h5h7'), says(900))).toMatchObject({ label: 'best', after: 100 });
});

it('needs both scores', () => {
  expect(judge(move(1, 'e4', 'e2e4'), says(0))).toBeUndefined();
  expect(judge(move(1, 'e4', 'e2e4'), undefined, says(0))).toBeUndefined();
});

it('reports accuracy, counts and the moves that decided the game', () => {
  const line = [0, 1, 2, 3, 4].map((id) => move(id, `m${id}`, `u${id}`));
  const evals = [says(0), says(0), says(400), says(390), says(100)];
  const report = buildReport(line, ({ id }) => evals[id]);
  expect(report.counts.black.blunder).toBe(1);
  expect(report.moments.map(({ node }) => node.id)).toEqual([2]);
  expect(report.accuracy.white).toBeGreaterThan(90);
  expect(report.accuracy.black).toBeLessThan(70);
  expect(report.moves.map(({ white }) => Math.round(white))).toEqual([50, 81, 81, 59]);
});

it('stops where the engine has not been yet', () => {
  const line = [0, 1, 2].map((id) => move(id, 'x', 'y'));
  expect(buildReport(line, ({ id }) => (id < 2 ? says(0) : undefined)).moves).toHaveLength(1);
  expect(buildReport(line, () => undefined).moves).toHaveLength(0);
  expect(buildReport([], () => undefined).moments).toEqual([]);
});

it('rates moves like Lichess', () => {
  expect(moveAccuracy(0)).toBe(100);
  expect(moveAccuracy(10)).toBeCloseTo(64.6, 0);
  expect(moveAccuracy(100)).toBe(0);
});
