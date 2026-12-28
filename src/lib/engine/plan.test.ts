import { expect, it } from 'vitest';
import { planOf } from './plan';

it('follows each piece along its way', () => {
  const line = ['b1d2', 'a7a6', 'd2f1', 'a6a5', 'e2e4', 'h7h6', 'f1g3', 'h6h5', 'g3f5'];
  expect(planOf(line).map(({ color, from, to }) => `${color} ${from}${to}`)).toEqual([
    'green b1d2',
    'green d2f1',
    'yellow e2e4',
    'green f1g3',
  ]);
});

it('gives a piece that comes to a left square its own colour', () => {
  const [first, second] = planOf(['e2e4', 'a7a6', 'd1e2']);
  expect(first?.color).not.toBe(second?.color);
});
