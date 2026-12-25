import { expect, it } from 'vitest';
import { summarise } from './frames';

it('summarises steady frames', () => {
  expect(summarise(Array(100).fill(10))).toEqual({ fps: 100, p95: 10, worst: 10, slow: 0 });
});

it('reports hitches', () => {
  const stats = summarise([...Array(90).fill(10), ...Array(10).fill(100)]);
  expect(stats).toEqual({ fps: 52.6, p95: 100, worst: 100, slow: 0.1 });
});
