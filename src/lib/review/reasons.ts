import type { Color, Gain, Loot, Score, Target } from '../api';
import { showList, t } from '../language/language.svelte';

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

const nameSide = (color: Color) => t(color === 'white' ? 'White' : 'Black');

/** The moves until this side mates. */
const mateFor = ({ kind, value }: Score, color: Color) =>
  kind === 'mate' && value > 0 === (color === 'white') ? Math.abs(value) : undefined;

function nameLoot(loot: Loot): string {
  switch (loot.kind) {
    case 'pawns':
      return t('{n} pawns', { n: loot.count });
    case 'piece':
      return t(A_PIECE[loot.role]!);
    case 'exchange':
      return t('a rook for a minor piece');
    case 'promotion':
      return t('a new queen');
    case 'material':
      return t('material');
  }
}

const A_PIECE: Record<string, string> = {
  pawn: 'a pawn',
  knight: 'a knight',
  bishop: 'a bishop',
  rook: 'a rook',
  queen: 'a queen',
  king: 'a king',
};
const TO_PIECE: Record<string, string> = {
  pawn: 'to the pawn',
  knight: 'to the knight',
  bishop: 'to the bishop',
  rook: 'to the rook',
  queen: 'to the queen',
  king: 'to the king',
};

const THE_PIECE: Record<string, string> = {
  pawn: 'the pawn on {square}',
  knight: 'the knight on {square}',
  bishop: 'the bishop on {square}',
  rook: 'the rook on {square}',
  queen: 'the queen on {square}',
  king: 'the king',
};

const nameTarget = ({ role, square }: Target) => t(THE_PIECE[role]!, { square });

/** The move that wins something, and how. Whole sentences, because languages order them freely. */
function explainGain({ san, loot, trick }: Gain, winner: Color, show: (san: string) => string) {
  const values = { move: show(san), loot: nameLoot(loot), side: nameSide(winner) };
  const isNew = loot.kind === 'promotion';
  switch (trick?.kind) {
    case 'fork': {
      const targets = showList(trick.targets.map(nameTarget));
      return t(
        isNew
          ? '{move} attacks {targets}, and gets {loot}.'
          : '{move} attacks {targets}, and wins {loot}.',
        { ...values, targets },
      );
    }
    case 'pin': {
      const pinned = {
        ...values,
        target: nameTarget(trick.target),
        wall: t(TO_PIECE[trick.behind]!),
      };
      return t(
        isNew
          ? '{move} pins {target} {wall}, and gets {loot}.'
          : '{move} pins {target} {wall}, and wins {loot}.',
        pinned,
      );
    }
    case 'loose':
      return t(
        isNew
          ? 'Nothing protects {target}. {move} gets {loot}.'
          : 'Nothing protects {target}. {move} wins {loot}.',
        { ...values, target: nameTarget(trick.target) },
      );
    default:
      return t(
        isNew ? 'After {move}, {side} gets {loot}.' : 'After {move}, {side} wins {loot}.',
        values,
      );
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
    if (mate) return [t('{side} mates in {n}.', { side: nameSide(color), n: mate })];
    // A pawn for lost time, as in a gambit, is no reason to call a move good.
    const isAhead = after.kind === 'centipawns' && after.value * (color === 'white' ? 1 : -1) >= 50;
    return done?.yours && isAhead && !facts.isAnswer ? [explainGain(done, color, show)] : [];
  }

  const reasons = [];
  const threat = mateFor(after, other);
  if (threat) {
    if (!mateFor(before, other))
      reasons.push(t('Now {side} mates in {n}.', { side: nameSide(other), n: threat }));
  } else if (done && !done.yours && !isSame(done, best)) {
    reasons.push(explainGain(done, other, show));
  }

  const missed = mateFor(before, color);
  if (missed && !mate && bestSan) {
    reasons.push(t('{move} mates in {n}.', { move: show(bestSan), n: missed }));
  } else if (best?.yours && bestSan && !isSame(done, best)) {
    reasons.push(
      facts.isAnswer
        ? t('{move} wins back {loot}.', { move: show(bestSan), loot: nameLoot(best.loot) })
        : explainGain(best, color, show),
    );
  }
  return reasons;
}
