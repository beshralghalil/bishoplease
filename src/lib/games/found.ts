import type { Color, FoundGame, SavedGame } from '../api';
import { locale, t } from '../language/language.svelte';

/** `Won`, `Lost` or `Draw` for your own games, otherwise the score. */
export function outcomeOf(result: string, you: Color | null): string {
  if (result === '1/2-1/2') return 'Draw';
  if (!you || !/^(1-0|0-1)$/.test(result)) return result === '*' ? '' : result;
  return (result === '1-0') === (you === 'white') ? 'Won' : 'Lost';
}

/** Saved games call you `You` in every language, so they can be moved to another computer. */
/** Saved games have English names for those who have none. */
export const showName = (name: string) =>
  name === 'You' || name === 'Your opponent' ? t(name) : name;

/** Old games often know only the year. */
export function showDay(played: string): string {
  if (!/^\d{4}-\d\d-\d\d/.test(played)) return played;
  const day = new Date(played.length > 10 ? `${played.replace(' ', 'T')}Z` : `${played}T12:00`);
  return Number.isNaN(day.getTime())
    ? played
    : day.toLocaleDateString(locale(), { dateStyle: 'medium' });
}

const player = (name: string, rating: number | null, title: string | null) =>
  `${title ? `${title} ` : ''}${showName(name)}${rating ? ` (${rating})` : ''}`;

export const titleOf = (game: FoundGame) =>
  `${player(game.white, game.whiteElo, game.whiteTitle)} – ${player(game.black, game.blackElo, game.blackTitle)}`;

/** Every word is somewhere in the name or the players. */
export function matchesGame({ name, white, black, date }: SavedGame, text: string): boolean {
  const all = `${name} ${white} ${black} ${date}`.toLowerCase();
  return text
    .toLowerCase()
    .split(/\s+/)
    .every((word) => all.includes(word));
}

export interface Trend {
  source: number;
  speed: string;
  /** After each game, the oldest first. */
  ratings: number[];
}

/** Your rating at every speed you play, the most played first. `games`: the newest first. */
export function ratingTrends(games: FoundGame[]): Trend[] {
  const trends = new Map<string, Trend>();
  for (const { source, speed, you, whiteElo, blackElo } of games.toReversed()) {
    const rating = you === 'white' ? whiteElo : blackElo;
    if (!you || !speed || !rating) continue;
    const key = `${source} ${speed}`;
    const trend = trends.get(key) ?? { source, speed, ratings: [] };
    trends.set(key, trend);
    trend.ratings.push(rating);
  }
  return [...trends.values()]
    .filter(({ ratings }) => ratings.length > 1)
    .sort((a, b) => b.ratings.length - a.ratings.length);
}
