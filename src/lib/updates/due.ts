const DAY = 86_400_000;

/** Whether to look for a new version. `every` is a setting: `never`, `start` or a number of days. */
export function isDue(every: string, last: number, now: number, isStart = false): boolean {
  if (every === 'never') return false;
  if (every === 'start') return isStart;
  return now - last >= Number(every) * DAY;
}
