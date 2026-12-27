import { expect, it } from 'vitest';
import type { Eval, MoveNode } from '../api';
import type { Reviewed, Verdict } from '../review/judge';
import { looseNode } from '../train/slips';
import { drawGraph } from './graph';
import { addHints } from './hints';

const node = (id: number, uci: string, children: number[]): MoveNode => ({
  ...looseNode(
    { san: uci, uci, fen: '8/8/8/8/8/8/8/8 b - - 0 1', sacrifice: false, opening: null },
    id,
  ),
  parent: id ? id - 1 : null,
  children,
});
const blunder = (node: MoveNode): Reviewed => ({
  ...{ node, color: 'white', white: 10 },
  verdict: { label: 'blunder' } as Verdict,
});
const wants = (uci: string): Eval => ({
  ...{ score: { kind: 'centipawns', value: 30 }, depth: 12, second: null, others: [] },
  ...{ moves: [uci], san: [uci] },
});

it('suggests a better move, even at the very first one', () => {
  const nodes = new Map([node(0, '', [1]), node(1, 'f2f3', [])].map((node) => [node.id, node]));
  const found = addHints(nodes, [blunder(nodes.get(1)!)], () => wants('e2e4'));
  expect([...found.hints.values()]).toMatchObject([{ from: 0, uci: 'e2e4' }]);
  // It has to end: nothing may be found under the id that means no move.
  expect(drawGraph(found.nodes, { isOpen: () => true, isKept: () => true }).lanes).toBe(2);
  expect(nodes.get(0)?.children).toEqual([1]);
});

it('suggests nothing that is already there', () => {
  const nodes = new Map([node(0, '', [1]), node(1, 'f2f3', [])].map((node) => [node.id, node]));
  expect(addHints(nodes, [blunder(nodes.get(1)!)], () => wants('f2f3')).hints.size).toBe(0);
});
