import { expect, test } from 'vitest';
import { turned } from './peek.svelte';

test('goes along a line and stops at both ends', () => {
  const line = {
    score: { kind: 'mate' as const, value: 1 },
    chances: null,
    moves: ['a', 'b'],
    san: [],
  };
  const held = { list: '', fen: '', lines: [line], line: 0, step: 0 };
  const forward = turned(held, 1);
  expect(forward.step).toBe(1);
  expect(turned(forward, 1).step).toBe(1);
  // Before the first move is the position itself.
  expect(turned(turned(held, -1), -1).step).toBe(-1);
});
