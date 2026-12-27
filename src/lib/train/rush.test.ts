import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { Exercise, Played } from '../api';

const kept = vi.hoisted(() => vi.fn(async () => {}));
vi.mock('../board/sound', () => ({ playSound: () => {} }));
vi.mock('../api', () => ({
  rushBests: async () => [{ mode: 'three', score: 4 }],
  keepRush: kept,
  lookAt: async () => ({}),
  stopJudge: async () => {},
  recordAnswer: () => Promise.reject(new Error('A rush is not graded')),
  tryMove: async (fen: string, uci: string): Promise<Played> => played(uci, fen),
}));

import { ratingAt, Rush } from './rush.svelte';
import { Trainer } from './trainer.svelte';

const WHITE = '8/8/8/8/8/8/8/K1k5 w - - 0 1';
const BLACK = '8/8/8/8/8/8/8/K1k5 b - - 0 1';
const played = (uci: string, fen: string) => ({
  ...{ uci, san: uci, sacrifice: false, opening: null },
  fen: fen === WHITE ? BLACK : WHITE,
});
/** Black moves first, then white has to find `good`. */
const puzzle = (key: number) =>
  ({
    ...{ kind: 'puzzle', key: `${key}`, side: 'white', fen: BLACK, from: 1, path: [], title: '' },
    steps: [played('first', BLACK), played('good', WHITE)].map((step) => ({
      ...{ ...step, key: '', others: [] },
    })),
  }) as unknown as Exercise;

async function begin(mode: 'three' | 'streak') {
  const trainer = new Trainer();
  const rush = new Rush(mode);
  let count = 2;
  const more = async () => [puzzle(count++)];
  void trainer.start({ title: '', exercises: [puzzle(1)], more, rush });
  await vi.advanceTimersByTimeAsync(600);
  return { trainer, rush };
}

beforeEach(() => void vi.useFakeTimers());
afterEach(() => {
  vi.useRealTimers();
  kept.mockClear();
});

it('goes on by itself after every answer, and ends with the third miss', async () => {
  const { trainer, rush } = await begin('three');
  for (const move of ['good', 'bad', 'good', 'bad']) {
    expect(trainer.state).toBe('try');
    await trainer.try(move);
    await vi.advanceTimersByTimeAsync(2000);
  }
  expect([rush.score, rush.misses, rush.isOver]).toEqual([2, 2, false]);
  await trainer.try('bad');
  await vi.advanceTimersByTimeAsync(2000);
  expect([trainer.state, rush.isOver, rush.missed.length]).toEqual(['done', true, 3]);
  expect(kept).toHaveBeenCalledExactlyOnceWith('three', 2);
});

it('ends when the time is up, also in the middle of a puzzle', async () => {
  const { trainer, rush } = await begin('three');
  await trainer.try('good');
  await vi.advanceTimersByTimeAsync(180_000);
  expect([trainer.state, rush.left, rush.score]).toEqual(['done', 0, 1]);
  await trainer.try('good');
  expect(rush.score).toBe(1);
});

it('ends a streak with the first miss, and keeps no empty score', async () => {
  const { trainer, rush } = await begin('streak');
  expect(rush.left).toBeUndefined();
  await trainer.try('bad');
  await vi.advanceTimersByTimeAsync(2000);
  expect(trainer.state).toBe('done');
  expect(kept).not.toHaveBeenCalled();
});

it('keeps nothing when you leave', async () => {
  const { trainer, rush } = await begin('three');
  await trainer.try('good');
  trainer.stop();
  await vi.advanceTimersByTimeAsync(200_000);
  expect(rush.isOver).toBe(true);
  expect(kept).not.toHaveBeenCalled();
});

it('gets harder, but not without end', () => {
  expect([ratingAt(0), ratingAt(10), ratingAt(500)]).toEqual([500, 900, 2500]);
});
