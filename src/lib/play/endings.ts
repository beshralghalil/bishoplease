import type { Color, Ending } from '../api';
import { t } from '../language/language.svelte';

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
  if (winner === 'draw') return `${t('Draw')} ${t(reason)}`;
  return `${t(winner === 'white' ? 'White wins' : 'Black wins')} ${t(reason)}`;
}

/** Who won and why, from what the game says and how it ended on the board. */
export function describeResult(
  { Result, Termination, Site }: Record<string, string>,
  ending: Ending | null,
): string | undefined {
  const winner = (['white', 'black', 'draw'] as const).find((side) => RESULTS[side] === Result);
  if (!winner) return ending ? describeEnding(ending) : undefined;
  const start = { white: 'White wins', black: 'Black wins', draw: 'Draw' }[winner];
  const reason = (): string => {
    // Chess.com writes a sentence: `Ann won by resignation`.
    const told = /\b(?:won|drawn) ((?:by|on) .+?)\.?$/.exec(Termination ?? '')?.[1];
    if (told) return told;
    if (/abandoned/i.test(Termination ?? '')) return 'because the other side left';
    if (Termination === 'Time forfeit') {
      return winner === 'draw' ? 'by timeout vs insufficient material' : 'on time';
    }
    if (ending && ENDINGS[ending].winner === winner) return ENDINGS[ending].reason;
    // Games on Lichess that are over without mate or a lost clock were given up or agreed.
    if (Termination === 'Normal' && /^https:\/\/lichess\.org\/(game\/)?\w+$/.test(Site ?? '')) {
      return winner === 'draw' ? 'by agreement' : 'by resignation';
    }
    return '';
  };
  return `${t(start)} ${t(reason())}`.trim();
}
