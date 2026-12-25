import { expect, it } from 'vitest';
import { looseNode } from '../train/slips';
import { showSpent, timesSpent } from './times';

const move = (id: number, clock: number | null) => {
  const fen = `8/8/8/8/8/8/8/8 ${id % 2 ? 'b' : 'w'} - - 0 ${1 + (id >> 1)}`;
  return { ...looseNode({ san: 'x', uci: 'x', fen, sacrifice: false, opening: null }, id), clock };
};

it('counts the increment', () => {
  const line = [move(1, 599_000), move(2, 605_000), move(3, 580_000), move(4, 600_000)];
  expect([...timesSpent(line, '600+5')]).toEqual([
    [1, 6_000],
    [2, 0],
    [3, 24_000],
    [4, 10_000],
  ]);
});

it('says nothing where a clock is missing', () => {
  const line = [move(1, 60_000), move(2, null), move(3, 50_000), move(4, 40_000)];
  expect([...timesSpent(line, '1/86400')]).toEqual([[3, 10_000]]);
});

it('shows short and long times', () => {
  expect([1_740, 9_960, 23_400, 59_600, 125_000].map(showSpent)).toEqual([
    '1.7s',
    '10s',
    '23s',
    '1:00',
    '2:05',
  ]);
});
