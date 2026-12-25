import type { MoveNode } from '../api';

export interface Cell {
  column: number;
  row: number;
}

/** Moves run left to right. The first reply stays on its parent's row; side lines go below. */
export function layout(nodes: Pick<MoveNode, 'id' | 'parent'>[]): Map<number, Cell> {
  const children = Map.groupBy(nodes, (node) => node.parent);
  const cells = new Map<number, Cell>();
  const stack = (children.get(null) ?? []).map(({ id }) => ({ id, column: 0, sideLine: false }));
  let row = 0;

  for (let next = stack.pop(); next; next = stack.pop()) {
    if (next.sideLine) row += 1;
    cells.set(next.id, { column: next.column, row });

    const replies = children.get(next.id) ?? [];
    for (const [index, { id }] of [...replies.entries()].reverse()) {
      stack.push({ id, column: next.column + 1, sideLine: index > 0 });
    }
  }
  return cells;
}
