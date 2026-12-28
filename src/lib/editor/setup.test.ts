import { expect, it } from 'vitest';
import { EMPTY, fromFen, possibleRights, START, toFen } from './setup';

const FIRST = 'rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1';

it('writes the start as a FEN and reads it again', () => {
  expect(toFen(START)).toBe(FIRST);
  expect(fromFen(` ${FIRST} `)).toEqual(START);
});

it('allows castling only with king and rook at home', () => {
  expect(possibleRights('r3k3/8/8/8/8/8/8/4K2R')).toEqual(['K', 'q']);
  expect(toFen({ placement: EMPTY, turn: 'black', rights: 'KQkq' })).toBe(`${EMPTY} b - - 0 1`);
});

it('fills in what is missing', () => {
  expect(fromFen(EMPTY)).toEqual({ placement: EMPTY, turn: 'white', rights: '-' });
});

it('refuses what is no position', () => {
  for (const text of [
    '',
    'e4 e5',
    '8/8/8',
    '9/8/8/8/8/8/8/8',
    '8/8/8/8/8/8/8/7',
    '8/8/8/8/8/8/8/x7',
  ])
    expect(fromFen(text), text).toBeUndefined();
});
