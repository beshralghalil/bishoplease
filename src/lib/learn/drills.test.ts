import { expect, it } from 'vitest';
import { ENDGAMES as all, isSolved, nextDrill } from './drills';

const byId = (id: string) => all.find((drill) => drill.id === id)!;

it('gives every drill its own name for the results', () => {
  expect(new Set(all.map(({ id }) => id)).size).toBe(all.length);
});

it('counts a win as a draw, but not the other way round', () => {
  expect(isSolved(byId('queen'), 'white')).toBe(true);
  expect(isSolved(byId('queen'), 'draw')).toBe(false);
  expect(isSolved(byId('philidor'), 'draw')).toBe(true);
  expect(isSolved(byId('philidor'), 'black')).toBe(true);
  expect(isSolved(byId('philidor'), 'white')).toBe(false);
});

it('goes on with what is not solved yet, also from the start again', () => {
  const [first, second, third] = all;
  expect(nextDrill(first!, all, new Set([second!.id]))).toBe(third);
  expect(nextDrill(all.at(-1)!, all, new Set())).toBe(first);
  expect(nextDrill(first!, all, new Set(all.map(({ id }) => id)))).toBe(second);
  expect(nextDrill(first!, [first!], new Set())).toBeUndefined();
});
