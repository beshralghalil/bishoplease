import { expect, test } from 'vitest';
import { flatten, middle, overSquares, project, type Corners } from './shape';

const TILTED: Corners = [
  { x: 30, y: 10 },
  { x: 70, y: 10 },
  { x: 100, y: 90 },
  { x: 0, y: 90 },
];

test('puts the edges on the corners', () => {
  const at = project(TILTED);
  const found = [at(0, 0), at(1, 0), at(1, 1), at(0, 1)];
  for (const [index, { x, y }] of found.entries()) {
    expect(x).toBeCloseTo(TILTED[index]!.x);
    expect(y).toBeCloseTo(TILTED[index]!.y);
  }
});

test('what is far away looks smaller', () => {
  const { x, y } = project(TILTED)(0.5, 0.5);
  expect(x).toBeCloseTo(50);
  expect(y).toBeLessThan(50);
});

test('looks above a square, where the piece is', () => {
  // Squares of 10 pixels.
  const [first] = overSquares(middle(100, 100));
  const last = overSquares(middle(100, 100))[63];
  expect(first).toEqual([
    { x: 9, y: -4 },
    { x: 21, y: -4 },
    { x: 21, y: 20.5 },
    { x: 9, y: 20.5 },
  ]);
  expect(last![2]).toEqual({ x: 91, y: 90.5 });
});

test('straightens a part of the picture', () => {
  // Left half black, right half white.
  const [width, height] = [64, 64];
  const data = Float32Array.from({ length: width * height }, (_, index) =>
    index % width < 32 ? 0 : 255,
  );
  const flat = flatten({ data, width, height }, middle(width, height), 4, 4);
  expect([...flat.slice(0, 4)]).toEqual([0, 0, 255, 255]);
});
