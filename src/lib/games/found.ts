import type { Color, FoundGame } from '../api';

/** `Won`, `Lost` or `Draw` for your own games, otherwise the score. */
export function outcomeOf(result: string, you: Color | null): string {
  if (result === '1/2-1/2') return 'Draw';
  if (!you || !/^(1-0|0-1)$/.test(result)) return result === '*' ? '' : result;
  return (result === '1-0') === (you === 'white') ? 'Won' : 'Lost';
}

const DAY = new Intl.DateTimeFormat(undefined, { dateStyle: 'medium' });

/** Old games often know only the year. */
export function showDay(played: string): string {
  if (!/^\d{4}-\d\d-\d\d/.test(played)) return played;
  const day = new Date(played.length > 10 ? `${played.replace(' ', 'T')}Z` : `${played}T12:00`);
  return Number.isNaN(day.getTime()) ? played : DAY.format(day);
}

export const withRating = (name: string, rating: number | null) =>
  rating ? `${name} (${rating})` : name;

export const titleOf = ({ white, black, whiteElo, blackElo }: FoundGame) =>
  `${withRating(white, whiteElo)} – ${withRating(black, blackElo)}`;
