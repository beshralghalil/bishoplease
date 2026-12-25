import type { MoveNode, Score } from '../api';

export type Nodes = ReadonlyMap<number, MoveNode>;

/** Moves with no choice between them, then the alternatives to the last one. */
export interface Stretch {
  moves: MoveNode[];
  alternatives: number[];
}

/** Splits a line where other moves were tried. `first` is the line's first move. */
export function splitLine(nodes: Nodes, first: number): Stretch[] {
  const stretches: Stretch[] = [];
  let moves: MoveNode[] = [];
  for (let node = nodes.get(first); node; node = nodes.get(node.children[0] ?? -1)) {
    moves.push(node);
    // Whoever shows this line already lists the alternatives to its first move.
    const siblings = node.id === first ? [] : alternativesTo(nodes, node);
    if (siblings.length || !node.children.length) {
      stretches.push({ moves, alternatives: siblings });
      moves = [];
    }
  }
  return stretches;
}

/** The other moves tried in the same position. Empty for a side line itself. */
export function alternativesTo(nodes: Nodes, node: MoveNode): number[] {
  const siblings = nodes.get(node.parent ?? -1)?.children ?? [];
  return siblings[0] === node.id ? siblings.slice(1) : [];
}

/** From the start to this move. */
export function pathTo(nodes: Nodes, id: number): number[] {
  const path: number[] = [];
  for (let node = nodes.get(id); node; node = nodes.get(node.parent ?? -1)) path.push(node.id);
  return path.reverse();
}

/** The path to this move and the main continuation after it, without the start. */
export function lineThrough(nodes: Nodes, id: number): MoveNode[] {
  const path = pathTo(nodes, id);
  for (let next = nodes.get(id)?.children[0]; next !== undefined;) {
    path.push(next);
    next = nodes.get(next)?.children[0];
  }
  return path.slice(1).flatMap((id) => nodes.get(id) ?? []);
}

/** The first move of the side line this move is in, or `undefined` in the real game. */
export function branchOf(nodes: Nodes, id: number): MoveNode | undefined {
  for (let node = nodes.get(id); node; node = nodes.get(node.parent ?? -1)) {
    const parent = nodes.get(node.parent ?? -1);
    if (parent && parent.children[0] !== node.id) return node;
  }
}

/** How many moves this one and everything after it hold. */
export function countMoves(nodes: Nodes, id: number): number {
  let count = 0;
  const next = [id];
  for (let at = next.pop(); at !== undefined; at = next.pop()) {
    count += 1;
    next.push(...(nodes.get(at)?.children ?? []));
  }
  return count;
}

/** For each move, how many lines go through it. */
export function countLines(nodes: Nodes): Map<number, number> {
  const lines = new Map<number, number>();
  // Later moves have higher ids, so children come before their parent.
  for (const { id, children } of [...nodes.values()].sort((a, b) => b.id - a.id)) {
    lines.set(id, children.reduce((sum, child) => sum + (lines.get(child) ?? 1), 0) || 1);
  }
  return lines;
}

/** What a line is worth: the score of its first scored move. */
export function lineScore(
  nodes: Nodes,
  first: number,
  scoreOf: (node: MoveNode) => Score | undefined,
): Score | undefined {
  for (let node = nodes.get(first); node; node = nodes.get(node.children[0] ?? -1)) {
    const score = scoreOf(node);
    if (score) return score;
  }
}

/** The next move tried at the closest choice up the line. Wraps around. */
export function nextAlternative(nodes: Nodes, id: number, step: 1 | -1): number | undefined {
  for (let node = nodes.get(id); node; node = nodes.get(node.parent ?? -1)) {
    const options = nodes.get(node.parent ?? -1)?.children ?? [];
    if (options.length > 1) {
      return options[(options.indexOf(node.id) + step + options.length) % options.length];
    }
  }
}
