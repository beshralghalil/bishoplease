import { expect, test } from 'vitest';
import { understand } from './picture.svelte';

const reading = (placement: string, doubt?: number) => {
  const confidences = Array.from({ length: 64 }, (_, tile) => (tile === doubt ? 0.4 : 1));
  return { placement, confidences, minConfidence: 0, meanConfidence: 1 };
};

test('marks the squares to check', () => {
  // The second tile is b1.
  const placement = 'rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR';
  expect(understand(reading(placement, 1))).toEqual({ placement, unsure: [57] });
});

test('turns a board with Black at the bottom', () => {
  const found = understand(reading('RNBKQBNR/PPPPPPPP/8/8/8/8/pppppppp/rnbkqbnr', 1));
  expect(found).toEqual({
    placement: 'rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR',
    unsure: [6],
  });
});
