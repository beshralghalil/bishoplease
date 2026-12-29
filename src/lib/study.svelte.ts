import { t, translateError } from './language/language.svelte';
import { SvelteMap } from 'svelte/reactivity';
import * as api from './api';
import type { Annotation, Edit, Ending, Eval, GameView, MoveNode, NodeState, Score } from './api';
import { playSound } from './board/sound';
import { branchOf, countMoves, nextAlternative, pathTo, type Nodes } from './map/lines';
import { positionKey } from './moves/notation';
import { settings } from './settings/settings.svelte';
import { notices } from './ui/notices.svelte';

/** The open game: its moves, where you are in it, and every way to change it. */
export class Study {
  name = $state<string | null>(null);
  headers = $state.raw<Record<string, string>>({});
  nodes = $state.raw<Nodes>(new Map());
  /** Why the game is over at the end of its main line, if the rules say so. */
  ending = $state<Ending | null>(null);
  currentId = $state(0);
  canUndo = $state(false);
  canRedo = $state(false);
  #loaded = $state.raw<{ id: number; state: NodeState }>();
  /** Newer than the ones that came with the moves. */
  readonly #evals = new SvelteMap<string, Eval>();
  /** Changes when another game is opened. */
  session = 0;
  /** Edits run one after the other, in the order they were made. */
  #queue: Promise<unknown> = Promise.resolve();

  readonly #onselect: () => void;

  /** `onselect`: called whenever a move is chosen, also the one you are at. */
  constructor(onselect = () => {}) {
    this.#onselect = onselect;
  }

  readonly current = $derived(this.nodes.get(this.currentId));
  /** A move that leads to this position. */
  nodeAt(fen: string): MoveNode | undefined {
    const key = positionKey(fen);
    return [...this.nodes.values()].find((node) => positionKey(node.fen) === key);
  }

  /** Empty for a moment after each step, until Rust has listed the legal moves. */
  readonly position = $derived(
    this.#loaded?.id === this.currentId && this.#loaded.state.fen === this.current?.fen
      ? this.#loaded.state
      : undefined,
  );
  readonly path = $derived(new Set(pathTo(this.nodes, this.currentId)));
  readonly branch = $derived(branchOf(this.nodes, this.currentId));

  /** The deepest one known. */
  evalOf(node: MoveNode): Eval | undefined {
    const recent = this.#evals.get(positionKey(node.fen));
    if (!node.eval) return recent;
    return recent && recent.depth >= node.eval.depth ? recent : node.eval;
  }

  scoreOf(node: MoveNode): Score | undefined {
    return this.evalOf(node)?.score;
  }

  recordEval(fen: string, found: Eval) {
    const key = positionKey(fen);
    if (found.depth >= (this.#evals.get(key)?.depth ?? 0)) this.#evals.set(key, found);
  }

  /** Opens another game. Returns whether it worked. */
  async open(load: () => Promise<GameView>): Promise<boolean> {
    const view = await this.#run(load);
    if (!view) return false;
    this.session += 1;
    this.#evals.clear();
    this.#loaded = undefined;
    this.#show(view);
    await this.select(view.show, false);
    return true;
  }

  async edit(edits: Edit[], follow = true): Promise<boolean> {
    const view = await this.#run(() => api.editGame(this.currentId, edits));
    if (view) await this.#apply(view, follow);
    return view !== undefined;
  }

  /** Saves evaluations too. Edits alone save by themselves. */
  async keep() {
    const view = await this.#run(() => api.keepGame(this.currentId));
    if (view) this.#show(view);
  }

  async undo() {
    const view = await this.#run(() => api.undoEdit(this.currentId));
    if (view) await this.#apply(view, true);
  }

  async redo() {
    const view = await this.#run(() => api.redoEdit(this.currentId));
    if (view) await this.#apply(view, true);
  }

  play = (...moves: string[]) => this.edit([{ kind: 'play', node: this.#goesOnFrom(), moves }]);

  /** Adds a line, and stays where you are. */
  add = async (moves: string[]) => {
    const worked = await this.edit([{ kind: 'play', node: this.#goesOnFrom(), moves }], false);
    if (worked)
      notices.tell(t('Added the line.'), { label: t('Undo'), run: () => void this.undo() });
  };

  type = (text: string) => this.edit([{ kind: 'type', node: this.#goesOnFrom(), text }]);

  async delete(id: number) {
    const count = countMoves(this.nodes, id);
    if (await this.edit([{ kind: 'delete', node: id }])) {
      const text = t('Deleted {n} moves.', { n: count });
      notices.tell(text, { label: t('Undo'), run: () => void this.undo() });
    }
  }

  promote = (id: number) => this.edit([{ kind: 'promote', node: id }], false);

  rename = (id: number, name: string) => this.edit([{ kind: 'rename', node: id, name }], false);

  annotate(id: number, change: Partial<Annotation>) {
    const node = this.nodes.get(id);
    if (!node) return;
    const { comment, symbols, shapes } = { ...node, ...change };
    const annotation = { comment, symbols, shapes };
    return this.edit([{ kind: 'annotate', node: id, annotation }], false);
  }

  async select(id: number, sound = this.nodes.get(id)?.parent === this.currentId) {
    const node = this.nodes.get(id);
    if (!node) return;
    this.#onselect();
    this.currentId = id;
    if (sound) playSound(node.san);
    const state = await notices.attempt(() => api.viewNode(id));
    if (state && this.currentId === id) this.#loaded = { id, state };
  }

  back() {
    if (this.current?.parent != null) void this.select(this.current.parent);
  }

  forward() {
    const next = this.nodes.get(this.#goesOnFrom())?.children[0];
    if (next !== undefined) void this.select(next, true);
  }

  toStart() {
    void this.select(0);
  }

  toEnd() {
    let last = this.current;
    while (last?.children[0] !== undefined) last = this.nodes.get(last.children[0]);
    if (last) void this.select(last.id);
  }

  toAlternative(step: 1 | -1) {
    const id = nextAlternative(this.nodes, this.currentId, step);
    if (id !== undefined) void this.select(id);
  }

  /** Puts the board back after a move that did not count. */
  refresh() {
    if (this.#loaded) this.#loaded = { ...this.#loaded, state: { ...this.#loaded.state } };
  }

  /** A line that ends where another one goes on continues there. */
  #goesOnFrom(): number {
    const node = this.current;
    const joins = settings.values.joinLines && node?.twin != null && !node.children.length;
    return joins ? node.twin! : this.currentId;
  }

  #run<T>(action: () => Promise<T>): Promise<T | undefined> {
    const result = this.#queue.then(() => notices.attempt(action));
    this.#queue = result;
    return result;
  }

  async #apply(view: GameView, follow: boolean) {
    const from = this.currentId;
    this.#show(view);
    if (follow || !this.nodes.has(from)) {
      await this.select(view.show, this.nodes.get(view.show)?.parent === from);
    }
  }

  #show({ name, game, saveError }: GameView) {
    this.name = name;
    this.headers = game.headers;
    this.ending = game.ending;
    this.nodes = new Map(game.nodes.map((node) => [node.id, node]));
    this.canUndo = game.canUndo;
    this.canRedo = game.canRedo;
    if (saveError)
      notices.fail(`${t('Your last change is not saved.')} ${translateError(saveError)}`);
  }
}
