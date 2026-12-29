import type { GrayImage } from '@scoriiu/fenshot';
import { expect, test } from 'vitest';
import { cutCells, hasInk, HEIGHT, tidy, WIDTH } from './cell';
import { fromBox } from './shape';

/** Grey paper with dark boxes on it. */
function paper(width: number, height: number, ...boxes: [number, number, number, number][]) {
  const data = new Float32Array(width * height).fill(200);
  for (const [x0, y0, x1, y1] of boxes) {
    for (let y = y0; y < y1; y++) data.fill(80, y * width + x0, y * width + x1);
  }
  return { data, width, height } satisfies GrayImage;
}

test('cuts White and Black by turns', () => {
  // Two rows of two cells, and only Black wrote something, in the second row.
  const sheet = paper(400, 100, [250, 60, 280, 90]);
  const cells = cutCells(sheet, fromBox({ x0: 0, y0: 0, x1: 400, y1: 100 }), 2);
  expect(cells.map(hasInk)).toEqual([false, false, false, true]);
  expect(cells[0]).toMatchObject({ width: 256, height: 64 });
});

test('does not take the lines of the table for writing', () => {
  expect(hasInk(paper(256, 64, [0, 0, 256, 5], [0, 58, 256, 64], [0, 0, 6, 64]))).toBe(false);
});

test('puts the writing in the middle of white', () => {
  const { data, width, height } = tidy(paper(300, 64, [30, 10, 60, 50]));
  expect([width, height]).toEqual([WIDTH, HEIGHT]);
  const row = [...data.slice(32 * WIDTH, 33 * WIDTH)];
  const dark = row.flatMap((light, x) => (light < 128 ? [x] : []));
  expect((dark[0]! + dark.at(-1)!) / 2).toBeCloseTo(WIDTH / 2, -1);
  expect(Math.max(...row)).toBe(255);
  expect(Math.min(...row)).toBe(0);
});

test('an empty cell stays a picture', () => {
  expect([...tidy(paper(300, 64)).data].every(Number.isFinite)).toBe(true);
});
