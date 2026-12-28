import { expect, it } from 'vitest';
import type { MoveNode, Score } from '../api';
import * as lines from './lines';

/** Builds a tree from `[id, parent]` pairs. The start is 0. */
function tree(...pairs: [number, number][]): Map<number, MoveNode> {
  const node = (id: number, parent: number | null) =>
    ({ id, parent, children: [] as number[], san: `m${id}` }) as unknown as MoveNode;
  const nodes = new Map([[0, node(0, null)]]);
  for (const [id, parent] of pairs) {
    nodes.set(id, node(id, parent));
    nodes.get(parent)?.children.push(id);
  }
  return nodes;
}

// 1 2 3 4, with 5 6 instead of 2, 7 instead of 6 and 8 instead of 1.
const nodes = tree([1, 0], [2, 1], [3, 2], [4, 3], [5, 1], [6, 5], [7, 5], [8, 0]);
it('finds the way to a move and what follows it', () => {
  expect(lines.pathTo(nodes, 6)).toEqual([0, 1, 5, 6]);
  expect(lines.lineThrough(nodes, 5).map((move) => move.id)).toEqual([1, 5, 6]);
});

it('knows which side line a move is in', () => {
  expect(lines.branchOf(nodes, 4)).toBeUndefined();
  expect(lines.branchOf(nodes, 6)?.id).toBe(5);
  expect(lines.branchOf(nodes, 7)?.id).toBe(7);
});

it('counts moves', () => {
  const count = lines.countAllMoves(nodes);
  expect([0, 1, 5, 4].map((id) => count.get(id))).toEqual([9, 7, 3, 1]);
  expect(lines.countMoves(nodes, 5)).toBe(3);
});

it('uses the first score in a line', () => {
  const score: Score = { kind: 'centipawns', value: 20 };
  const scoreOf = (node: MoveNode) => (node.id === 3 ? score : undefined);
  expect(lines.lineScore(nodes, 1, scoreOf)).toBe(score);
  expect(lines.lineScore(nodes, 5, scoreOf)).toBeUndefined();
});

it('moves between the alternatives of the closest choice', () => {
  expect(lines.nextAlternative(nodes, 2, 1)).toBe(5);
  expect(lines.nextAlternative(nodes, 4, 1)).toBe(5);
  expect(lines.nextAlternative(nodes, 5, 1)).toBe(2);
  expect(lines.nextAlternative(nodes, 1, -1)).toBe(8);
  expect(lines.nextAlternative(nodes, 0, 1)).toBeUndefined();
});

it('finds where lines split', () => {
  expect([6, 5, 3, 4, 0].map((id) => lines.splitOf(nodes, id)?.id)).toEqual([5, 5, 1, 1, 0]);
  expect(lines.splitOf(tree([1, 0]), 1)).toBeUndefined();
});
