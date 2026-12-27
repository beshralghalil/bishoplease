import { expect, it } from 'vitest';
import { bend } from './knight';

/** As the board library draws it: straight, and a little too short. */
const arrow = (x: number, y: number, gap = 10 / 64): [number, number] => {
  const share = 1 - gap / Math.hypot(x, y);
  return [x * share, y * share];
};

it('bends an arrow that goes like a knight, the long way first', () => {
  const ends = (x: number, y: number, gap?: number) =>
    bend([0, 0], arrow(x, y, gap))?.map((point) => point.map((value) => +value.toFixed(2)));
  expect(ends(1, -2)).toEqual([[0, 0], [0, -2], [0.84, -2]]); // prettier-ignore
  expect(ends(-2, 1)).toEqual([[0, 0], [-2, 0], [-2, 0.84]]); // prettier-ignore
  // Shorter where arrows meet.
  expect(ends(2, 1, 20 / 64)?.at(-1)).toEqual([2, 0.69]);
});

it('leaves every other arrow straight', () => {
  for (const [x, y] of [
    [0, 2],
    [2, 2],
    [1, 1],
    [2, 4],
    [1, 3],
    [3, 6],
    [7, 0],
  ] as const)
    // prettier-ignore
    for (const gap of [10 / 64, 20 / 64]) expect(bend([0, 0], arrow(x, y, gap))).toBeUndefined();
});
