import type { Color, Gain, Loot, Score, Target } from '../api';

export interface Facts {
  color: Color;
  isBad: boolean;
  /** The move before this one took something, so a gain may only be taking back. */
  isAnswer: boolean;
  before: Score;
  after: Score;
  /** What the game goes on to win after the move, and after the best move. */
  done: Gain | null;
  best: Gain | null;
  /** The best move, if another one was played. */
  bestSan: string | undefined;
}

const NAMES: Record<Color, string> = { white: 'White', black: 'Black' };

/** The moves until this side mates. */
const mateFor = ({ kind, value }: Score, color: Color) =>
  kind === 'mate' && value > 0 === (color === 'white') ? Math.abs(value) : undefined;

function nameLoot(loot: Loot): string {
  switch (loot.kind) {
    case 'pawns':
      return loot.count === 1 ? 'a pawn' : `${loot.count} pawns`;
    case 'piece':
      return `a ${loot.role}`;
    case 'exchange':
      return 'a rook for a minor piece';
    case 'promotion':
      return 'a new queen';
    case 'material':
      return 'material';
  }
}

const nameTarget = ({ role, square }: Target) =>
  role === 'king' ? 'the king' : `the ${role} on ${square}`;

/** The move that wins something, and how. */
function explainGain({ san, loot, trick }: Gain, winner: Color, show: (san: string) => string) {
  const [move, gets] = [show(san), loot.kind === 'promotion' ? 'gets' : 'wins'];
  const prize = `${gets} ${nameLoot(loot)}`;
  switch (trick?.kind) {
    case 'fork': {
      const names = trick.targets.map(nameTarget);
      return `${move} attacks ${names.slice(0, -1).join(', ')} and ${names.at(-1)}, and ${prize}.`;
    }
    case 'pin':
      return `${move} pins ${nameTarget(trick.target)} to the ${trick.behind}, and ${prize}.`;
    case 'loose':
      return `Nothing protects ${nameTarget(trick.target)}. ${move} ${prize}.`;
    default:
      return `After ${move}, ${NAMES[winner]} ${prize}.`;
  }
}

const isSame = (one: Gain | null, other: Gain | null) =>
  one?.yours === other?.yours && JSON.stringify(one?.loot) === JSON.stringify(other?.loot);

/** Why a move is good or bad, in at most two sentences. Nothing if the lines do not prove it. */
export function reasonsFor(facts: Facts, show: (san: string) => string): string[] {
  const { color, before, after, done, best, bestSan } = facts;
  const other = color === 'white' ? 'black' : 'white';
  const mate = mateFor(after, color);
  if (!facts.isBad) {
    if (mate) return [`${NAMES[color]} mates in ${mate}.`];
    // A pawn for lost time, as in a gambit, is no reason to call a move good.
    const isAhead = after.kind === 'centipawns' && after.value * (color === 'white' ? 1 : -1) >= 50;
    return done?.yours && isAhead && !facts.isAnswer ? [explainGain(done, color, show)] : [];
  }

  const reasons = [];
  const threat = mateFor(after, other);
  if (threat) {
    if (!mateFor(before, other)) reasons.push(`Now ${NAMES[other]} mates in ${threat}.`);
  } else if (done && !done.yours && !isSame(done, best)) {
    reasons.push(explainGain(done, other, show));
  }

  const missed = mateFor(before, color);
  if (missed && !mate && bestSan) {
    reasons.push(`${show(bestSan)} mates in ${missed}.`);
  } else if (best?.yours && bestSan && !isSame(done, best)) {
    reasons.push(
      facts.isAnswer
        ? `${show(bestSan)} wins back ${nameLoot(best.loot)}.`
        : explainGain(best, color, show),
    );
  }
  return reasons;
}
