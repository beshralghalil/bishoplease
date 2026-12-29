import { t } from '../language/language.svelte';
export interface Question {
  text: string;
  answer: boolean;
  /** What is true, for when you were wrong. */
  fact: string;
}

const PIECES = ['knight', 'bishop', 'rook', 'queen'] as const;
type Piece = (typeof PIECES)[number];

export const SQUARES = [...'87654321'].flatMap((rank) =>
  [...'abcdefgh'].map((file) => file + rank),
);

const fileOf = (square: string) => 'abcdefgh'.indexOf(square.charAt(0));
const rankOf = (square: string) => Number(square.charAt(1));

/** a1 is dark. */
export const isLight = (square: string) => (fileOf(square) + rankOf(square)) % 2 === 0;

/** In one move on an empty board. */
export function canReach(piece: Piece, from: string, to: string): boolean {
  const files = Math.abs(fileOf(from) - fileOf(to));
  const ranks = Math.abs(rankOf(from) - rankOf(to));
  if (!files && !ranks) return false;
  const isStraight = !files || !ranks;
  const isDiagonal = files === ranks;
  if (piece === 'knight') return files * ranks === 2;
  if (piece === 'bishop') return isDiagonal;
  return piece === 'rook' ? isStraight : isStraight || isDiagonal;
}

type Random = () => number;
const pick = <T>(list: readonly T[], random: Random): T =>
  list[Math.floor(random() * list.length)]!;

export const anySquare = (random: Random, not?: string) =>
  pick(
    SQUARES.filter((square) => square !== not),
    random,
  );

/** Yes and no are equally likely. */
export function ask(random: Random = Math.random): Question {
  const from = anySquare(random);
  if (random() < 0.4) {
    const [asked, real] = [random() < 0.5, isLight(from)];
    return {
      text: t(asked ? 'Is {square} a light square?' : 'Is {square} a dark square?', {
        square: from,
      }),
      answer: asked === real,
      fact: t(real ? '{square} is light.' : '{square} is dark.', { square: from }),
    };
  }
  const piece = pick(PIECES, random);
  const answer = random() < 0.5;
  const to = pick(
    SQUARES.filter((square) => square !== from && canReach(piece, from, square) === answer),
    random,
  );
  return {
    text: t('Can a {piece} go from {from} to {to}?', { piece: t(piece), from, to }),
    answer,
    fact: t(
      answer
        ? 'A {piece} gets from {from} to {to}.'
        : 'A {piece} does not get from {from} to {to}.',
      { piece: t(piece), from, to },
    ),
  };
}
