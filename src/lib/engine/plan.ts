import type { Shape } from '../api';

/** Later moves of a line are guesses. */
const MOVES = 4;
const COLORS = ['green', 'yellow', 'blue', 'red'];

/** Where one side wants its pieces: its moves in a line. Each piece has its own colour. */
export function planOf(line: string[]): Shape[] {
  const colors = new Map<string, string>();
  let used = 0;
  return line
    .filter((_, ply) => ply % 2 === 0)
    .slice(0, MOVES)
    .map((uci) => {
      const [from, to] = [uci.slice(0, 2), uci.slice(2, 4)];
      const color = colors.get(from) ?? COLORS[used++]!;
      colors.delete(from);
      colors.set(to, color);
      return { color, from, to };
    });
}
