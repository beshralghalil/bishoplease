import { untrack } from 'svelte';
import { SvelteMap, SvelteSet } from 'svelte/reactivity';
import type { MoveNode, Score } from '../api';
import { isBlunt } from '../review/judge';
import type { Review } from '../review/review.svelte';
import { settings } from '../settings/settings.svelte';
import type { Study } from '../study.svelte';
import { drawGraph } from './graph';
import { countAllMoves, type Nodes } from './lines';

/** Side lines up to this long are open by themselves. */
const SHORT = 12;

/** A better move nobody has tried yet. Its id is below zero. */
export interface Hint {
  from: number;
  uci: string;
  score: Score;
}

/** Which side lines and quiet moves are open. */
export class MapView {
  readonly #study: Study;
  readonly #review: Review;
  /** Side lines opened or closed by hand. The rest follow the settings. */
  readonly #byHand = new SvelteMap<number, boolean>();
  readonly #openPlies = new SvelteSet<number>();
  readonly #counts = $derived.by(() => countAllMoves(this.#study.nodes));
  // As text, so a new score only draws the map again if it changes this.
  readonly #moments = $derived.by(() =>
    this.#review.isComplete ? this.#review.report.moments.map(({ node }) => node.id).join(' ') : '',
  );
  /** The game, and a side line for every better move. */
  readonly #suggested = $derived.by(() => {
    void [this.#moments, this.#study.nodes];
    return untrack(() => suggest(this.#study, this.#review));
  });
  readonly hints = $derived(this.#suggested.hints);
  readonly graph = $derived.by(() => {
    const moments = new Set(this.#moments.split(' ').map(Number));
    const { currentId } = this.#study;
    const nodes = settings.values.mapBest ? this.#suggested.nodes : this.#study.nodes;
    const isKept = (node: MoveNode, ply: number) =>
      node.id === currentId ||
      moments.has(node.id) ||
      this.#openPlies.has(ply) ||
      Boolean(node.name || node.comment || node.symbols.length);
    return drawGraph(nodes, { isOpen: this.isOpen, isKept });
  });

  constructor(study: Study, review: Review) {
    this.#study = study;
    this.#review = review;
  }

  /** How many moves this one and everything after it hold. */
  count = (id: number) => this.#counts.get(id) ?? 1;

  /** The branch you are in is always open. */
  isOpen = (first: number): boolean =>
    this.#study.path.has(first) ||
    (this.#byHand.get(first) ?? (settings.values.mapOpen === 'all' || this.count(first) <= SHORT));

  toggle = (first: number) => this.#byHand.set(first, !this.isOpen(first));

  openPlies(plies: number[]) {
    for (const ply of plies) this.#openPlies.add(ply);
  }

  /** Forgets everything opened or closed by hand. */
  reset() {
    this.#byHand.clear();
    this.#openPlies.clear();
  }
}

function suggest(study: Study, review: Review): { nodes: Nodes; hints: Map<number, Hint> } {
  const nodes = new Map(study.nodes);
  const hints = new Map<number, Hint>();
  if (!review.isComplete) return { nodes, hints };
  for (const { node, verdict } of review.report.moments) {
    const from = nodes.get(node.parent ?? -1);
    const found = from && study.evalOf(from);
    const [uci, san] = [found?.moves[0], found?.san[0]];
    if (!found || !uci || !san || !verdict || !isBlunt(verdict.label)) continue;
    if (from.children.some((id) => nodes.get(id)?.uci === uci)) continue;
    const id = -node.id;
    hints.set(id, { from: from.id, uci, score: found.score });
    // The position is not known here, but its move number is the same.
    const { fen } = node;
    const plain = { name: '', comment: '', symbols: [], shapes: [], children: [], twin: null };
    nodes.set(id, { ...node, ...plain, id, uci, san, fen, eval: null });
    nodes.set(from.id, { ...from, children: [...from.children, id] });
  }
  return { nodes, hints };
}
