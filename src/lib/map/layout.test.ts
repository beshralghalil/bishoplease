import { expect, it } from 'vitest';
import { layout } from './layout';

const tree = (...parents: (number | null)[]) => parents.map((parent, id) => ({ id, parent }));

it('keeps a single line on one row', () => {
  expect([...layout(tree(null, 0, 1)).values()]).toEqual([
    { column: 0, row: 0 },
    { column: 1, row: 0 },
    { column: 2, row: 0 },
  ]);
});

it('puts deeper side lines closer to the main line', () => {
  // 0-1-2 is the main line, 3 leaves it after 0, 4 leaves it after 1.
  const cells = layout(tree(null, 0, 1, 0, 1));
  expect(cells.get(4)).toEqual({ column: 2, row: 1 });
  expect(cells.get(3)).toEqual({ column: 1, row: 2 });
});

it('never puts two moves in the same place', () => {
  const nodes = tree(null, ...Array.from({ length: 500 }, (_, i) => Math.floor(i / 3)));
  const places = [...layout(nodes).values()].map(({ column, row }) => `${column}:${row}`);
  expect(new Set(places).size).toBe(nodes.length);
});

it('handles very long lines', () => {
  const nodes = tree(null, ...Array.from({ length: 20_000 }, (_, i) => i));
  expect(layout(nodes).size).toBe(nodes.length);
});
