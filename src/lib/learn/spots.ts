import type { Patterns, Rate } from '../api';
import { t } from '../language/language.svelte';

export const PHASES: Record<string, string> = {
  opening: 'Opening, to move 10',
  middlegame: 'Middlegame',
  endgame: 'Endgame',
};
export const REASONS: Record<string, string> = {
  allowedMate: 'Allowed checkmate',
  missedMate: 'Missed checkmate',
  lostPiece: 'Let a piece be taken',
  missedCapture: 'Missed a capture',
  other: 'Something else',
};
/** How long a move took. */
export const SPENT: Record<string, string> = {
  '2s': 'Under 2 seconds',
  '5s': '2 to 5 seconds',
  '15s': '5 to 15 seconds',
  '1m': '15 to 60 seconds',
  longer: 'Over a minute',
};
/** How much of the time at the start was left. */
export const LEFT: Record<string, string> = {
  more: 'More than half',
  half: 'A quarter to half',
  quarter: 'A tenth to a quarter',
  tenth: 'Less than a tenth',
};
/** Puzzles that train against each reason. */
const CURES: Record<string, string[]> = {
  allowedMate: ['defensiveMove', 'exposedKing', 'backRankMate'],
  missedMate: ['mateIn1', 'mateIn2', 'mateIn3'],
  lostPiece: ['hangingPiece', 'trappedPiece', 'fork'],
  missedCapture: ['hangingPiece', 'discoveredAttack', 'capturingDefender'],
};

/** Fewer than this say nothing about you. */
const ENOUGH = { moves: 40, mistakes: 3, games: 3 };

/** One thing to get better at. */
export interface Spot {
  title: string;
  about: string;
  /** Puzzles that help. Without them, it is about an opening. */
  themes?: string[];
}

/** What costs you most, from the reviews of your games. */
export function weakSpots({ phases, reasons, openings }: Patterns): Spot[] {
  const share = ({ slips, of }: Rate) => slips / of;
  const worst = (rates: Rate[], least: number) =>
    rates
      .filter(({ slips, of }) => slips > 0 && of >= least)
      .reduce<Rate | undefined>(
        (worst, rate) => (worst && share(worst) >= share(rate) ? worst : rate),
        undefined,
      );

  const spots: Spot[] = [];
  const reason = worst(
    reasons.filter(({ name, slips }) => CURES[name] && slips >= ENOUGH.mistakes),
    1,
  );
  if (reason) {
    const about = t('{share} of your mistakes', { share: `${Math.round(share(reason) * 100)}%` });
    spots.push({ title: t(REASONS[reason.name]!), about, themes: CURES[reason.name] });
  }
  const phase = worst(phases, ENOUGH.moves);
  if (phase && PHASES[phase.name]) {
    const about = t('Your weakest part: {n} mistakes in 100 moves', {
      n: Math.round(share(phase) * 100),
    });
    spots.push({ title: t(PHASES[phase.name]!), about, themes: [phase.name] });
  }
  const opening = worst(openings, ENOUGH.games);
  if (opening) {
    const about = t('As {side}, {count} mistakes per game', {
      side: t(opening.you === 'black' ? 'Black' : 'White'),
      count: share(opening).toFixed(1),
    });
    spots.push({ title: opening.name, about });
  }
  return spots;
}
