import { describe, expect, it } from 'vitest';
import {
  boardColumn,
  LAYOUTS,
  movePanel,
  nudgePanel,
  PANELS,
  readLayout,
  resize,
  writeLayout,
  type Direction,
  type Layout,
  type PanelId,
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

it('has the board and every panel in every default layout', () => {
  const played = ['board', 'game', 'moves'];
  const analysed = Object.keys(PANELS).filter((id) => id !== 'game');
  for (const [key, layout] of Object.entries(LAYOUTS)) {
    const ids = layout.flatMap(({ groups }) => groups.flatMap(({ panels }) => panels as string[]));
    expect(ids.sort()).toEqual((key.startsWith('layoutPlay') ? played : analysed).sort());
  }
});

it('has the board in the middle, except in a narrow window', () => {
  for (const [key, layout] of Object.entries(LAYOUTS)) {
    const sizes = layout.map(({ size }) => size);
    if (key.endsWith('Narrow')) expect(boardColumn(layout)).toBe(0);
    else expect([boardColumn(layout), ...sizes]).toEqual([1, 1, 1, 1]);
  }
});

describe('readLayout', () => {
  it('reads what was written', () => {
    const { layoutPro } = LAYOUTS;
    expect(readLayout(writeLayout(layoutPro), LAYOUTS.layoutSimple)).toEqual(layoutPro);
  });

  it('adds missing panels and drops doubled and unknown ones', () => {
    const text = '[[1,[[1,"map","map","gone"],[0,"engine"]]],[2,[[1,"moves","game"]]]]';
    expect(show(readLayout(text, LAYOUTS.layoutNarrow))).toBe(
      'map | board | moves+engine+notes+verdict+report+openings+repertoire',
    );
  });

  it('gives the board a column of its own', () => {
    const read = (text: string) => show(readLayout(text, LAYOUTS.layoutPlay));
    expect(read('[[1,[[1,"moves"]]],[1,[[1,"game"]]],[1,[[1,"board"]]]]')).toBe(
      'moves | game | board',
    );
    expect(read('[[1,[[1,"game","moves"]]],[1,[[1,"board"]]]]')).toBe('game+moves | board');
    expect(read('[[1,[[1,"game"],[2,"board","moves"]]]]')).toBe('board | game / moves');
  });

  it('keeps a side free', () => {
    const { layoutPlay } = LAYOUTS;
    expect(readLayout(writeLayout(layoutPlay), LAYOUTS.layoutPlayNarrow)).toEqual(layoutPlay);
    const text = '[[1,[[1,"moves"]]],[1,[[1,"board"]]],[1,[]]]';
    expect(show(readLayout(text, layoutPlay))).toBe('moves+game | board | ');
  });

  it('falls back when nothing makes sense', () => {
    for (const text of [
      '',
      '{',
      '{}',
      '[]',
      '[[1]]',
      '[[1,[]],[1,[[1,"board"]]]]',
      '[[1,[[1,"gone"]]]]',
    ]) {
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

it('moves the board by keyboard, and panels past it', () => {
  const { layoutPlay } = LAYOUTS;
  const nudge = (layout: Layout, ...args: [PanelId, Direction]) =>
    show(nudgePanel(layout, ...args));
  expect(nudge(layoutPlay, 'board', 'left')).toBe('board | game / moves');
  expect(nudge(layoutPlay, 'board', 'right')).toBe('game / moves | board');
  expect(nudge(layoutPlay, 'board', 'up')).toBe(show(layoutPlay));
  expect(nudge(layoutPlay, 'game', 'left')).toBe('game | board | moves');
  const atEdge = movePanel(layoutPlay, 'board', { kind: 'column', index: 0 });
  expect(nudge(atEdge, 'board', 'left')).toBe(show(atEdge));
  expect(nudge(atEdge, 'game', 'left')).toBe('game | board | moves');
});

it('leaves a board in the middle where it is when a side loses its last panel', () => {
  const { layoutPro, layoutPlayNarrow } = LAYOUTS;
  const right = nudgePanel(layoutPro, 'map', 'right');
  expect(show(right).startsWith(' | board | map / engine')).toBe(true);
  expect(show(nudgePanel(right, 'map', 'left'))).toBe(show(layoutPro));
  const alone = nudgePanel(layoutPlayNarrow, 'game', 'left');
  expect(show(nudgePanel(alone, 'moves', 'left'))).toBe('moves / game | board | ');
  const narrow: Layout = [
    layoutPlayNarrow[0]!,
    { size: 1, groups: [{ size: 1, panels: ['moves'] }] },
  ];
  expect(show(nudgePanel(narrow, 'moves', 'left'))).toBe('moves | board');
});

it('resizes two neighbours and leaves both visible', () => {
  const sizes = (share: number) => resize(layout[1]!.groups, 0, 1, share).map(({ size }) => size);
  expect(sizes(0.5)).toEqual([2, 2]);
  expect(sizes(0)).toEqual([0.4, 3.6]);
});
