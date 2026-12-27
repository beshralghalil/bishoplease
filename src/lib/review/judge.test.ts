import { expect, it } from 'vitest';
import type { Eval, MoveNode } from '../api';
import { buildReport, judge, knownDrop, moveAccuracy, type Earlier } from './judge';

const START = 'rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1';

/** Only the side to move and the number matter here. */
const move = (id: number, san: string, uci: string): MoveNode => {
  const fen = START.replace('w', id % 2 ? 'b' : 'w').replace(/1$/, String(1 + (id >> 1)));
  const node = { id, parent: id - 1, children: [], san, uci, name: '', eval: null, twin: null };
  const played = { fen: id ? fen : START, sacrifice: false, opening: null, clock: null };
  return { ...node, ...played, comment: '', symbols: [], shapes: [] };
};
const says = (value: number, best = '', depth = 20, second?: number): Eval => ({
  score: { kind: 'centipawns', value },
  depth,
  moves: best ? [best] : [],
  san: best ? [best.toUpperCase()] : [],
  second: second === undefined ? null : { kind: 'centipawns', value: second },
  others: [],
});

it('labels a move by the winning chances it gives away', () => {
  const e4 = move(1, 'e4', 'e2e4');
  const verdict = judge(e4, says(0, 'd2d4', 22), says(-300, '', 18));
  expect(verdict).toMatchObject({ label: 'blunder', before: 50, best: 'D2D4', depth: 18 });
  expect(verdict?.drop).toBeCloseTo(25.1, 1);
  expect(judge(e4, says(0, 'd2d4'), says(-60))?.label).toBe('inaccuracy');
  expect(judge(e4, says(0, 'd2d4'), says(-20))?.label).toBe('excellent');
  expect(judge(e4, says(0, 'd2d4'), says(-40))?.label).toBe('good');
});

it('sees the game from the side that moved', () => {
  const e5 = move(2, 'e5', 'e7e5');
  expect(judge(e5, says(0), says(300))?.label).toBe('blunder');
  expect(judge(e5, says(0), says(-300))?.label).toBe('excellent');
});

it('gives the best move and checkmate no blame', () => {
  expect(judge(move(1, 'e4', 'e2e4'), says(100, 'e2e4'), says(20))).toMatchObject({
    label: 'best',
    drop: 0,
  });
  expect(judge(move(1, 'Qh7#', 'h5h7'), says(900))).toMatchObject({ label: 'best', after: 100 });
});

it('calls the only good move great', () => {
  const only = move(1, 'e4', 'e2e4');
  const label = (second: number, earlier?: Earlier) =>
    judge(only, says(100, 'e2e4', 20, second), says(100), earlier)?.label;
  expect(label(-200)).toBe('great');
  expect(label(60)).toBe('best');
  // Taking back is what everybody does.
  const taken = { node: move(0, 'dxe4', 'd5e4'), eval: undefined };
  expect(label(-200, taken)).toBe('best');
  // Winning either way.
  expect(judge(only, says(1500, 'e2e4', 20, 600), says(1500))?.label).toBe('best');
});

it('calls a sacrifice that works brilliant', () => {
  const gift = { ...move(1, 'Bxh7+', 'd3h7'), sacrifice: true };
  const label = (before: Eval, after: number) => judge(gift, before, says(after))?.label;
  expect(label(says(150, 'd3h7', 20, 50), 150)).toBe('brilliant');
  // Something quiet was as good, it loses, or the game was won anyway.
  expect(label(says(150, 'd3h7', 20, 140), 150)).toBe('best');
  expect(label(says(150, 'd1h5'), -300)).toBe('blunder');
  expect(label(says(1500, 'd3h7', 20, 900), 1500)).toBe('best');
});

it('tells a missed chance from a mistake', () => {
  const reply = move(1, 'h3', 'h2h3');
  const earlier = (value: number) => ({ node: move(0, 'a6', 'a7a6'), eval: says(value) });
  expect(judge(reply, says(400, 'd1h5'), says(0), earlier(0))?.label).toBe('miss');
  expect(judge(reply, says(400, 'd1h5'), says(0), earlier(400))?.label).toBe('blunder');
  expect(judge(reply, says(400, 'd1h5'), says(-400), earlier(0))?.label).toBe('blunder');
});

it('knows book moves, but not bad ones', () => {
  const book = { ...move(1, 'e4', 'e2e4'), opening: '' };
  expect(judge(book, says(20, 'e2e4'), says(20))?.label).toBe('book');
  expect(judge(book, says(20, 'd2d4'), says(-100))?.label).not.toBe('book');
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

it('knows from the best moves what another one gives away', () => {
  const line = (uci: string, value: number) => ({ uci, score: says(value).score });
  const close = { ...says(100, 'e2e4'), others: [line('d2d4', 90), line('a2a4', -200)] };
  const drop = (uci: string, before: Eval, san = 'x') => knownDrop(move(1, san, uci), before);
  expect(drop('e2e4', close)).toEqual({ drop: 0, atLeast: false });
  expect(drop('d2d4', close)?.drop).toBeLessThan(2);
  expect(drop('a2a4', close)).toMatchObject({ atLeast: false });
  // Worse than the third, which is already bad.
  expect(drop('h2h4', close)).toMatchObject({ drop: drop('a2a4', close)!.drop, atLeast: true });
  expect(drop('h2h4', close, 'Qh7#')?.drop).toBe(0);
  // The third is still good, so the fourth may be too.
  const open = { ...close, others: [line('d2d4', 90), line('c2c4', 85)] };
  expect(drop('h2h4', open)).toBeUndefined();
  expect(drop('h2h4', says(100, 'e2e4'))).toBeUndefined();
});
