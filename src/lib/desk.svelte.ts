import { createContext } from 'svelte';
import * as api from './api';
import type { Color, Exercise, GameQuery, GameView, InstalledEngine } from './api';
import { Analysis } from './engine/analysis.svelte';
import { collection } from './games/collection.svelte';
import { people } from './people/people.svelte';
import { BotGame, chosenStrength, type Match } from './play/game.svelte';
import { Demo } from './review/demo.svelte';
import { isBlunt } from './review/judge';
import { Replay } from './review/replay.svelte';
import { Review } from './review/review.svelte';
import { settings } from './settings/settings.svelte';
import { Study } from './study.svelte';
import { planFor } from './train/plan';
import { Trainer, type Training } from './train/trainer.svelte';
import { notices } from './ui/notices.svelte';

export type Page = 'home' | 'board' | 'learn' | 'train' | 'games' | 'accounts' | 'downloads';
export type DialogName = 'play' | 'settings' | 'setup' | 'search';
export type Tab = 'moves' | 'report' | 'openings' | 'repertoire';
export type LearnTab = 'today' | 'openings' | 'puzzles' | 'mistakes';
export type DownloadsTab = 'engines' | 'databases' | 'puzzles' | 'people';

/** Everything that is open, and how to get from one thing to the next. */
export class Desk {
  readonly study = new Study();
  readonly analysis = new Analysis((fen, found) => this.study.recordEval(fen, found));
  readonly game = new BotGame(this.study);
  readonly review = new Review(this.study);
  readonly replay = new Replay(this.study);
  readonly demo = new Demo();
  readonly trainer = new Trainer();

  page = $state<Page>('home');
  dialog = $state<DialogName>();
  tab = $state<Tab>('moves');
  learnTab = $state<LearnTab>('today');
  downloadsTab = $state<DownloadsTab>('engines');
  isFlipped = $state(false);
  /** What to look for when settings or games open. */
  settingsQuery = $state('');
  gamesQuery = $state.raw<Partial<GameQuery>>();

  /** The side the open game is a repertoire for. */
  readonly repertoire = $derived.by((): Color | undefined => {
    const side = this.study.headers.Repertoire;
    return side === 'white' || side === 'black' ? side : undefined;
  });
  readonly yourSide = $derived<Color | undefined>(
    this.game.isOpen ? this.game.you : (this.repertoire ?? collection.yourSide(this.study.headers)),
  );

  go(page: Page) {
    if (page !== 'train') this.trainer.stop();
    this.gamesQuery = undefined;
    this.page = page;
  }

  openSettings = (query = '') => {
    this.settingsQuery = query;
    this.dialog = 'settings';
  };

  findGames(query: Partial<GameQuery>) {
    this.go('games');
    this.gamesQuery = query;
  }

  /** Shows another game on the board. Returns whether it worked. */
  async open(load: () => Promise<GameView>): Promise<boolean> {
    this.#clear();
    this.isFlipped = false;
    if (!(await this.study.open(load))) return false;
    this.tab = this.repertoire ? 'repertoire' : 'moves';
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

  startGame = (engine: InstalledEngine | undefined) =>
    this.#startMatch({ engine, strength: chosenStrength(settings.values) });

  /** Goes on from the end of an opening. */
  playOn({ side, path }: Exercise) {
    const { values } = settings;
    const strength = people.isInstalled
      ? ({ kind: 'person', value: values.yourRating } as const)
      : chosenStrength(values);
    return this.#startMatch({
      engine: this.analysis.active,
      strength,
      you: side,
      opening: path,
    });
  }

  async #startMatch(match: Match) {
    this.dialog = undefined;
    this.#clear();
    this.isFlipped = false;
    if (await this.game.start(match)) this.page = 'board';
  }

  learn(tab: LearnTab) {
    this.learnTab = tab;
    this.go('learn');
  }

  download(tab: DownloadsTab) {
    this.dialog = undefined;
    this.downloadsTab = tab;
    this.go('downloads');
  }

  /** What is left to do today. */
  async train() {
    const session = await notices.attempt(() =>
      api.trainingSession(planFor(settings.values, new Date())),
    );
    if (!session) return;
    if (session.exercises.length) {
      this.solve({ title: 'Daily training', exercises: session.exercises });
    } else this.learn('today');
  }

  solve(training: Training) {
    if (!training.exercises.length) return notices.tell('Nothing found to practise.');
    this.isFlipped = false;
    this.go('train');
    void this.trainer.start(training);
  }

  /** Plays a move the repertoire has no answer to, so you can add one. */
  async answer(fen: string, san: string) {
    const node = this.study.nodeAt(fen);
    if (!node) return;
    await this.study.select(node.id, false);
    if (await this.study.type(san)) notices.tell('Now play your answer.');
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
    this.trainer.stop();
    this.demo.stop();
    this.replay.stop();
    if (this.review.progress) this.review.stop();
    this.game.leave();
  }
}

export const [getDesk, setDesk] = createContext<Desk>();
