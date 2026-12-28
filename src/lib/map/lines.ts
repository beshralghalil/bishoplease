import type { MoveNode, Score } from '../api';

export type Nodes = ReadonlyMap<number, MoveNode>;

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

/** The closest position with several moves to choose from, here or up the line. */
export function splitOf(nodes: Nodes, id: number): MoveNode | undefined {
  let node = nodes.get(id);
  while (node && node.children.length < 2) node = nodes.get(node.parent ?? -1);
  return node;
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

/** The same for every move at once. */
export function countAllMoves(nodes: Nodes): Map<number, number> {
  const counts = new Map<number, number>();
  // Later moves have higher ids, so children come before their parent.
  for (const { id, children } of [...nodes.values()].sort((a, b) => b.id - a.id)) {
    counts.set(
      id,
      children.reduce((sum, child) => sum + (counts.get(child) ?? 1), 1),
    );
  }
  return counts;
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
