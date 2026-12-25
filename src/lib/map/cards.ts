import type { Color, MoveNode } from '../api';
import { layout } from './layout';

export interface Card {
  move: MoveNode;
  x: number;
  y: number;
}

export interface Area {
  left: number;
  top: number;
  right: number;
  bottom: number;
}

export const CARD = { width: 104, height: 32 };
const SPACING = { column: 136, row: 48 };

export function placeCards(moves: MoveNode[]): Card[] {
  const cells = layout(moves);
  return moves.map((move) => {
    const { column, row } = cells.get(move.id) ?? { column: 0, row: 0 };
    return { move, x: column * SPACING.column, y: row * SPACING.row };
  });
}

export function cardsWithin(cards: Card[], area: Area): Card[] {
  return cards.filter(
    ({ x, y }) =>
      x <= area.right &&
      x + CARD.width >= area.left &&
      y <= area.bottom &&
      y + CARD.height >= area.top,
  );
}

export function cardAt(cards: Card[], x: number, y: number): Card | undefined {
  return cardsWithin(cards, { left: x, top: y, right: x, bottom: y })[0];
}

/** One SVG path for every link: far cheaper than an element for each. */
export function linkPath(cards: Card[]): string {
  const byId = new Map(cards.map((card) => [card.move.id, card]));
  const middle = CARD.height / 2;
  return cards
    .map((card) => {
      const parent = card.move.parent === null ? undefined : byId.get(card.move.parent);
      if (!parent) return '';
      const start = parent.x + CARD.width;
      return `M${start} ${parent.y + middle}H${(start + card.x) / 2}V${card.y + middle}H${card.x}`;
    })
    .join('');
}

/** Every card as a thick line, one path per colour. */
export function cardPaths(cards: Card[], sideOf: (card: Card) => Color | 'even') {
  const paths = { white: '', black: '', even: '' };
  for (const card of cards) {
    paths[sideOf(card)] += `M${card.x} ${card.y + CARD.height / 2}h${CARD.width}`;
  }
  return paths;
}
