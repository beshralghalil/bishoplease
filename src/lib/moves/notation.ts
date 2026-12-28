import type { Color } from '../api';
import { t } from '../language/language.svelte';

const FIGURINES: Record<string, string> = { K: '♔', Q: '♕', R: '♖', B: '♗', N: '♘' };
const NAMES: Record<string, string> = {
  K: 'king',
  Q: 'queen',
  R: 'rook',
  B: 'bishop',
  N: 'knight',
  P: 'pawn',
};
const SYMBOLS: Record<number, string> = {
  1: '!',
  2: '?',
  3: '!!',
  4: '??',
  5: '!?',
  6: '?!',
  7: '□',
  10: '=',
  13: '∞',
  14: '⩲',
  15: '⩱',
  16: '±',
  17: '∓',
  18: '+−',
  19: '−+',
};

/** Symbols people can add. Only one of each group makes sense at a time. */
export const MOVE_SYMBOLS = [
  { code: 3, label: 'Brilliant' },
  { code: 1, label: 'Good' },
  { code: 5, label: 'Interesting' },
  { code: 6, label: 'Doubtful' },
  { code: 2, label: 'Mistake' },
  { code: 4, label: 'Blunder' },
];
export const POSITION_SYMBOLS = [
  { code: 18, label: 'White is winning' },
  { code: 16, label: 'White is better' },
  { code: 14, label: 'White is slightly better' },
  { code: 10, label: 'Equal' },
  { code: 13, label: 'Unclear' },
  { code: 15, label: 'Black is slightly better' },
  { code: 17, label: 'Black is better' },
  { code: 19, label: 'Black is winning' },
];

export const symbolText = (code: number) => SYMBOLS[code] ?? `$${code}`;

/** Turns a symbol on or off and drops the others in its group. */
export function toggleSymbol(symbols: number[], code: number): number[] {
  const groups = [MOVE_SYMBOLS, POSITION_SYMBOLS];
  const group = groups.find((group) => group.some((symbol) => symbol.code === code)) ?? [];
  const others = symbols.filter((known) => !group.some((symbol) => symbol.code === known));
  return symbols.includes(code) ? others : [...others, code].sort((a, b) => a - b);
}

export const showSan = (san: string, figurines: boolean) =>
  figurines ? san.replace(/[KQRBN]/g, (letter) => FIGURINES[letter] ?? letter) : san;

const SOLID: Record<string, string> = { K: '♚', Q: '♛', R: '♜', B: '♝', N: '♞' };

/** Cuts a move where a piece is named, to show the piece as an icon. */
export const splitSan = (san: string): { text: string; piece?: string }[] =>
  // A castling move has no such letters.
  san
    .split(/([KQRBN])/)
    .filter(Boolean)
    .map((text) => (SOLID[text] ? { text, piece: `${SOLID[text]}\uFE0E` } : { text }));

export const turnOf = (fen: string): Color => (fen.split(' ')[1] === 'b' ? 'black' : 'white');

/** Positions are the same when only the move counters differ. */
export const positionKey = (fen: string) => fen.split(' ', 4).join(' ');

/** `12.` or `12...` for the move that led to this position. */
export function moveNumber(fen: string): { number: number; color: Color } {
  const next = Number(fen.split(' ')[5]) || 1;
  return turnOf(fen) === 'black'
    ? { number: next, color: 'white' }
    : { number: next - 1, color: 'black' };
}

/** `3. Nc3` or `3… Nf6`, for a move played in this position. */
export function showNext(fen: string, san: string, figurines: boolean): string {
  const dots = turnOf(fen) === 'white' ? '.' : '…';
  return `${fen.split(' ')[5] ?? 1}${dots} ${showSan(san, figurines)}`;
}

/** `1. e4 c5 2. Nc3`, for the moves that lead to this position. */
export function showLine(fen: string, line: string[], figurines: boolean): string {
  const { number, color } = moveNumber(fen);
  const first = number * 2 + (color === 'black' ? 1 : 0) - line.length + 1;
  return line
    .map((san, index) => {
      const ply = first + index;
      const isWhite = ply % 2 === 0;
      const label = isWhite || !index ? `${Math.floor(ply / 2)}${isWhite ? '.' : '…'} ` : '';
      return label + showSan(san, figurines);
    })
    .join(' ');
}

/** `2. Bf4 c5`, for the moves of a game from one of them on. */
export function showFrom(moves: string[], start: number, figurines: boolean): string {
  return moves
    .slice(start)
    .map((san, index) => {
      const ply = start + index;
      const label = ply % 2 ? (index ? '' : `${(ply + 1) / 2}…`) : `${ply / 2 + 1}. `;
      return label + showSan(san, figurines);
    })
    .join(' ');
}

/** `Nxf7+` becomes `knight takes f7, check`. */
export function speakSan(san: string): string {
  if (san.startsWith('O-O-O')) return t('castles queenside') + speakEnd(san);
  if (san.startsWith('O-O')) return t('castles kingside') + speakEnd(san);
  const parts = /^([KQRBN]?)([a-h]?[1-8]?)(x?)([a-h][1-8])(?:=([QRBN]))?/.exec(san);
  if (!parts) return san;
  const [, piece, from, takes, to, promotion] = parts;
  const words = [t(NAMES[piece || 'P']!), from, takes ? t('takes') : '', to];
  if (promotion) words.push(t('becomes'), t(NAMES[promotion]!));
  return words.filter(Boolean).join(' ') + speakEnd(san);
}

function speakEnd(san: string): string {
  if (san.endsWith('#')) return t(', checkmate');
  return san.endsWith('+') ? t(', check') : '';
}

export interface Piece {
  /** As in FEN: capital letters are White's. */
  letter: string;
  file: number;
  /** 0 is the eighth rank. */
  row: number;
}

export function readPieces(fen: string): Piece[] {
  const pieces: Piece[] = [];
  for (const [row, rank] of (fen.split(' ')[0] ?? '').split('/').entries()) {
    let file = 0;
    for (const letter of rank) {
      if (/\d/.test(letter)) file += Number(letter);
      else pieces.push({ letter, row, file: file++ });
    }
  }
  return pieces;
}

const SEVERAL: Record<string, string> = {
  ...NAMES,
  Q: 'queens',
  R: 'rooks',
  B: 'bishops',
  N: 'knights',
  P: 'pawns',
};

/** Where every piece stands, for people who cannot see the board. */
export function speakPosition(fen: string): string {
  const pieces = readPieces(fen);
  const side = (name: string, isOurs: (letter: string) => boolean) => {
    const places = [...'KQRBNP'].flatMap((kind) => {
      const squares = pieces
        .filter(({ letter }) => isOurs(letter) && letter.toUpperCase() === kind)
        .map(({ file, row }) => `${'abcdefgh'[file]}${8 - row}`);
      if (!squares.length) return [];
      return `${t((squares.length > 1 ? SEVERAL : NAMES)[kind]!)} ${squares.join(' ')}`;
    });
    return `${name}: ${places.join(', ')}.`;
  };
  return [
    side(t('White'), (letter) => letter < 'a'),
    side(t('Black'), (letter) => letter >= 'a'),
    `${t(turnOf(fen) === 'white' ? 'White to move' : 'Black to move')}.`,
  ].join(' ');
}
