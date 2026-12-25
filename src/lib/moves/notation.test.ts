import { describe, expect, it } from 'vitest';
import {
  splitSan,
  showLine,
  showNext,
  moveNumber,
  showSan,
  speakPosition,
  speakSan,
  toggleSymbol,
} from './notation';

it('numbers a move from the position after it', () => {
  const after = (fields: string) => moveNumber(`8/8/8/8/8/8/8/8 ${fields}`);
  expect(after('b - - 0 12')).toEqual({ number: 12, color: 'white' });
  expect(after('w - - 0 13')).toEqual({ number: 12, color: 'black' });
});

it('shows piece symbols only when asked', () => {
  expect(showSan('Nxe8=Q+', true)).toBe('♘xe8=♕+');
  expect(showSan('Nxe8=Q+', false)).toBe('Nxe8=Q+');
});

it.each([
  ['e4', 'pawn e4'],
  ['Nxf7+', 'knight takes f7, check'],
  ['Rad1', 'rook a d1'],
  ['bxa8=Q#', 'pawn b takes a8 becomes queen, checkmate'],
  ['O-O-O+', 'castles queenside, check'],
])('says %s as "%s"', (san, words) => {
  expect(speakSan(san)).toBe(words);
});

it('reads the whole position out', () => {
  expect(speakPosition('4k3/pp6/8/8/8/8/8/R3K3 b - - 0 1')).toBe(
    'White: king e1, rook a1. Black: king e8, pawns a7 b7. Black to move.',
  );
});

describe('toggleSymbol', () => {
  it('keeps one symbol per group', () => {
    expect(toggleSymbol([1, 16], 4)).toEqual([4, 16]);
    expect(toggleSymbol([4, 16], 4)).toEqual([16]);
    expect(toggleSymbol([140], 10)).toEqual([10, 140]);
  });
});

it('numbers a move by the position it is played in', () => {
  const fen = (turn: string, number: number) => `8/8/8/8/8/8/8/8 ${turn} - - 0 ${number}`;
  expect(showNext(fen('w', 3), 'Nc3', false)).toBe('3. Nc3');
  expect(showNext(fen('b', 2), 'd6', false)).toBe('2… d6');
});

it('numbers a line by the position it ends in', () => {
  const fen = (turn: string, number: number) => `8/8/8/8/8/8/8/8 ${turn} - - 0 ${number}`;
  expect(showLine(fen('w', 1), [], false)).toBe('');
  expect(showLine(fen('b', 2), ['e4', 'c5', 'Nc3'], false)).toBe('1. e4 c5 2. Nc3');
  expect(showLine(fen('w', 9), ['Kd7', 'Ke2', 'Kd6'], false)).toBe('7… Kd7 8. Ke2 Kd6');
});

it('finds the pieces in a move', () => {
  expect(splitSan('Nbxd7+').map(({ text }) => text)).toEqual(['N', 'bxd7+']);
  expect(splitSan('e8=Q#').map(({ piece }) => Boolean(piece))).toEqual([false, true, false]);
  expect(splitSan('O-O')).toEqual([{ text: 'O-O' }]);
});
