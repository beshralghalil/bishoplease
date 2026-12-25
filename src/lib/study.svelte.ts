import { SvelteMap } from 'svelte/reactivity';
import * as api from './api';
import type { Color, EngineUpdate, Line, MoveNode, Position, Score } from './api';

/** One analysis: its moves, where you are in it, and what the engine says. */
export class Study {
  nodes = $state.raw<MoveNode[]>([]);
  currentId = $state(0);
  position = $state.raw<Position>();
  lines = $state.raw<Line[]>([]);
  error = $state<string>();
  readonly scores = new SvelteMap<number, { score: Score; turn: Color }>();

  readonly #byId = $derived(new Map(this.nodes.map((node) => [node.id, node])));
  readonly current = $derived(this.#byId.get(this.currentId));

  async open(nodes: MoveNode[]) {
    this.nodes = nodes;
    this.scores.clear();
    await this.select(0);
  }

  async startEngine() {
    await this.#attempt(async () => {
      await api.startEngine((update) => this.#onEngine(update));
      this.error = undefined;
      if (this.position) await api.analyse(this.position.fen);
    });
  }

  async select(id: number) {
    const node = this.#byId.get(id);
    if (!node) return;
    this.currentId = id;
    await this.#attempt(async () => {
      const position = await api.viewPosition(node.fen);
      if (this.currentId !== id) return;
      this.position = position;
      this.lines = [];
      await api.analyse(position.fen);
    });
  }

  async play(from: string, to: string) {
    const parent = this.current;
    if (!parent) return;
    await this.#attempt(async () => {
      const played = await api.playMove(parent.fen, from, to);
      const known = this.nodes.find((n) => n.parent === parent.id && n.uci === played.uci);
      const node = known ?? { ...played, id: this.nodes.length, parent: parent.id };
      if (!known) this.nodes = [...this.nodes, node];
      await this.select(node.id);
    });
  }

  async back() {
    if (this.current?.parent != null) await this.select(this.current.parent);
  }

  async forward() {
    const next = this.nodes.find((node) => node.parent === this.currentId);
    if (next) await this.select(next.id);
  }

  #onEngine(update: EngineUpdate) {
    if (update.kind === 'exited') {
      this.error = 'The engine stopped unexpectedly.';
    } else if (this.position && update.fen === this.position.fen) {
      this.lines = update.lines;
      const best = update.lines[0];
      if (best) this.scores.set(this.currentId, { score: best.score, turn: this.position.turn });
    }
  }

  async #attempt(action: () => Promise<void>) {
    try {
      await action();
    } catch (error) {
      this.error = String(error);
    }
  }
}
