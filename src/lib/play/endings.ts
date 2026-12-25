import type { Color, Ending } from '../api';

export type Winner = Color | 'draw';

export const ENDINGS: Record<Ending, { winner: Winner; reason: string }> = {
  whiteMates: { winner: 'white', reason: 'by checkmate' },
  blackMates: { winner: 'black', reason: 'by checkmate' },
  stalemate: { winner: 'draw', reason: 'by stalemate' },
  insufficientMaterial: { winner: 'draw', reason: 'because neither side can checkmate' },
  fiftyMoves: { winner: 'draw', reason: 'by the fifty-move rule' },
  repetition: { winner: 'draw', reason: 'by repetition' },
};
export const RESULTS: Record<Winner, string> = { white: '1-0', black: '0-1', draw: '1/2-1/2' };

export function describeEnding(ending: Ending): string {
  const { winner, reason } = ENDINGS[ending];
  if (winner === 'draw') return `Draw ${reason}`;
  return `${winner === 'white' ? 'White' : 'Black'} wins ${reason}`;
}
