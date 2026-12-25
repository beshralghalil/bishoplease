import { describe, expect, it } from 'vitest';
import {
  LAYOUTS,
  movePanel,
  nudgePanel,
  PANELS,
  readLayout,
  resize,
  writeLayout,
  type Layout,
} from './layout';

const layout: Layout = [
  { size: 1, groups: [{ size: 1, panels: ['map'] }] },
  {
    size: 1,
    groups: [
      { size: 1, panels: ['engine'] },
      { size: 3, panels: ['moves', 'report'] },
    ],
  },
];
/** `map | engine / moves+report`. */
const show = (layout: Layout) =>
  layout.map(({ groups }) => groups.map(({ panels }) => panels.join('+')).join(' / ')).join(' | ');

it('has every panel in every default layout', () => {
  for (const layout of Object.values(LAYOUTS)) {
    const ids = layout.flatMap(({ groups }) => groups.flatMap(({ panels }) => panels as string[]));
    expect(ids.sort()).toEqual(Object.keys(PANELS).sort());
  }
});

describe('readLayout', () => {
  it('reads what was written', () => {
    const { layoutPro } = LAYOUTS;
    expect(readLayout(writeLayout(layoutPro), LAYOUTS.layoutSimple)).toEqual(layoutPro);
  });

  it('adds missing panels and drops doubled and unknown ones', () => {
    const read = readLayout('[[1,[[1,"map","map","gone"],[0,"engine"]]],[2,[[1,"moves"]]]]', []);
    expect(show(read)).toBe('map | moves+verdict+report+openings+repertoire+notes');
  });

  it('falls back when nothing makes sense', () => {
    for (const text of ['', '{', '{}', '[]', '[[1]]', '[[1,[[1,"gone"]]]]']) {
      expect(readLayout(text, layout)).toBe(layout);
    }
  });
});

it('moves a panel and removes what it leaves empty', () => {
  const to = (place: Parameters<typeof movePanel>[2], panel: Parameters<typeof movePanel>[1]) =>
    show(movePanel(layout, panel, place));
  expect(to({ kind: 'tab', column: 1, group: 1 }, 'map')).toBe('engine / moves+report+map');
  expect(to({ kind: 'row', column: 1, index: 2 }, 'engine')).toBe('map | moves+report / engine');
  expect(to({ kind: 'column', index: 2 }, 'report')).toBe('map | engine / moves | report');
  expect(to({ kind: 'tab', column: 1, group: 1 }, 'moves')).toBe('map | engine / report+moves');
  expect(to({ kind: 'tab', column: 9, group: 0 }, 'moves')).toBe(show(layout));
});

it('moves a panel by keyboard', () => {
  const nudge = (...args: [Parameters<typeof nudgePanel>[1], Parameters<typeof nudgePanel>[2]]) =>
    show(nudgePanel(layout, ...args));
  expect(nudge('report', 'up')).toBe('map | engine / report / moves');
  expect(nudge('engine', 'down')).toBe('map | moves+report+engine');
  expect(nudge('engine', 'up')).toBe(show(layout));
  expect(nudge('engine', 'left')).toBe('engine / map | moves+report');
  expect(nudge('engine', 'right')).toBe('map | moves+report | engine');
  expect(nudge('map', 'left')).toBe(show(layout));
});

it('resizes two neighbours and leaves both visible', () => {
  const sizes = (share: number) => resize(layout[1]!.groups, 0, 1, share).map(({ size }) => size);
  expect(sizes(0.5)).toEqual([2, 2]);
  expect(sizes(0)).toEqual([0.4, 3.6]);
});
