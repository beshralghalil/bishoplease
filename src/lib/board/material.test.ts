import { expect, it } from 'vitest';
import { captured } from './material';

it('lists captured pieces and the lead', () => {
  const fen = 'rnb1kbnr/pppp1ppp/8/8/8/8/PPPP1PPP/RNBQKBNR w KQkq - 0 1';
  expect(captured(fen, 'white')).toEqual({ pieces: ['q', 'p'], lead: 9 });
  expect(captured(fen, 'black')).toEqual({ pieces: ['p'], lead: 0 });
});

it('does not call a promoted pawn captured', () => {
  const fen = 'rnbqkbnr/ppppppp1/8/8/8/8/PPPPPPP1/RNBQKBNQ w Qkq - 0 1';
  expect(captured(fen, 'black').pieces).toEqual(['r']);
});
