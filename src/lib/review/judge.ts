import type { Color, Eval, MoveNode, Score } from '../api';
import { whiteShare } from '../engine/score';
import { moveNumber } from '../moves/notation';

/** How many points of winning chances a move must give away to get a label. */
export const LIMITS = { inaccuracy: 5, mistake: 10, blunder: 15 };

export type Label = 'best' | 'good' | keyof typeof LIMITS;

export const LABELS: Record<Label, { name: string; symbol: string }> = {
  best: { name: 'Best move', symbol: '' },
  good: { name: 'Good move', symbol: '' },
  inaccuracy: { name: 'Inaccuracy', symbol: '?!' },
  mistake: { name: 'Mistake', symbol: '?' },
  blunder: { name: 'Blunder', symbol: '??' },
};

/** Everything a label is based on, so people can check it. */
export interface Verdict {
  label: Label;
  /** Winning chances of the side that moved, in percent. */
  before: number;
  after: number;
  drop: number;
  /** What the engine wanted, if it said. */
  best: string | undefined;
  /** The lower of the two searches. */
  depth: number;
}

export interface Reviewed {
  node: MoveNode;
  color: Color;
  /** White's winning chances after the move, in percent. */
  white: number;
  verdict: Verdict | undefined;
}

export interface Report {
  moves: Reviewed[];
  accuracy: Record<Color, number | undefined>;
  counts: Record<Color, Record<Label, number>>;
  /** The moves that changed the game most, in the order they were played. */
  moments: Reviewed[];
}

export type EvalOf = (node: MoveNode) => Eval | undefined;

const MOMENTS = 5;

const isMate = (node: MoveNode) => node.san.endsWith('#');

/** Winning chances in percent, from one side. */
export function chances(score: Score, color: Color): number {
  const white = whiteShare(score) * 100;
  return color === 'white' ? white : 100 - white;
}

export const isBad = (label: Label): label is keyof typeof LIMITS => label in LIMITS;

/** Bad enough to be worth another try. */
export const isBlunt = (label: Label) => label === 'mistake' || label === 'blunder';

export function labelFor(drop: number): Label {
  if (drop >= LIMITS.blunder) return 'blunder';
  if (drop >= LIMITS.mistake) return 'mistake';
  return drop >= LIMITS.inaccuracy ? 'inaccuracy' : 'good';
}

/** Compares what the engine said before and after a move. */
export function judge(node: MoveNode, before?: Eval, after?: Eval): Verdict | undefined {
  if (!before || (!after && !isMate(node))) return undefined;
  const { color } = moveNumber(node.fen);
  const had = chances(before.score, color);
  // After checkmate there is nothing left to search.
  const has = isMate(node) ? 100 : chances(after!.score, color);
  const isBest = isMate(node) || before.moves[0] === node.uci;
  // The two searches never agree exactly. The best move gives nothing away.
  const drop = isBest ? 0 : Math.max(0, had - has);
  return {
    label: isBest ? 'best' : labelFor(drop),
    before: had,
    after: has,
    drop,
    best: before.san[0],
    depth: isMate(node) ? before.depth : Math.min(before.depth, after!.depth),
  };
}

/** `line` starts with the start position. Stops where a score is missing. */
export function buildReport(line: MoveNode[], evalOf: EvalOf): Report {
  const [start, ...played] = line;
  const first = start && evalOf(start);
  const report: Report = {
    moves: [],
    accuracy: { white: undefined, black: undefined },
    counts: { white: noCounts(), black: noCounts() },
    moments: [],
  };
  if (!first) return report;
  let before: Eval | undefined = first;
  for (const node of played) {
    const after = evalOf(node);
    if (!after && !isMate(node)) break;
    const { color } = moveNumber(node.fen);
    const verdict = judge(node, before, after);
    const white = after ? chances(after.score, 'white') : color === 'white' ? 100 : 0;
    report.moves.push({ node, color, white, verdict });
    if (verdict) report.counts[color][verdict.label] += 1;
    before = after;
  }
  report.accuracy = accuracy(chances(first.score, 'white'), report.moves);
  report.moments = report.moves
    .filter(({ verdict }) => verdict && isBad(verdict.label))
    .sort((a, b) => b.verdict!.drop - a.verdict!.drop)
    .slice(0, MOMENTS)
    .sort((a, b) => report.moves.indexOf(a) - report.moves.indexOf(b));
  return report;
}

const noCounts = () => ({ best: 0, good: 0, inaccuracy: 0, mistake: 0, blunder: 0 });

/** From 0 to 100. The curve Lichess uses, so numbers can be compared. */
export function moveAccuracy(drop: number): number {
  const value = 103.1668100711649 * Math.exp(-0.04354415386753951 * drop) - 3.166924740191411 + 1;
  return Math.min(100, Math.max(0, value));
}

/**
 * Lichess's way to rate a game: moves in unsteady parts of the game count more, and one
 * terrible move weighs more than in a plain average.
 */
function accuracy(start: number, moves: Reviewed[]): Report['accuracy'] {
  const shares = [start, ...moves.map(({ white }) => white)];
  const size = Math.min(8, Math.max(2, Math.floor(moves.length / 10)));
  const weights = moves.map((_, index) => {
    const end = Math.max(size, index + 2);
    return Math.min(12, Math.max(0.5, deviation(shares.slice(end - size, end))));
  });
  const rate = (color: Color) => {
    const own = moves.flatMap(({ color: mover, verdict }, index) =>
      mover === color && verdict
        ? [{ value: moveAccuracy(verdict.drop), weight: weights[index]! }]
        : [],
    );
    if (!own.length) return undefined;
    const total = own.reduce((sum, { weight }) => sum + weight, 0);
    const weighted = own.reduce((sum, { value, weight }) => sum + value * weight, 0) / total;
    const harmonic = own.length / own.reduce((sum, { value }) => sum + 1 / Math.max(1, value), 0);
    return (weighted + harmonic) / 2;
  };
  return { white: rate('white'), black: rate('black') };
}

function deviation(values: number[]): number {
  const mean = values.reduce((sum, value) => sum + value, 0) / values.length;
  return Math.sqrt(values.reduce((sum, value) => sum + (value - mean) ** 2, 0) / values.length);
}
