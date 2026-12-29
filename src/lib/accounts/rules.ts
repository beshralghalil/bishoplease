import type { Rules, Source, Speed } from '../api';
import { showList, t } from '../language/language.svelte';

export const SPEEDS: Record<Speed, string> = {
  bullet: 'Bullet',
  blitz: 'Blitz',
  rapid: 'Rapid',
  classical: 'Classical',
  correspondence: 'Daily',
};

/** Sites and databases may have speeds of their own. */
export const nameSpeed = (speed: string) => t(SPEEDS[speed as Speed] ?? speed);

export const NO_RULES: Rules = {
  keep: null,
  speeds: [],
  ratedOnly: false,
  every: null,
  skipReviews: false,
};

/** Whether it is time to look for new games. All times are in seconds since 1970. */
export function isDue(
  { synced, rules }: Pick<Source, 'synced' | 'rules'>,
  general: NonNullable<Rules['every']>,
  now: number,
  /** The last time it was read, even if that failed. */
  tried = 0,
  isStart = false,
): boolean {
  const every = rules.every ?? general;
  if (every === 'never') return false;
  // `start` is no number, so later it is never due.
  return isStart || now - Math.max(synced ?? 0, tried) >= Number(every) * 60;
}

/** `The newest 300 games, blitz and rapid, rated`. Empty without rules. */
export function describeRules({ keep, speeds, ratedOnly }: Rules): string {
  const parts = [
    keep?.kind === 'all' && t('All games'),
    keep?.kind === 'newest' && t('The newest {n} games', { n: keep.value }),
    keep?.kind === 'since' && t('Since {day}', { day: keep.value }),
    speeds.length > 0 && showList(speeds.map((speed) => t(SPEEDS[speed]).toLowerCase())),
    ratedOnly && t('rated'),
  ].filter((part) => typeof part === 'string');
  const text = parts.join(', ');
  return text.charAt(0).toUpperCase() + text.slice(1);
}
