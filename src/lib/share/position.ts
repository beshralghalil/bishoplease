import type { MoveNode } from '../api';

const START = 'rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1';

export interface Placed {
  /** Such as `wK`. */
  piece: string;
  /** From the left and from the top, as White sees it. */
  file: number;
  row: number;
}

export function placed(fen: string): Placed[] {
  return fen
    .split(' ')[0]!
    .split('/')
    .flatMap((text, row) => {
      const found: Placed[] = [];
      let file = 0;
      for (const letter of text) {
        if (/\d/.test(letter)) {
          file += Number(letter);
          continue;
        }
        const role = letter.toUpperCase();
        found.push({ piece: `${letter === role ? 'w' : 'b'}${role}`, file, row });
        file += 1;
      }
      return found;
    });
}

/** `at` is how many moves of the line are played. */
export function lichessLink(start: string, line: Pick<MoveNode, 'san' | 'fen'>[], at: number) {
  const site = 'https://lichess.org/analysis';
  if (start !== START || !line.length) {
    const fen = at ? line[at - 1]!.fen : start;
    return `${site}/standard/${fen.replaceAll(' ', '_')}`;
  }
  const moves = line.map(({ san }) => san.replace(/[+#]/, '')).join('_');
  return `${site}/pgn/${encodeURIComponent(moves)}#${at}`;
}
