import type {
  Color,
  Eval,
  GameReview,
  Mistake,
  MoveNode,
  Phase,
  Played,
  Reason,
  Slip,
} from '../api';
import { moveNumber, readPieces, turnOf } from '../moves/notation';
import { buildReport, isBlunt, type EvalOf } from '../review/judge';

const OPENING_MOVES = 10;
/** Queens, rooks, bishops and knights of both sides. */
const ENDGAME_PIECES = 6;

export function phaseOf(fen: string): Phase {
  const pieces = readPieces(fen).filter(({ letter }) => /[qrbn]/i.test(letter));
  if (pieces.length <= ENDGAME_PIECES) return 'endgame';
  return Number(fen.split(' ')[5]) <= OPENING_MOVES ? 'opening' : 'middlegame';
}

const matesFor = ({ score }: Eval, color: Color) =>
  score.kind === 'mate' && score.value > 0 === (color === 'white');

/** What kind of mistake a move was. `after` is what the engine says once it is played. */
export function reasonOf(move: MoveNode, before: Eval, after: Eval): Reason {
  const { color } = moveNumber(move.fen);
  const other = color === 'white' ? 'black' : 'white';
  if (matesFor(after, other) && !matesFor(before, other)) return 'allowedMate';
  if (matesFor(before, color) && !matesFor(after, color)) return 'missedMate';
  const target = after.moves[0]?.slice(2, 4);
  const taken = readPieces(move.fen).find(
    ({ file, row }) => `${'abcdefgh'[file]}${8 - row}` === target,
  );
  if (after.san[0]?.includes('x') && taken && !/p/i.test(taken.letter)) return 'lostPiece';
  if (before.san[0]?.includes('x') && !move.san.includes('x')) return 'missedCapture';
  return 'other';
}

/** What to keep from a game after the engine has seen every move. */
export function reviewOf(
  line: MoveNode[],
  evalOf: EvalOf,
  you: Color,
  title: string,
  game: number,
) {
  const report = buildReport(line, evalOf);
  const review: GameReview = {
    accuracy: report.accuracy[you],
    opening: 0,
    middlegame: 0,
    endgame: 0,
    slips: [],
  };
  const mistakes: Mistake[] = [];
  for (const [index, { node, color, verdict }] of report.moves.entries()) {
    if (color !== you) continue;
    const from = line[index]!;
    const phase = phaseOf(from.fen);
    review[phase] += 1;
    const [before, after] = [evalOf(from), evalOf(node)];
    const [best, bestSan] = [before?.moves[0], before?.san[0]];
    if (!verdict || !isBlunt(verdict.label) || !before || !after || !best || !bestSan) continue;
    const { fen } = from;
    const slip: Slip = { fen, san: node.san, best: bestSan, phase, reason: 'other' };
    slip.reason = reasonOf(node, before, after);
    review.slips.push(slip);
    const { score, depth, others } = before;
    mistakes.push({ fen, san: node.san, best, score, depth, others, game, title });
  }
  return { review, mistakes };
}

/** A position that belongs to no open game, for the board and the judge. */
export function looseNode(played: Played, id: number): MoveNode {
  const parent = id ? id - 1 : null;
  const empty = { children: [], name: '', clock: null, eval: null, twin: null };
  return { ...played, id, parent, ...empty, comment: '', symbols: [], shapes: [] };
}

export const isYourTurn = (fen: string, side: Color) => turnOf(fen) === side;

/** Takes apart what Rust calls a game: `Ann vs Bob, 2026-12-24`. */
export function readTitle(title: string) {
  const [, players = title, played = ''] = /^(.*), ([\d-]*)$/.exec(title) ?? [];
  const [white = '', ...black] = players.split(' vs ');
  return { white, black: black.join(' vs '), played };
}
