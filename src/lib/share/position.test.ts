import { expect, it } from 'vitest';
import { lichessLink, placed } from './position';

const START = 'rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1';

it('finds every piece and its square', () => {
  expect(placed(START)).toHaveLength(32);
  expect(placed('4k3/8/8/8/3P4/8/8/4K3 b - - 0 1')).toEqual([
    { piece: 'bK', file: 4, row: 0 },
    { piece: 'wP', file: 3, row: 4 },
    { piece: 'wK', file: 4, row: 7 },
  ]);
});

it('links to the line, or to the position if the game began elsewhere', () => {
  const line = [
    { san: 'e4', fen: 'a b' },
    { san: 'Nf6+', fen: 'c d' },
  ];
  expect(lichessLink(START, line, 1)).toBe('https://lichess.org/analysis/pgn/e4_Nf6#1');
  expect(lichessLink('x w', line, 2)).toBe('https://lichess.org/analysis/standard/c_d');
  expect(lichessLink('x w', line, 0)).toBe('https://lichess.org/analysis/standard/x_w');
});
