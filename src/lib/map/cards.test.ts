import { expect, it } from 'vitest';
import type { MoveNode } from '../api';
import { cardAt, cardPaths, cardsWithin, linkPath, placeCards } from './cards';

const move = (id: number, parent: number | null): MoveNode => ({
  id,
  parent,
  san: '',
  uci: '',
  fen: '',
});
// The start, a reply on its right, and a side line below that reply.
const cards = placeCards([move(0, null), move(1, 0), move(2, 0)]);

it('places replies to the right and side lines below', () => {
  expect(cards.map(({ x, y }) => [x, y])).toEqual([
    [0, 0],
    [136, 0],
    [136, 48],
  ]);
});

it('finds the cards touching an area', () => {
  const found = cardsWithin(cards, { left: 200, top: 20, right: 900, bottom: 900 });
  expect(found.map((card) => card.move.id)).toEqual([1, 2]);
});

it('finds the card under a point', () => {
  expect(cardAt(cards, 140, 50)?.move.id).toBe(2);
  expect(cardAt(cards, 120, 20)).toBeUndefined();
});

it('links each card to its parent', () => {
  expect(linkPath(cards)).toBe('M104 16H120V16H136M104 16H120V64H136');
});

it('draws each card in its colour', () => {
  const paths = cardPaths(cards, (card) => (card.move.id === 2 ? 'white' : 'even'));
  expect(paths).toEqual({ even: 'M0 16h104M136 16h104', white: 'M136 64h104', black: '' });
});
