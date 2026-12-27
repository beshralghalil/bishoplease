import type { Color, Eval, MoveNode, Played, Score } from '../api';
import { whiteShare } from '../engine/score';
import { moveNumber } from '../moves/notation';

/** How many points of winning chances a move must give away to get a label. */
export const LIMITS = { good: 2, inaccuracy: 5, mistake: 10, blunder: 15 };
/** The best move is a great one if the next best gives this much away. */
const GREAT = 18;
/** Nobody needs a great move in a position that is this good without it. */
const EASY = 75;
/** A sacrifice in a position that is this good without it is only for show. */
const WON = 90;

/** From the best to the worst. */
export const LABELS = {
  brilliant: { name: 'Brilliant', symbol: '!!' },
  great: { name: 'Great', symbol: '!' },
  best: { name: 'Best', symbol: '' },
  excellent: { name: 'Excellent', symbol: '' },
  good: { name: 'Good', symbol: '' },
  book: { name: 'Book', symbol: '' },
  inaccuracy: { name: 'Inaccuracy', symbol: '?!' },
  mistake: { name: 'Mistake', symbol: '?' },
  miss: { name: 'Miss', symbol: '?' },
  blunder: { name: 'Blunder', symbol: '??' },
};
export type Label = keyof typeof LABELS;
/** Goes on after the move. */
export const SENTENCES: Record<Label, string> = {
  brilliant: 'is brilliant, a sacrifice that works',
  great: 'is great, the only good move here',
  best: 'is the best move',
  excellent: 'is excellent',
  good: 'is good',
  book: 'is a book move',
  inaccuracy: 'is an inaccuracy',
  mistake: 'is a mistake',
  miss: 'lets their mistake go unpunished',
  blunder: 'is a blunder',
};
export const ALL_LABELS = Object.keys(LABELS) as Label[];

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

/** What happened just before a move. */
export interface Earlier {
  node: MoveNode;
  /** Of the position before that move. */
  eval: Eval | undefined;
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
  /** The moves worth a look, in the order they were played. */
  moments: Reviewed[];
}

export type EvalOf = (node: MoveNode) => Eval | undefined;

const isMate = (node: MoveNode) => node.san.endsWith('#');

/** Winning chances in percent, from one side. */
export function chances(score: Score, color: Color): number {
  const white = whiteShare(score) * 100;
  return color === 'white' ? white : 100 - white;
}

/** Bad enough to be worth another try. */
export const isBlunt = (label: Label) =>
  label === 'mistake' || label === 'miss' || label === 'blunder';

export const isBad = (label: Label) => label === 'inaccuracy' || isBlunt(label);

export const isKey = (label: Label) => label === 'brilliant' || label === 'great' || isBlunt(label);

export function labelFor(drop: number): Label {
  if (drop >= LIMITS.blunder) return 'blunder';
  if (drop >= LIMITS.mistake) return 'mistake';
  if (drop >= LIMITS.inaccuracy) return 'inaccuracy';
  return drop >= LIMITS.good ? 'good' : 'excellent';
}

/** Compares what the engine said before and after a move. */
export function judge(
  node: MoveNode,
  before?: Eval,
  after?: Eval,
  earlier?: Earlier,
): Verdict | undefined {
  if (!before || (!after && !isMate(node))) return undefined;
  const { color } = moveNumber(node.fen);
  const had = chances(before.score, color);
  // After checkmate there is nothing left to search.
  const has = isMate(node) ? 100 : chances(after!.score, color);
  const isBest = isMate(node) || before.moves[0] === node.uci;
  // The two searches never agree exactly. The best move gives nothing away.
  const drop = isBest ? 0 : Math.max(0, had - has);

  const pick = (): Label => {
    const plain = isBest ? 'best' : labelFor(drop);
    const second = before.second ? chances(before.second, color) : undefined;
    if (isBlunt(plain)) {
      const gift = earlier?.eval ? had - chances(earlier.eval.score, color) : 0;
      // They gave something away, and this gave it back but no more.
      return gift >= LIMITS.mistake && has >= had - gift - LIMITS.good ? 'miss' : plain;
    }
    if (plain === 'inaccuracy') return plain;
    if (node.opening != null) return 'book';
    if (isMate(node)) return plain;
    const lead = isBest && second !== undefined ? had - second : 0;
    // A sacrifice is only brilliant if nothing quiet was about as good.
    if (node.sacrifice && lead >= LIMITS.inaccuracy && has >= 50 && second! < WON) {
      return 'brilliant';
    }
    const square = node.uci.slice(2, 4);
    const takesBack = earlier?.node.san.includes('x') && earlier.node.uci.slice(2, 4) === square;
    const isOnlyMove = lead >= GREAT && second! < EASY;
    return isOnlyMove && !takesBack ? 'great' : plain;
  };
  return {
    label: pick(),
    before: had,
    after: has,
    drop,
    best: before.san[0],
    depth: isMate(node) ? before.depth : Math.min(before.depth, after!.depth),
  };
}

/**
 * What a move gives away, as far as the best moves tell. `atLeast`: it is not one of them, so it
 * is no better than the last. Nothing if only the engine can say.
 */
export function knownDrop(
  { fen, san, uci }: Played,
  before: Eval,
): { drop: number; atLeast: boolean } | undefined {
  if (san.endsWith('#') || uci === before.moves[0]) return { drop: 0, atLeast: false };
  const { color } = moveNumber(fen);
  const known = before.others.find((other) => other.uci === uci);
  const limit = known ?? before.others.at(-1);
  if (!limit) return undefined;
  const drop = Math.max(0, chances(before.score, color) - chances(limit.score, color));
  return known || drop >= LIMITS.inaccuracy ? { drop, atLeast: !known } : undefined;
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
  let earlier: Earlier | undefined;
  for (const node of played) {
    const after = evalOf(node);
    if (!after && !isMate(node)) break;
    const { color } = moveNumber(node.fen);
    const verdict = judge(node, before, after, earlier);
    const white = after ? chances(after.score, 'white') : color === 'white' ? 100 : 0;
    report.moves.push({ node, color, white, verdict });
    if (verdict) report.counts[color][verdict.label] += 1;
    earlier = { node, eval: before };
    before = after;
  }
  report.accuracy = accuracy(chances(first.score, 'white'), report.moves);
  report.moments = report.moves.filter(({ verdict }) => verdict && isKey(verdict.label));
  return report;
}

const noCounts = () =>
  Object.fromEntries(ALL_LABELS.map((label) => [label, 0])) as Record<Label, number>;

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
