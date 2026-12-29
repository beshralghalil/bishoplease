import { expect, it } from 'vitest';
import { wheelSteps } from './wheel';

const scroll = (...parts: [deltaY: number, timeStamp: number, deltaMode?: number][]) => {
  const step = wheelSteps();
  return parts.map(([deltaY, timeStamp, deltaMode = 0]) => step({ deltaY, timeStamp, deltaMode }));
};

it('makes one step for each turn of a wheel', () => {
  expect(scroll([120, 0], [120, 50], [-53, 90], [3, 400, 1])).toEqual([1, 1, -1, 1]);
});

it('collects the small parts of a touchpad', () => {
  expect(scroll([15, 0], [15, 16], [15, 32], [15, 48])).toEqual([0, 0, 1, 0]);
});

it('forgets what was left after a pause or a turn back', () => {
  expect(scroll([30, 0], [30, 500], [-30, 520], [-30, 540])).toEqual([0, 0, 0, -1]);
});
