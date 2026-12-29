import { expect, it } from 'vitest';
import { outline } from './arrow';

const rounded = (x: number, y: number) =>
  outline([0, 0], [x, y]).map((point) => point.map((value) => +value.toFixed(3) + 0));

it('draws a straight arrow from beside the piece to the middle of the square', () => {
  expect(rounded(0, 2)).toEqual([
    [-0.105, 0.36],
    [-0.105, 1.64],
    [-0.26, 1.64],
    [0, 2],
    [0.26, 1.64],
    [0.105, 1.64],
    [0.105, 0.36],
  ]);
});

it('bends an arrow that goes like a knight, the long way first', () => {
  expect(rounded(1, 2)).toEqual([
    [-0.105, 0.36],
    [-0.105, 2.105],
    [0.64, 2.105],
    [0.64, 2.26],
    [1, 2],
    [0.64, 1.74],
    [0.64, 1.895],
    [0.105, 1.895],
    [0.105, 0.36],
  ]);
  expect(rounded(-2, -1)).toHaveLength(9);
  expect(rounded(-2, -1)[4]).toEqual([-2, -1]);
});

it('leaves every other arrow straight', () => {
  for (const [x, y] of [
    [2, 2],
    [1, 1],
    [2, 4],
    [1, 3],
    [7, 0],
  ] as const)
    // prettier-ignore
    expect(rounded(x, y)).toHaveLength(7);
});
