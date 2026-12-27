import type { Rules, Source, Speed } from '../api';

export const SPEEDS: Record<Speed, string> = {
  bullet: 'Bullet',
  blitz: 'Blitz',
  rapid: 'Rapid',
  classical: 'Classical',
  correspondence: 'Daily',
};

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
    keep?.kind === 'all' && 'All games',
    keep?.kind === 'newest' && `The newest ${keep.value.toLocaleString('en')} games`,
    keep?.kind === 'since' && `Since ${keep.value}`,
    speeds.length > 0 &&
      new Intl.ListFormat('en').format(speeds.map((speed) => SPEEDS[speed].toLowerCase())),
    ratedOnly && 'rated',
  ].filter((part) => typeof part === 'string');
  const text = parts.join(', ');
  return text.charAt(0).toUpperCase() + text.slice(1);
}
