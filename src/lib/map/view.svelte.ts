import { createContext } from 'svelte';
import { SvelteMap } from 'svelte/reactivity';
import type { MoveNode, Score } from '../api';
import { settings } from '../settings/settings.svelte';
import type { Study } from '../study.svelte';
import { countLines, lineScore } from './lines';

/** Which branches are open, and what the map needs to know about them. */
export class MapView {
  readonly study: Study;
  /** Branches opened or closed by hand. The rest follow the settings. */
  readonly #byHand = new SvelteMap<number, boolean>();
  readonly #lineCounts: Map<number, number>;

  constructor(study: Study) {
    this.study = study;
    this.#lineCounts = $derived(countLines(study.nodes));
  }

  lines = (id: number) => this.#lineCounts.get(id) ?? 1;

  score = (first: number): Score | undefined =>
    lineScore(this.study.nodes, first, (node: MoveNode) => this.study.scoreOf(node));

  /** The branch you are in is always open. */
  isOpen = (first: number) =>
    this.study.path.has(first) || (this.#byHand.get(first) ?? settings.values.mapOpen === 'all');

  toggle = (first: number) => this.#byHand.set(first, !this.isOpen(first));

  /** Forgets every branch opened or closed by hand. */
  reset = () => this.#byHand.clear();
}

export const [getMapView, setMapView] = createContext<MapView>();
