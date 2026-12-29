import type { Color, Score } from '../api';
import { t } from '../language/language.svelte';

/** White's winning chances from 0 to 1. The curve Lichess fitted to real games. */
export function whiteShare({ kind, value }: Score): number {
  if (kind === 'mate') return value > 0 ? 1 : 0;
  return 1 / (1 + Math.exp(-0.00368208 * value));
}

/** Who is better, by more than half a pawn. */
export function betterSide({ kind, value }: Score): Color | 'even' {
  if (kind === 'centipawns' && Math.abs(value) <= 50) return 'even';
  return value > 0 ? 'white' : 'black';
}

export function formatScore({ kind, value }: Score): string {
  const sign = value < 0 ? '−' : '+';
  const size = Math.abs(value);
  return kind === 'mate'
    ? `${sign}M${size}`
    : `${sign}${(size / 100).toFixed(size < 1000 ? 2 : 0)}`;
}

/** The score as a sentence, for screen readers and tooltips. */
export function describeScore(score: Score): string {
  const side = t(score.value > 0 ? 'White' : 'Black');
  if (score.kind === 'mate') return t('{side} mates in {n}', { side, n: Math.abs(score.value) });
  if (betterSide(score) === 'even') return t('About even');
  const pawns = (Math.abs(score.value) / 100).toFixed(1);
  return t('{side} is better by {pawns} pawns', { side, pawns });
}
