import { expect, it, vi } from 'vitest';

vi.mock('./api', () => ({
  stopJudge: async () => {},
  viewNode: async () => undefined,
  playLine: async () => [{ san: 'e5', uci: 'e7e5', fen: '8/8/8/8/8/8/8/K6k w - - 0 2' }],
}));

import { Desk } from './desk.svelte';

it('goes back from a board to the page it was opened from', () => {
  const desk = new Desk();
  desk.go('games');
  desk.go('board');
  desk.leave();
  expect(desk.page).toBe('games');
  desk.leave();
  expect(desk.page).toBe('home');
});

it('goes back from practising an opening to that opening, then to all of them', () => {
  const desk = new Desk();
  desk.go('home');
  desk.go('course');
  desk.solve({ title: '', exercises: [{ key: 'one', steps: [] } as never] });
  expect(desk.page).toBe('train');
  desk.leave();
  expect(desk.page).toBe('course');
  desk.leave();
  expect([desk.page, desk.learnTab]).toEqual(['learn', 'openings']);
});

it('goes back from a picture to what was set up before, then to the board', () => {
  const desk = new Desk();
  desk.go('board');
  desk.setUp();
  desk.readPicture('8/8/8/8/8/8/8/K6k w - - 0 1');
  desk.correct('8/8/8/8/8/8/8/K7');
  desk.leave();
  expect(desk.page).toBe('picture');
  desk.leave();
  expect([desk.page, desk.drawn]).toEqual(['editor', '8/8/8/8/8/8/8/K6k w - - 0 1']);
  desk.leave();
  expect(desk.page).toBe('board');
});

it('ends a line that is shown when a move is chosen, also the one you are at', async () => {
  const desk = new Desk();
  const from = { id: 0, san: '', fen: '8/8/8/8/8/8/8/K6k b - - 0 1', children: [] } as never;
  desk.study.nodes = new Map([[0, from]]);
  await desk.demo.show('Best line', from, ['e7e5']);
  expect(desk.demo.isOn).toBe(true);
  void desk.study.select(0, false);
  expect(desk.demo.isOn).toBe(false);
});
