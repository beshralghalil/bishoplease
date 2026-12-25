import { expect, it } from 'vitest';
import type { MoveNode } from '../api';
import { drawGraph, type Graph } from './graph';

/** Builds a tree from `[id, parent]` pairs. The start is 0. */
function tree(...pairs: [number, number][]): Map<number, MoveNode> {
  const plies = new Map([[0, 0]]);
  const add = (id: number, parent: number | null) => {
    const ply = parent === null ? 0 : plies.get(parent)! + 1;
    plies.set(id, ply);
    const fen = `8/8/8/8/8/8/8/8 ${ply % 2 ? 'b' : 'w'} - - 0 ${1 + (ply >> 1)}`;
    return { id, parent, fen, children: [] as number[] } as unknown as MoveNode;
  };
  const nodes = new Map([[0, add(0, null)]]);
  for (const [id, parent] of pairs) {
    nodes.set(id, add(id, parent));
    nodes.get(parent)?.children.push(id);
  }
  return nodes;
}

const line = (from: number, parent: number, count: number) =>
  Array.from({ length: count }, (_, index): [number, number] => [
    from + index,
    index ? from + index - 1 : parent,
  ]);

const ALL = { isOpen: () => true, isKept: () => true };
/** `row: lane=id`, with `*` for a leaf. */
const show = ({ rows }: Graph) =>
  rows.map(({ dots, leaves, quiet }) => {
    if (quiet) return `${quiet.plies.length} quiet`;
    const spots = [
      ...dots.map(({ lane, node }) => [lane, `${node.id}`] as const),
      ...leaves.map(({ lane, folded }) => [lane, folded === undefined ? '*' : '+'] as const),
    ];
    return spots
      .sort(([a], [b]) => a - b)
      .map(([lane, text]) => `${lane}=${text}`)
      .join(' ');
  });

it('puts moves of the same number next to each other', () => {
  // 1 2 3, with 4 5 instead of 2.
  const graph = drawGraph(tree([1, 0], [2, 1], [3, 2], [4, 1], [5, 4]), ALL);
  expect(show(graph)).toEqual(['0=0', '0=1', '0=2 1=4', '0=3 1=5', '0=* 1=*']);
  expect(graph.rows.map(({ number }) => number)).toEqual(['', '1.', '', '2.', '']);
  expect(graph.rows[2]?.dots[1]).toMatchObject({ isBranch: true, from: { lane: 0, row: 1 } });
  expect(graph.rows[3]?.dots[1]).toMatchObject({ isBranch: false, from: { lane: 1, row: 2 } });
});

it('gives the later branch the closer lane, so connections do not cross', () => {
  const nodes = tree(...line(1, 0, 6), ...line(10, 1, 4), ...line(20, 2, 2));
  expect(show(drawGraph(nodes, ALL)).slice(2, 5)).toEqual([
    '0=2 2=10',
    '0=3 1=20 2=11',
    '0=4 1=21 2=12',
  ]);
});

it('uses a lane again when it is free', () => {
  const graph = drawGraph(tree(...line(1, 0, 9), [20, 1], [30, 6]), ALL);
  expect(graph.lanes).toBe(2);
});

it('shows only the first move of a folded branch', () => {
  const nodes = tree(...line(1, 0, 4), ...line(10, 1, 3), [20, 10]);
  const graph = drawGraph(nodes, { ...ALL, isOpen: () => false });
  expect(show(graph)).toEqual(['0=0', '0=1', '0=2 1=10', '0=3 1=+', '0=4', '0=*']);
});

it('folds quiet moves and connects what is around them', () => {
  const nodes = tree(...line(1, 0, 10), [20, 6]);
  const graph = drawGraph(nodes, { isOpen: () => true, isKept: () => false });
  expect(show(graph)).toEqual([
    '0=0',
    '5 quiet',
    '0=6',
    '0=7 1=20',
    '0=8 1=*',
    '0=9',
    '0=10',
    '0=*',
  ]);
  expect(graph.rows[2]?.dots[0]?.from).toEqual({ lane: 0, row: 0 });
  expect(graph.rows[2]?.number).toBe('3…');
});

it('never puts two things in one place, in a tangled tree', () => {
  const pairs: [number, number][] = [[1, 0]];
  // Always the same numbers.
  for (let id = 2, seed = 7; id < 400; id++) {
    seed = (seed * 48271) % 2147483647;
    pairs.push([id, seed % 3 ? id - 1 : seed % id]);
  }
  const { rows } = drawGraph(tree(...pairs), ALL);
  expect(rows.flatMap(({ dots }) => dots)).toHaveLength(400);
  for (const { dots, leaves } of rows) {
    const lanes = [...dots, ...leaves].map(({ lane }) => lane);
    expect(new Set(lanes).size).toBe(lanes.length);
    // Nothing between a branch and the line it leaves, unless it starts there too.
    for (const { isBranch, from, lane } of dots) {
      if (!isBranch || !from) continue;
      const crossed = dots.filter(
        (dot) => dot.lane > from.lane && dot.lane < lane && !dot.isBranch,
      );
      expect(crossed).toEqual([]);
    }
  }
});
