import type { MoveNode } from '../api';
import { moveNumber } from '../moves/notation';
import type { Nodes } from './lines';

/** Fewer moves than this are not worth folding away. */
const SHORTEST = 3;

interface Spot {
  lane: number;
  /** Counts what is shown, not the moves. */
  row: number;
}

export interface Dot extends Spot {
  node: MoveNode;
  /** The shown move it comes from. */
  from?: Spot;
  /** The first move of a side line. */
  isBranch: boolean;
  /** Quiet moves were folded away before it. */
  isAfterGap: boolean;
}

/** What a line ends with. */
export interface Leaf extends Spot {
  last: MoveNode;
  /** The first move of the side line, if it is folded up. */
  folded?: number;
}

/** Moves without a choice or a key move, folded into one row. */
export interface Quiet extends Spot {
  /** Half-moves from the start. */
  plies: number[];
}

export interface Row {
  /** Every move in a row has the same number. */
  number: string;
  dots: Dot[];
  leaves: Leaf[];
  quiet?: Quiet;
}

export interface Graph {
  rows: Row[];
  lanes: number;
}

interface Options {
  /** Whether a side line shows more than its first move. */
  isOpen: (first: number) => boolean;
  /** Whether a move is worth showing where nothing else happens. */
  isKept: (node: MoveNode, ply: number) => boolean;
}

/** One lane: a move, and the main moves after it. */
interface Line {
  parent?: Line;
  /** The ply of the first move. */
  start: number;
  moves: MoveNode[];
  branches: Line[];
  isOpen: boolean;
  /** Lanes to the right of the parent. */
  offset: number;
  lane: number;
  /** For each ply from `start`: the last lane used, counted from this one. */
  right: number[];
}

/**
 * Puts every line in its own lane, with moves of the same number next to each other.
 * Lanes are reused, and no two connections cross.
 */
export function drawGraph(nodes: Nodes, { isOpen, isKept }: Options): Graph {
  const lines = readLines(nodes, isOpen);
  // Side lines come after the line they leave, so backwards means the inner ones first.
  for (const line of lines.toReversed()) placeBranches(line);
  let lanes = 0;
  for (const line of lines) {
    line.lane = line.parent ? line.parent.lane + line.offset : 0;
    lanes = Math.max(lanes, line.lane + 1);
  }

  const plies: { line: Line; node?: MoveNode; isKept: boolean }[][] = [];
  for (const line of lines) {
    for (const [index, node] of line.moves.entries()) {
      const isEdge = index === 0 || index === line.moves.length - 1;
      const kept = isEdge || node.children.length > 1 || isKept(node, line.start + index);
      (plies[line.start + index] ??= []).push({ line, node, isKept: kept });
    }
    (plies[line.start + line.moves.length] ??= []).push({ line, isKept: true });
  }

  const rows: Row[] = [];
  const spots = new Map<Line, Spot>();
  for (let ply = 0; ply < plies.length; ply++) {
    let end = ply;
    while (plies[end]?.every(({ isKept }) => !isKept)) end += 1;
    const row = rows.length;
    if (end - ply >= SHORTEST) {
      const lane = Math.min(...plies[ply]!.map(({ line }) => line.lane));
      const folded = Array.from({ length: end - ply }, (_, index) => ply + index);
      rows.push({ number: '', dots: [], leaves: [], quiet: { row, lane, plies: folded } });
      ply = end - 1;
      continue;
    }
    const shown: Row = { number: '', dots: [], leaves: [] };
    // Side lines in this row still need the spot before it.
    const here: [Line, Spot][] = [];
    for (const { line, node } of plies[ply]!) {
      const { lane } = line;
      if (!node) {
        const folded = line.isOpen ? undefined : line.moves[0]?.id;
        shown.leaves.push({ row, lane, last: line.moves.at(-1)!, folded });
        continue;
      }
      const isBranch = line.parent !== undefined && node === line.moves[0];
      // The move a side line leaves from is always shown.
      const from = spots.get(isBranch ? line.parent! : line);
      const isAfterGap = rows.at(-1)?.quiet !== undefined;
      shown.dots.push({ row, lane, node, from, isBranch, isAfterGap });
      here.push([line, { row, lane }]);
      if (node.parent !== null) shown.number = numberOf(node, rows.at(-1));
    }
    for (const [line, spot] of here) spots.set(line, spot);
    rows.push(shown);
  }
  return { rows, lanes };
}

function readLines(nodes: Nodes, isOpen: (first: number) => boolean): Line[] {
  const root = nodes.get(0);
  if (!root) return [];
  const read = (first: MoveNode, start: number, parent?: Line): Line => {
    const line: Line = {
      parent,
      start,
      moves: [],
      branches: [],
      isOpen: !parent || !first.children.length || isOpen(first.id),
      offset: 0,
      lane: 0,
      right: [],
    };
    for (let node: MoveNode | undefined = first; node;) {
      line.moves.push(node);
      node = line.isOpen ? nodes.get(node.children[0] ?? -1) : undefined;
    }
    return line;
  };
  const lines = [read(root, 0)];
  // Grows while it runs.
  for (const line of lines) {
    if (!line.isOpen) continue;
    for (const [index, { children }] of line.moves.entries()) {
      for (const id of children.slice(1)) {
        const branch = read(nodes.get(id)!, line.start + index + 1, line);
        line.branches.push(branch);
        lines.push(branch);
      }
    }
  }
  return lines;
}

/** The last ones get the closest lanes, so the connection to an earlier one passes above them. */
function placeBranches(line: Line) {
  const { start, moves, branches, right } = line;
  // One more for the leaf.
  for (let index = 0; index <= moves.length; index++) right.push(0);
  for (const branch of branches.toSorted((a, b) => b.start - a.start)) {
    const shift = branch.start - start;
    let used = 0;
    for (let index = 0; index < branch.right.length; index++) {
      used = Math.max(used, right[shift + index] ?? 0);
    }
    branch.offset = used + 1;
    for (const [index, lane] of branch.right.entries()) {
      right[shift + index] = Math.max(right[shift + index] ?? 0, branch.offset + lane);
    }
  }
}

/** Only where it tells you something: at White's moves, and after a gap. */
function numberOf(node: MoveNode, before?: Row): string {
  const { number, color } = moveNumber(node.fen);
  if (color === 'white') return `${number}.`;
  return before?.dots.length && !before.quiet ? '' : `${number}…`;
}
