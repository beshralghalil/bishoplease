import type { Color } from '../api';
import { readPieces, turnOf } from '../moves/notation';

/** A position while it is set up. It may be impossible. */
export interface Setup {
  /** Where the pieces stand, as in FEN. */
  placement: string;
  turn: Color;
  /** As in FEN, also those the pieces do not allow. */
  rights: string;
}

export const START: Setup = {
  placement: 'rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR',
  turn: 'white',
  rights: 'KQkq',
};
export const EMPTY = '8/8/8/8/8/8/8/8';

export const RIGHTS = [
  { right: 'K', label: 'White O-O' },
  { right: 'Q', label: 'White O-O-O' },
  { right: 'k', label: 'Black O-O' },
  { right: 'q', label: 'Black O-O-O' },
];

/** Castling needs king and rook where they started. */
export function possibleRights(placement: string): string[] {
  const pieces = readPieces(placement);
  const has = (letter: string, file: number, row: number) =>
    pieces.some((piece) => piece.letter === letter && piece.file === file && piece.row === row);
  return RIGHTS.map(({ right }) => right).filter((right) => {
    const isWhite = right < 'a';
    const row = isWhite ? 7 : 0;
    const rookFile = right.toUpperCase() === 'K' ? 7 : 0;
    return has(isWhite ? 'K' : 'k', 4, row) && has(isWhite ? 'R' : 'r', rookFile, row);
  });
}

export function toFen({ placement, turn, rights }: Setup): string {
  const possible = possibleRights(placement).filter((right) => rights.includes(right));
  return `${placement} ${turn.charAt(0)} ${possible.join('') || '-'} - 0 1`;
}

/** Nothing if the text is no FEN. Missing parts are fine. */
export function fromFen(text: string): Setup | undefined {
  const [placement = '', , rights = '-'] = text.trim().split(/\s+/);
  const ranks = placement.split('/');
  const isFull = (rank: string) =>
    /^[KQRBNPkqrbnp1-8]+$/.test(rank) &&
    [...rank].reduce((sum, letter) => sum + (Number(letter) || 1), 0) === 8;
  if (ranks.length !== 8 || !ranks.every(isFull)) return undefined;
  return { placement, turn: turnOf(text.trim()), rights };
}
