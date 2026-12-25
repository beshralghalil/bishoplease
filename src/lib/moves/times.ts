import type { Color, MoveNode } from '../api';
import { moveNumber } from './notation';

/** Milliseconds spent on each move, by its id. `control` is like `600+5`, as in PGN. */
export function timesSpent(line: MoveNode[], control = ''): Map<number, number> {
  const [, base, , increment] = /^(\d+)(\+(\d+))?$/.exec(control) ?? [];
  const start = base === undefined ? undefined : Number(base) * 1000;
  const left: Record<Color, number | undefined> = { white: start, black: start };
  const spent = new Map<number, number>();
  for (const { id, fen, clock } of line) {
    const { color } = moveNumber(fen);
    const before = left[color];
    left[color] = clock ?? undefined;
    if (clock === null || before === undefined) continue;
    // Some sites round, so the very first moves can come out below zero.
    spent.set(id, Math.max(0, before + Number(increment ?? 0) * 1000 - clock));
  }
  return spent;
}

/** `1.7s`, `23s` or `2:05`. */
export function showSpent(milliseconds: number): string {
  const seconds = milliseconds / 1000;
  if (seconds < 9.95) return `${seconds.toFixed(1)}s`;
  if (seconds < 59.5) return `${Math.round(seconds)}s`;
  const whole = Math.round(seconds);
  return `${Math.floor(whole / 60)}:${String(whole % 60).padStart(2, '0')}`;
}
