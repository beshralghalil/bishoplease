import { createContext } from 'svelte';
import * as api from './api';
import type { Color, GameQuery, GameView, InstalledEngine } from './api';
import { Analysis } from './engine/analysis.svelte';
import { collection } from './games/collection.svelte';
import { BotGame } from './play/game.svelte';
import { Demo } from './review/demo.svelte';
import { isBlunt } from './review/judge';
import { Replay } from './review/replay.svelte';
import { Review } from './review/review.svelte';
import { Study } from './study.svelte';
import { notices } from './ui/notices.svelte';

export type Page = 'home' | 'board' | 'learn' | 'games' | 'profile';
export type DialogName = 'play' | 'settings' | 'setup' | 'search' | 'databases';
export type Tab = 'moves' | 'report' | 'openings';

/** Everything that is open, and how to get from one thing to the next. */
export class Desk {
  readonly study = new Study();
  readonly analysis = new Analysis((fen, found) => this.study.recordEval(fen, found));
  readonly game = new BotGame(this.study);
  readonly review = new Review(this.study);
  readonly replay = new Replay(this.study);
  readonly demo = new Demo();

  page = $state<Page>('home');
  dialog = $state<DialogName>();
  tab = $state<Tab>('moves');
  isFlipped = $state(false);
  /** What to look for when settings or games open. */
  settingsQuery = $state('');
  gamesQuery = $state.raw<Partial<GameQuery>>();

  readonly yourSide = $derived<Color | undefined>(
    this.game.isOpen ? this.game.you : collection.yourSide(this.study.headers),
  );

  go(page: Page) {
    this.gamesQuery = undefined;
    this.page = page;
  }

  openSettings(query = '') {
    this.settingsQuery = query;
    this.dialog = 'settings';
  }

  findGames(query: Partial<GameQuery>) {
    this.go('games');
    this.gamesQuery = query;
  }

  /** Shows another game on the board. Returns whether it worked. */
  async open(load: () => Promise<GameView>): Promise<boolean> {
    this.#clear();
    this.isFlipped = false;
    if (!(await this.study.open(load))) return false;
    this.tab = 'moves';
    this.page = 'board';
    return true;
  }

  openSaved = (name: string) => this.open(() => api.openGame(name));

  openNew = () => this.open(api.newGame);

  /** From an account or a database. */
  openFound = (id: number) => this.open(() => api.openCollected(id));

  /** During a bot game, this is the bot game. */
  analyse() {
    if (this.game.isPlaying) this.go('board');
    else this.analyseGame();
  }

  play() {
    if (this.game.isPlaying) this.go('board');
    else this.dialog = this.analysis.active ? 'play' : 'setup';
  }

  async startGame(engine: InstalledEngine) {
    this.dialog = undefined;
    this.#clear();
    this.isFlipped = false;
    await this.game.start(engine);
    this.page = 'board';
  }

  /** Leaves the bot game but keeps its moves on the board. */
  analyseGame() {
    this.game.leave();
    this.go('board');
  }

  /** Returns whether the game now has a report. */
  async report(isNew = false): Promise<boolean> {
    this.tab = 'report';
    if (this.review.isComplete && !isNew) return true;
    if (!this.analysis.active) this.dialog = 'setup';
    else if (!this.review.isEmpty) return this.review.run();
    return false;
  }

  /** Plays out what happens after a bad move. */
  showWhy() {
    const node = this.study.current;
    const found = node && this.study.evalOf(node);
    if (node && found?.moves.length) return this.demo.show(`After ${node.san}`, node, found.moves);
  }

  showBest() {
    const node = this.study.current;
    const from = this.study.nodes.get(node?.parent ?? -1) ?? node;
    const found = from && this.study.evalOf(from);
    if (from && found?.moves.length) return this.demo.show('Best line', from, found.moves);
  }

  /** Keeps the line that was shown as a side line. */
  async addDemo() {
    const { from, line } = this.demo;
    this.demo.stop();
    if (!from) return;
    await this.study.select(from.id, false);
    await this.study.edit([{ kind: 'play', node: from.id, moves: line }]);
  }

  nameOf(side: Color): string {
    const name = this.study.headers[side === 'white' ? 'White' : 'Black'];
    return name && name !== '?' ? name : side === 'white' ? 'White' : 'Black';
  }

  replayMistakes(color: Color) {
    const mistakes = this.review.report.moves.filter(
      ({ color: mover, verdict }) => mover === color && verdict && isBlunt(verdict.label),
    );
    if (!mistakes.length) return notices.tell('No mistakes to replay in this game.');
    this.demo.stop();
    this.replay.start(mistakes, color);
  }

  /** Opens one of your games, finds your mistakes and lets you replay them. */
  async learnFrom(id: number, color: Color) {
    if (!(await this.openFound(id))) return;
    const { session } = this.study;
    if ((await this.report()) && session === this.study.session) this.replayMistakes(color);
  }

  #clear() {
    this.demo.stop();
    this.replay.stop();
    if (this.review.progress) this.review.stop();
    this.game.leave();
  }
}

export const [getDesk, setDesk] = createContext<Desk>();
