/** Everything on the page of a game. The board always has a column of its own. */
export const PANELS = {
  board: 'Board',
  game: 'Game',
  map: 'Map',
  engine: 'Engine',
  verdict: 'This move',
  report: 'Review',
  moves: 'Moves',
  openings: 'Openings',
  repertoire: 'Repertoire',
  notes: 'Notes',
};
export type PanelId = keyof typeof PANELS;

/** Panels that share a place, as tabs. Sizes are shares, compared with their neighbours. */
export interface Group {
  panels: PanelId[];
  size: number;
}
/** One without groups keeps its place free. */
export interface Column {
  groups: Group[];
  size: number;
}
export type Layout = Column[];

/** Where a panel can go: into a group, or between groups or columns. */
export type Place =
  | { kind: 'tab'; column: number; group: number }
  | { kind: 'row'; column: number; index: number }
  | { kind: 'column'; index: number };

export type Direction = 'left' | 'right' | 'up' | 'down';

const SMALLEST = 0.1;

const group = (size: number, ...panels: PanelId[]): Group => ({ panels, size });
const BOARD: Column = { size: 1, groups: [group(1, 'board')] };

/** The same width on both sides, so the board is in the middle. A narrow window has one side. */
export const LAYOUTS = {
  layoutSimple: [
    { size: 1, groups: [group(1, 'report', 'openings', 'repertoire', 'map', 'notes')] },
    BOARD,
    { size: 1, groups: [group(2.2, 'engine'), group(2.1, 'verdict'), group(4.7, 'moves')] },
  ],
  layoutPro: [
    { size: 1, groups: [group(1, 'map')] },
    BOARD,
    {
      size: 1,
      groups: [
        group(2.2, 'engine'),
        group(2.1, 'verdict'),
        group(4.7, 'moves', 'report', 'openings', 'repertoire', 'notes'),
      ],
    },
  ],
  layoutNarrow: [
    BOARD,
    {
      size: 1,
      groups: [
        group(2, 'engine', 'notes'),
        group(2, 'verdict'),
        group(3, 'map'),
        group(3, 'moves', 'report', 'openings', 'repertoire'),
      ],
    },
  ],
  layoutPlay: [
    { size: 1, groups: [] },
    BOARD,
    { size: 1, groups: [group(1, 'game'), group(3, 'moves')] },
  ],
  layoutPlayNarrow: [BOARD, { size: 1, groups: [group(1, 'game'), group(3, 'moves')] }],
} satisfies Record<string, Layout>;

/** All in one row of tabs. A phone has no room to arrange anything. */
export const PHONE: Layout = [
  {
    size: 1,
    groups: [
      group(1, 'verdict', 'moves', 'engine', 'map', 'report', 'openings', 'repertoire', 'notes'),
    ],
  },
];
export type LayoutKey = keyof typeof LAYOUTS;

export const writeLayout = (layout: Layout) =>
  JSON.stringify(
    layout.map(({ size, groups }) => [size, groups.map((g) => [g.size, ...g.panels])]),
  );

/** Repairs what is wrong or missing, so a new panel shows up in old layouts too. */
export function readLayout(text: string, fallback: Layout): Layout {
  const left = new Set<string>(
    fallback.flatMap(({ groups }) => groups.flatMap(({ panels }) => panels)),
  );
  left.delete('board');
  /** The columns before the board. */
  let board: number | undefined;
  const layout: Layout = [];
  const isSize = (size: unknown) => typeof size === 'number' && size > 0 && size < 1000;
  const list = (value: unknown): unknown[] => (Array.isArray(value) ? value : []);
  for (const column of list(parse(text))) {
    const [size, groups] = list(column);
    const read = list(groups).flatMap((saved): Group[] => {
      const [size, ...ids] = list(saved);
      if (ids.includes('board')) board ??= layout.length;
      if (!isSize(size)) return [];
      const panels = ids.filter((id): id is PanelId => left.delete(String(id)));
      return panels.length ? [{ size: size as number, panels }] : [];
    });
    const isKept = read.length || !list(groups).length;
    if (isSize(size) && isKept) layout.push({ size: size as number, groups: read });
  }
  const last = layout.findLast(({ groups }) => groups.length);
  if (!last) return fallback;
  last.groups.at(-1)!.panels.push(...([...left] as PanelId[]));
  return layout.toSpliced(board ?? Math.floor(layout.length / 2), 0, BOARD);
}

function parse(text: string): unknown {
  try {
    return JSON.parse(text);
  } catch {
    return undefined;
  }
}

export const boardColumn = (layout: Layout) =>
  layout.findIndex(({ groups }) => groups[0]?.panels[0] === 'board');

/** A side of the board with nothing in it keeps one empty column, or the board would move. */
export const dropEmpty = <T extends { groups: unknown[] }>(columns: T[], board: number): T[] =>
  columns.filter(({ groups }, index) => {
    if (index === board || groups.length) return true;
    const side = columns.slice(...(index < board ? [0, board] : [board + 1]));
    return side.every(({ groups }) => !groups.length) && side[0] === columns[index];
  });

function find(layout: Layout, panel: PanelId) {
  for (const [column, { groups }] of layout.entries()) {
    const group = groups.findIndex(({ panels }) => panels.includes(panel));
    if (group >= 0) return { column, group };
  }
}

export function movePanel(layout: Layout, panel: PanelId, to: Place): Layout {
  const next = layout.map(({ size, groups }) => ({
    size,
    // Emptied, not removed, so the numbers in `to` stay right.
    groups: groups.map(({ size, panels }) => ({
      size,
      panels: panels.filter((id) => id !== panel),
    })),
  }));
  if (to.kind === 'tab') next[to.column]?.groups[to.group]?.panels.push(panel);
  else if (to.kind === 'row') {
    const groups = next[to.column]?.groups;
    groups?.splice(to.index, 0, group(average(groups), panel));
  } else {
    next.splice(to.index, 0, { size: average(next), groups: [group(1, panel)] });
  }
  if (!find(next, panel)) return layout;
  const moved = next.map(({ size, groups }) => ({
    size,
    groups: groups.filter(({ panels }) => panels.length),
  }));
  const board = boardColumn(layout);
  const isBetween = board > 0 && board < layout.length - 1;
  return isBetween
    ? dropEmpty(moved, boardColumn(moved))
    : moved.filter(({ groups }) => groups.length);
}

const average = (parts: { size: number }[]) =>
  parts.reduce((sum, { size }) => sum + size, 0) / parts.length || 1;

/** One step by keyboard: out of its group, into the next one, or into another column. */
export function nudgePanel(layout: Layout, panel: PanelId, direction: Direction): Layout {
  const at = find(layout, panel);
  if (!at) return layout;
  const { groups } = layout[at.column]!;
  const isAlone = groups[at.group]!.panels.length === 1;
  const step = direction === 'left' || direction === 'up' ? -1 : 1;
  const beside = layout[at.column + step];
  const past: Place = { kind: 'column', index: at.column + (step > 0 ? 2 : -1) };
  if (panel === 'board') {
    return beside && direction !== 'up' && direction !== 'down'
      ? movePanel(layout, panel, past)
      : layout;
  }
  if (direction === 'up' || direction === 'down') {
    const index = at.group + (step > 0 ? 1 : 0);
    if (!isAlone) return movePanel(layout, panel, { kind: 'row', column: at.column, index });
    if (!groups[at.group + step]) return layout;
    return movePanel(layout, panel, { kind: 'tab', column: at.column, group: at.group + step });
  }
  const board = boardColumn(layout);
  const next = at.column + step === board ? board + step : at.column + step;
  if (layout[next]) {
    const index = Math.min(at.group, layout[next].groups.length);
    return movePanel(layout, panel, { kind: 'row', column: next, index });
  }
  if (beside) return movePanel(layout, panel, past);
  if (isAlone && groups.length === 1) return layout;
  return movePanel(layout, panel, { kind: 'column', index: at.column + (step > 0 ? 1 : 0) });
}

/** Moves the border between two neighbours. `share` is what the first one gets of both. */
export function resize<T extends { size: number }>(
  parts: T[],
  first: number,
  second: number,
  share: number,
): T[] {
  const both = parts[first]!.size + parts[second]!.size;
  const kept = Math.min(1 - SMALLEST, Math.max(SMALLEST, share));
  return parts.map((part, index) => {
    if (index === first) return { ...part, size: round(both * kept) };
    return index === second ? { ...part, size: round(both * (1 - kept)) } : part;
  });
}

const round = (size: number) => Math.round(size * 1000) / 1000;
