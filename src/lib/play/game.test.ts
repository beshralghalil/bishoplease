import { expect, it, vi } from 'vitest';

vi.mock('../api', () => ({}));

import type { Study } from '../study.svelte';
import { Game } from './game.svelte';
import type { Nearby, State } from './nearby.svelte';

const START = 'rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1';

it('leaves your move on the board while the host confirms it', async () => {
  const node = (id: number, children: number[]) => [id, { id, uci: '', fen: START, children }];
  const study = {
    nodes: new Map([node(0, [1]), node(1, [])] as never),
    currentId: 1,
    open: async () => true,
    edit: vi.fn(async () => true),
    select: vi.fn(async () => {}),
  };
  const game = new Game(study as unknown as Study);
  const line = { role: 'guest', isConnected: true, name: '' } as Nearby;
  await game.start({ versus: { kind: 'nearby', line, name: '' }, you: 'white', id: 1 });

  await game.follow({ moves: ['', 'e7e5'], time: null, end: null } as unknown as State);
  expect(study.edit).toHaveBeenCalledOnce();
  expect(study.select).not.toHaveBeenCalled();
});
