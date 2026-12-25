import type { Color } from '../api';
import { readPieces } from '../moves/notation';

const START: Record<string, number> = { q: 1, r: 2, b: 2, n: 2, p: 8 };
const VALUE: Record<string, number> = { q: 9, r: 5, b: 3, n: 3, p: 1 };

/** What a side has captured, and how many points it is ahead. */
export function captured(fen: string, side: Color): { pieces: string[]; lead: number } {
  const count = { white: {} as Record<string, number>, black: {} as Record<string, number> };
  for (const { letter } of readPieces(fen)) {
    const owner = letter < 'a' ? count.white : count.black;
    owner[letter.toLowerCase()] = (owner[letter.toLowerCase()] ?? 0) + 1;
  }
  const enemy = side === 'white' ? 'black' : 'white';
  const missing = (piece: string) => (START[piece] ?? 0) - (count[enemy][piece] ?? 0);
  // Extra pieces are promoted pawns, so those pawns were not captured.
  const promoted = ['q', 'r', 'b', 'n'].reduce((sum, p) => sum + Math.max(0, -missing(p)), 0);
  const pieces = Object.keys(START).flatMap((piece) => {
    const taken = missing(piece) - (piece === 'p' ? promoted : 0);
    return Array<string>(Math.max(0, taken)).fill(piece);
  });
  const points = (color: Color) =>
    Object.entries(count[color]).reduce((sum, [p, n]) => sum + (VALUE[p] ?? 0) * n, 0);
  return { pieces, lead: Math.max(0, points(side) - points(enemy)) };
}
