import { expect, it } from 'vitest';
import { describeResult } from './endings';

const from = (Result: string, Termination = '', Site = '') => ({ Result, Termination, Site });
const LICHESS = 'https://lichess.org/abcdefgh';

it('says how a game ended', () => {
  const say = describeResult;
  expect(say(from('1-0', 'Ann won by resignation'), null)).toBe('White wins by resignation');
  expect(say(from('0-1', 'Bo won on time'), null)).toBe('Black wins on time');
  expect(say(from('0-1', 'Bo won - game abandoned'), null)).toBe(
    'Black wins because the other side left',
  );
  expect(say(from('1/2-1/2', 'Game drawn by agreement'), null)).toBe('Draw by agreement');
  expect(say(from('1-0', 'Time forfeit', LICHESS), null)).toBe('White wins on time');
  expect(say(from('1-0', 'Normal', LICHESS), null)).toBe('White wins by resignation');
  expect(say(from('1-0', 'Normal', LICHESS), 'whiteMates')).toBe('White wins by checkmate');
  expect(say(from('1/2-1/2', 'Normal', LICHESS), 'stalemate')).toBe('Draw by stalemate');
});

it('claims no reason it does not know', () => {
  expect(describeResult(from('1-0', 'Normal', 'London'), null)).toBe('White wins');
  // Somebody played on after the end.
  expect(describeResult(from('1-0'), 'blackMates')).toBe('White wins');
  expect(describeResult(from('*'), null)).toBeUndefined();
  expect(describeResult({}, 'blackMates')).toBe('Black wins by checkmate');
});
