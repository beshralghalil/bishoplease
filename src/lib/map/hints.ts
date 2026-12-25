import type { Score } from '../api';
import { isBlunt, type EvalOf, type Reviewed } from '../review/judge';
import type { Nodes } from './lines';

/** A better move nobody has tried yet. */
export interface Hint {
  from: number;
  uci: string;
  score: Score;
}

/** Adds a side line with the best move at every mistake. Their ids are below -1. */
export function addHints(
  nodes: Nodes,
  moments: Reviewed[],
  evalOf: EvalOf,
): { nodes: Nodes; hints: Map<number, Hint> } {
  const all = new Map(nodes);
  const hints = new Map<number, Hint>();
  for (const { node, verdict } of moments) {
    const from = all.get(node.parent ?? -1);
    const found = from && evalOf(from);
    const [uci, san] = [found?.moves[0], found?.san[0]];
    if (!found || !uci || !san || !verdict || !isBlunt(verdict.label)) continue;
    if (from.children.some((id) => all.get(id)?.uci === uci)) continue;
    // -1 means no move everywhere else.
    const id = -1 - node.id;
    hints.set(id, { from: from.id, uci, score: found.score });
    // The position is not known here, but its move number is the same.
    const plain = { name: '', comment: '', symbols: [], shapes: [], children: [], twin: null };
    all.set(id, { ...node, ...plain, id, uci, san, eval: null });
    all.set(from.id, { ...from, children: [...from.children, id] });
  }
  return { nodes: all, hints };
}
