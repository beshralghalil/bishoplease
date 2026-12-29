import { expect, it } from 'vitest';
import { standOut, type Rgb } from './contrast';

const GREEN_BOARD: Rgb[] = [[236, 238, 216], [111, 155, 92]]; // prettier-ignore
const ORANGE: Rgb = [230, 143, 0];
const apart = (one: Rgb, other: Rgb) => Math.hypot(...one.map((value, i) => value - other[i]!));

it('keeps a colour that already stands out', () => {
  expect(standOut([ORANGE], GREEN_BOARD)).toEqual([ORANGE]);
});

it('changes a colour that looks like a square', () => {
  const [, dark] = GREEN_BOARD as [Rgb, Rgb];
  const [changed] = standOut([dark], GREEN_BOARD);
  expect(apart(changed!, dark)).toBeGreaterThan(40);
});

it('keeps the colours apart from each other', () => {
  const [one, other] = standOut([ORANGE, ORANGE], GREEN_BOARD);
  expect(apart(one!, other!)).toBeGreaterThan(40);
});

it('does not count on red and green for colour-blind people', () => {
  // As light as the dark squares, and only redder.
  const red: Rgb = [188, 125, 92];
  const [seen] = standOut([red], GREEN_BOARD);
  const [unseen] = standOut([red], GREEN_BOARD, false);
  expect(apart(unseen!, red)).toBeGreaterThan(apart(seen!, red));
});

it('finds something on any board', () => {
  for (const board of [
    [
      [0, 0, 0],
      [255, 255, 255],
    ],
    [ORANGE, ORANGE],
  ] as Rgb[][])
    // prettier-ignore
    expect(standOut([ORANGE, [208, 58, 43]], board).flat().every(Number.isFinite)).toBe(true);
});
