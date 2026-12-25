import type { Color, Score } from '../api';

/** Positive favours White. Mates rank above any centipawn score. */
export function whiteAdvantage(score: Score, turn: Color): number {
  const sign = turn === 'white' ? 1 : -1;
  if (score.kind === 'centipawns') return sign * score.value;
  // "Mate in 0" means the side to move is already mated.
  return sign * (score.value > 0 ? 100_000 - score.value : -100_000 - score.value);
}

/** Who is better, by more than half a pawn. */
export function betterSide(score: Score, turn: Color): Color | 'even' {
  const advantage = whiteAdvantage(score, turn);
  if (Math.abs(advantage) <= 50) return 'even';
  return advantage > 0 ? 'white' : 'black';
}

export function formatScore(score: Score, turn: Color): string {
  const sign = whiteAdvantage(score, turn) < 0 ? '-' : '+';
  const size = Math.abs(score.value);
  return score.kind === 'mate' ? `${sign}M${size}` : `${sign}${(size / 100).toFixed(2)}`;
}
