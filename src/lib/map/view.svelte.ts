import { untrack } from 'svelte';
import { SvelteMap, SvelteSet } from 'svelte/reactivity';
import type { MoveNode } from '../api';
import type { Review } from '../review/review.svelte';
import { settings } from '../settings/settings.svelte';
import type { Study } from '../study.svelte';
import { drawGraph } from './graph';
import { addHints, type Hint } from './hints';
import { countAllMoves } from './lines';

/** Side lines up to this long are open by themselves. */
const SHORT = 12;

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
    const { nodes } = this.#study;
    const isWanted = this.#moments && settings.values.mapBest;
    if (!isWanted) return { nodes, hints: new Map<number, Hint>() };
    return untrack(() =>
      addHints(nodes, this.#review.report.moments, (node) => this.#study.evalOf(node)),
    );
  });
  readonly hints = $derived(this.#suggested.hints);
  readonly graph = $derived.by(() => {
    const moments = new Set(this.#moments.split(' ').map(Number));
    const { currentId } = this.#study;
    const { nodes } = this.#suggested;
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
