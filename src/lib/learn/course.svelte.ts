import type { Color, Opening } from '../api';
import { playSound } from '../board/sound';

/** Learning one opening: the line you follow and where you are in it. */
export class Course {
  readonly opening: Opening;
  /** The one that was searched for. */
  readonly variation: string | undefined;
  side = $state<Color>('white');
  line = $state.raw<string[]>([]);
  /** How many moves of the line are on the board. */
  at = $state(0);
  readonly moves = $derived(this.line.slice(0, this.at));

  constructor(opening: Opening, variation?: string) {
    this.opening = opening;
    this.variation = variation;
    this.side = opening.isBlack ? 'black' : 'white';
    this.show(opening.moves);
  }

  show(line: string[], at = line.length) {
    this.line = line;
    this.at = at;
  }

  /** Shows where a line leaves the start of the opening, so you can step through the rest. */
  follow(line: string[]) {
    this.show(line, Math.max(1, sharedStart(line, this.opening.moves)));
  }

  step(by: number) {
    const at = Math.min(this.line.length, Math.max(0, this.at + by));
    if (at > this.at) playSound(this.line[at - 1]!);
    this.at = at;
  }

  /** Stays on the line if the move is part of it. */
  play(san: string) {
    if (this.line[this.at] !== san) this.line = [...this.moves, san];
    this.step(1);
  }
}

/** How many moves two lines have in common. */
export function sharedStart(one: string[], other: string[]): number {
  const end = one.findIndex((san, index) => san !== other[index]);
  return end < 0 ? one.length : end;
}

/** What a line's name adds to the names of its opening and variation. */
export function shortName(name: string, opening: string, variation: string): string {
  let short = name;
  for (const known of [`${opening}: `, variation]) {
    if (short.startsWith(known)) short = short.slice(known.length).replace(/^, /, '');
  }
  return short === opening ? '' : short;
}
