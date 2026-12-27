import type { Color, Eval, Guess } from '../api';
import { positionKey, turnOf } from '../moves/notation';

/** Rarer replies are left out, but there is always one. */
const MIN_SHARE = 0.1;
const MAX_REPLIES = 3;
/** So one forced line does not use up all the moves. */
const MAX_LENGTH = 12;

export interface Sources {
  judge: (fen: string) => Promise<Eval | null>;
  /** What people play, the likeliest first. */
  guess: (fen: string) => Promise<Guess[]>;
  /** The position after a move. */
  play: (fen: string, uci: string) => Promise<string>;
}

/**
 * Finds the best moves for one side and what people reply. The positions people reach most often
 * go first. Returns every new move with the ones that lead to it, as UCI.
 */
export async function grow(
  start: string,
  side: Color,
  size: number,
  { judge, guess, play }: Sources,
  onFound: (count: number) => void,
): Promise<string[][]> {
  const lines: string[][] = [];
  const first = (await judge(start))?.moves[0];
  if (!first) return lines;
  const seen = new Set([positionKey(start)]);
  const open = [{ fen: start, line: [] as string[], best: first, reach: 1 }];
  while (lines.length < size) {
    const at = open.sort((a, b) => b.reach - a.reach).shift();
    if (!at) break;
    const isYours = turnOf(at.fen) === side;
    const replies = isYours ? [{ uci: at.best, share: 1 }] : likely(await guess(at.fen));
    for (const { uci, share } of replies.slice(0, size - lines.length)) {
      const fen = await play(at.fen, uci);
      const line = [...at.line, uci];
      // Also gives the move its score on the map. Nothing to go on with once the game is over.
      const best = (await judge(fen))?.moves[0];
      lines.push(line);
      onFound(lines.length);
      if (!best || line.length >= MAX_LENGTH || seen.has(positionKey(fen))) continue;
      seen.add(positionKey(fen));
      open.push({ fen, line, best, reach: at.reach * share });
    }
  }
  return lines;
}

const likely = (guesses: Guess[]) =>
  guesses.slice(0, MAX_REPLIES).filter(({ share }, index) => !index || share >= MIN_SHARE);
