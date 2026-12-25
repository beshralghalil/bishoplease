import { expect, it, vi } from 'vitest';
import type { Opening } from '../api';
import { showFrom } from '../moves/notation';
import { Course, sharedStart, shortName } from './course.svelte';

vi.mock('../board/sound', () => ({ playSound: () => {} }));

const LONDON: Opening = {
  name: 'London System',
  isBlack: false,
  moves: ['d4', 'd5', 'Bf4'],
  fen: '',
  variations: [],
  lines: 1,
};

it('follows a line from where it leaves the opening', () => {
  const course = new Course(LONDON);
  course.follow(['d4', 'Nf6', 'Bf4', 'g6']);
  expect(course.moves).toEqual(['d4']);
  course.play('Nf6');
  expect(course.line).toHaveLength(4);
  course.play('Nf3');
  expect(course.line).toEqual(['d4', 'Nf6', 'Nf3']);
  course.step(-Infinity);
  expect(course.moves).toEqual([]);
});

it('compares lines', () => {
  expect(sharedStart(['e4'], ['e4', 'e5'])).toBe(1);
  expect(sharedStart(['d4'], ['e4'])).toBe(0);
});

it('leaves out what the headings already say', () => {
  const french = 'French Defense';
  expect(shortName(`${french}: Winawer Variation, Main Line`, french, 'Winawer Variation')).toBe(
    'Main Line',
  );
  expect(shortName(french, french, 'Main line')).toBe('');
  expect(shortName('Classical', french, 'Winawer Variation')).toBe('Classical');
});

it('numbers a part of a line', () => {
  expect(showFrom(['d4', 'd5', 'Bf4', 'c5'], 2, false)).toBe('2. Bf4 c5');
  expect(showFrom(['d4', 'd5', 'Bf4', 'c5'], 1, false)).toBe('1…d5 2. Bf4 c5');
});
