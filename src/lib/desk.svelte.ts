import { t } from './language/language.svelte';
import { createContext } from 'svelte';
import { showName } from './games/found';
import * as api from './api';
import type {
  Color,
  Exercise,
  FoundGame,
  GameQuery,
  GameView,
  Opening,
  SprintMode,
  Strength,
} from './api';
import { Analysis } from './engine/analysis.svelte';
import { collection } from './games/collection.svelte';
import type { PanelId } from './layout/layout';
import { TableClock } from './clock/table.svelte';
import { Course } from './learn/course.svelte';
import { isSolved, sideOf, type Drill } from './learn/drills';
import { grow } from './map/grow';
import { lineThrough } from './map/lines';
import { people } from './people/people.svelte';
import { chosenStrength, Game, sideName, type Match, type Versus } from './play/game.svelte';
import { Nearby } from './play/nearby.svelte';
import { Demo } from './review/demo.svelte';
import { isBlunt, type Reviewed } from './review/judge';
import { Replay } from './review/replay.svelte';
import { Review } from './review/review.svelte';
import { settings } from './settings/settings.svelte';
import { Study } from './study.svelte';
import { planFor, puzzleRating } from './train/plan';
import { ratingAt, Sprint, SPRINTS } from './train/sprint.svelte';
import { Trainer, type Training } from './train/trainer.svelte';
import { notices } from './ui/notices.svelte';
import { tasks } from './ui/tasks.svelte';

/** Things to solve, fetched at a time. */
const BATCH = 20;
/** Small, because each batch is harder than the last. */
const SPRINT_BATCH = 5;
/** Centipawns. Engines see some advantage in most drawn endgames. */
const DRAWN = 150;

export type Page =
  | 'home'
  | 'board'
  | 'editor'
  | 'picture'
  | 'learn'
  | 'course'
  | 'train'
  | 'vision'
  | 'clock'
  | 'games'
  | 'accounts'
  | 'prepare'
  | 'engines'
  | 'downloads';
export type DialogName = 'play' | 'settings' | 'setup' | 'welcome' | 'search';
export type LearnTab = 'today' | 'openings' | 'puzzles' | 'endgames' | 'mistakes';
export type DownloadsTab = 'databases' | 'openings' | 'puzzles' | 'pictures';

/** On a phone. They need a way back. */
const PAGES_WITHOUT_MENU: Page[] = [
  'board',
  'editor',
  'picture',
  'course',
  'train',
  'vision',
  'clock',
];

/** Everything that is open, and how to get from one thing to the next. */
export class Desk {
  readonly study = new Study(() => this.demo.stop());
  readonly analysis = new Analysis((fen, found) => this.study.recordEval(fen, found));
  readonly game = new Game(this.study);
  /** The line to a player with another device. */
  readonly nearby: Nearby = new Nearby(() => collection.person?.name ?? '', {
    // A new guest waits for `startGame`, because everybody in the network can join.
    welcome: async () => this.#isNearby && this.game.goOn(),
    hear: (wish) => this.game.hear(wish),
    follow: async (state) => {
      const versus = { kind: 'nearby' as const, line: this.nearby, name: state.name };
      const match = { versus, you: state.you, fen: state.fen ?? undefined, id: state.game };
      if (this.game.isSame(state) || (await this.#startMatch(match))) await this.game.follow(state);
    },
    pause: () => {
      if (this.#isNearby) this.game.pause();
      return this.#isNearby && this.game.isPlaying;
    },
  });
  readonly review = new Review(this.study);
  readonly replay = new Replay(this.study);
  readonly demo = new Demo();
  readonly trainer = new Trainer();
  /** Here, so it is still paused when you come back to its page. */
  readonly clock = new TableClock();

  page = $state<Page>('home');
  dialog = $state<DialogName>();
  /** The panels next to the board, the ones shown last first. */
  recent = $state.raw<PanelId[]>([]);
  learnTab = $state<LearnTab>('today');
  downloadsTab = $state<DownloadsTab>('databases');
  isFlipped = $state(false);
  /** The opening you are learning. */
  course = $state.raw<Course>();
  /** The position you play out now, and the list it is from. */
  drill = $state.raw<Drill>();
  drills: Drill[] = [];
  vision = $state<'coordinates' | 'vision'>('coordinates');
  /** The last page with a menu, to go back to from a board. */
  #from: Page = 'home';
  #isFromCourse = false;
  #isFromBoard = false;
  /** What the dialog to play shows. */
  versus = $state<Versus['kind']>('bot');
  /** Where the next game starts, if not at the usual start. */
  #start: string | undefined;
  /** What the editor starts with, if not with the open game. */
  drawn: string | undefined;
  /** `drawn` is from a picture. */
  #isRead = false;
  /** What the editor had when a picture was opened from there. */
  #edited: string | undefined;
  /** What to look for when settings or games open. */
  settingsQuery = $state('');
  gamesQuery = $state.raw<Partial<GameQuery>>();
  /** Who you prepare against. */
  rival = $state<number>();
  /** The openings panel shows the games of this person. */
  explored = $state<number>();

  /** The side the open game is a repertoire for. */
  readonly repertoire = $derived.by((): Color | undefined => {
    const side = this.study.headers.Repertoire;
    return side === 'white' || side === 'black' ? side : undefined;
  });
  readonly yourSide = $derived<Color | undefined>(
    this.game.isOpen && !this.game.isShared
      ? this.game.you
      : (this.repertoire ?? collection.yourSide(this.study.headers)),
  );
  /** The side at the bottom of the board. */
  readonly orientation = $derived.by((): Color => {
    const { isOn, color } = this.replay;
    const { game } = this;
    const isTurning = game.isShared && game.isPlaying && settings.values.friendBoard === 'turn';
    const usual = isTurning ? game.turn : (this.yourSide ?? settings.values.bottom);
    const bottom = isOn ? color : usual;
    return this.isFlipped === (bottom === 'white') ? 'black' : 'white';
  });

  /** The engine to play against. The one that analyses, unless you chose another. */
  readonly opponent = $derived(
    this.analysis.list?.engines.find(({ id }) => id === settings.values.botOpponent) ??
      this.analysis.active,
  );

  /** The open game came from an account or a database. */
  readonly isCollected = $derived(!this.study.name && this.study.nodes.size > 1);

  /** The first key move after the one you are at. */
  readonly nextMoment = $derived.by(() => {
    const { moves, moments } = this.review.report;
    const { path } = this.study;
    const at = moves.findLastIndex(({ node }) => path.has(node.id));
    return moments.find((moment) => moves.indexOf(moment) > at);
  });

  show = (panel: PanelId) => {
    this.recent = [panel, ...this.recent.filter((id) => id !== panel)];
  };

  /** Forward or back in whatever the board shows. */
  step = (by: 1 | -1) => {
    if (this.page === 'course') this.course?.step(by);
    else if (this.demo.isOn) this.demo.step(by);
    else if (by > 0) this.study.forward();
    else this.study.back();
  };

  toNextMoment(fromStart = false) {
    const moment = fromStart ? this.review.report.moments[0] : this.nextMoment;
    if (moment) void this.study.select(moment.node.id, true);
  }

  go(page: Page) {
    if (page !== 'train') this.trainer.stop();
    if (!PAGES_WITHOUT_MENU.includes(page)) this.#from = page;
    this.gamesQuery = undefined;
    this.page = page;
  }

  /** Back to where this page was opened. */
  leave = () => {
    if (this.page === 'train' && this.#isFromCourse) this.go('course');
    else if (this.page === 'course') this.learn('openings');
    else if (this.page === 'editor' && this.#isRead) this.go('picture');
    else if (this.page === 'editor') this.go(this.#isFromBoard ? 'board' : this.#from);
    else if (this.page === 'picture' && this.#edited) this.#edit(this.#edited);
    else this.go(PAGES_WITHOUT_MENU.includes(this.page) ? this.#from : 'home');
  };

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
    this.explored = undefined;
    this.isFlipped = false;
    if (!(await this.study.open(load))) return false;
    this.show(this.repertoire ? 'repertoire' : 'moves');
    this.page = 'board';
    return true;
  }

  openSaved = (name: string) => this.open(() => api.openGame(name));

  openNew = () => this.open(() => api.newGame());

  /** Any position, with moves already played. */
  openFrom = (fen?: string, line?: string[]) => this.open(() => api.newGame(fen, line));

  prepare(rival?: number) {
    this.rival = rival;
    this.go('prepare');
  }

  /** A line of an opponent, with your side at the bottom and their games beside it. */
  async follow(rival: number, side: Color, line: string[]) {
    if (!(await this.openFrom(undefined, line))) return;
    this.isFlipped = this.orientation !== side;
    this.explored = rival;
    this.show('openings');
  }

  /** Sets up a position, from the one you are looking at. */
  setUp = () => {
    if (this.page !== 'editor') this.#isFromBoard = this.page === 'board';
    this.#edit();
  };

  /** Reads a picture into the editor. `fen`: what the editor has now, to come back to. */
  readPicture = (fen?: string) => {
    if (!fen) this.#isFromBoard = false;
    this.#edited = fen;
    this.go('picture');
  };

  /** Sets up what was read from a picture. */
  correct(placement: string) {
    // The editor drops the castling that the pieces do not allow.
    this.#edit(`${placement} w KQkq`, true);
  }

  #edit(drawn?: string, isRead = false) {
    this.drawn = drawn;
    this.#isRead = isRead;
    this.go('editor');
  }

  /** From an account or a database. Your own games are reviewed at once. `at`: moves to skip. */
  async openFound(id: number, at?: number | null): Promise<boolean> {
    if (!(await this.open(() => api.openCollected(id)))) return false;
    const node = at ? lineThrough(this.study.nodes, 0)[at - 1] : undefined;
    if (node) await this.study.select(node.id, false);
    if (this.yourSide) {
      this.show('report');
      if (settings.values.reviewAuto !== 'off' && this.analysis.active) void this.report();
    }
    return true;
  }

  /** Many games in one map. */
  openMerged = (games: FoundGame[]) =>
    this.open(() => api.mergeCollected(games.map(({ id }) => id)));

  /** During a game, this is the game. */
  analyse() {
    if (this.game.isPlaying) this.go('board');
    else this.analyseGame();
  }

  play(fen?: string) {
    this.#start = fen;
    if (this.game.isPlaying && !fen) this.go('board');
    else this.dialog = 'play';
  }

  /** Also during a game. */
  playNew = () => {
    this.#start = undefined;
    this.dialog = 'play';
  };

  startGame = () => {
    const versus: Record<Versus['kind'], Versus> = {
      bot: { kind: 'bot', engine: this.opponent, strength: chosenStrength(settings.values) },
      friend: { kind: 'friend' },
      nearby: { kind: 'nearby', line: this.nearby, name: this.nearby.guest },
    };
    return this.#startMatch({ versus: versus[this.versus], fen: this.#start });
  };

  /** A person at your level, or the strength you chose. */
  get #fairStrength(): Strength {
    const { values } = settings;
    return people.isInstalled
      ? { kind: 'person', value: values.yourRating }
      : chosenStrength(values);
  }

  /** Goes on from the end of an opening. */
  playOn({ side, path }: Exercise) {
    return this.#startMatch({
      versus: { kind: 'bot', engine: this.analysis.active, strength: this.#fairStrength },
      you: side,
      opening: path,
    });
  }

  async #startMatch(match: Match): Promise<boolean> {
    this.dialog = undefined;
    this.#clear(match.versus.kind === 'nearby');
    this.isFlipped = false;
    if (!(await this.game.start(match))) return false;
    this.page = 'board';
    return true;
  }

  async startDrill(drill: Drill, drills = this.drills) {
    const engine = this.analysis.active;
    if (!engine) return (this.dialog = 'setup');
    const you = sideOf(drill);
    const ondrill = (winner: Color | 'draw') => {
      const answer = { kind: 'endgame' as const, key: drill.id, correct: isSolved(drill, winner) };
      const retention = settings.values.retention / 100;
      void notices.attempt(() => api.recordAnswer({ ...answer, retention }));
    };
    const { fen } = drill;
    const strength: Strength = drill.isYours ? this.#fairStrength : { kind: 'full' };
    const versus: Versus = { kind: 'bot', engine, strength };
    if (!(await this.#startMatch({ versus, you, fen, ondrill }))) return;
    this.drill = drill;
    this.drills = drills;
  }

  /** An engine never offers a draw, so the score decides. */
  async claimDraw() {
    const { drill, game, study } = this;
    const { current, session } = study;
    if (!drill || !current) return;
    const found = await notices.attempt(() =>
      api.evaluate(current.fen, settings.values.reportTime),
    );
    if (session !== study.session || !game.isPlaying || study.current !== current) return;
    const score = found?.score;
    const isHeld =
      score?.kind === 'centipawns' && (game.you === 'white' ? score.value : -score.value) > -DRAWN;
    if (isHeld) await game.agreeDraw();
    else notices.tell(t('The engine still sees a way to win. Play on.'));
  }

  learn(tab: LearnTab) {
    this.learnTab = tab;
    this.go('learn');
  }

  learnOpening(opening: Opening, variation?: string) {
    this.course = new Course(opening, variation);
    this.isFlipped = false;
    this.go('course');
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
      this.solve({ title: t('Daily training'), exercises: session.exercises });
    } else this.learn('today');
  }

  solve(training: Training) {
    if (!training.exercises.length) return notices.tell(t('Nothing found to practise.'));
    this.isFlipped = false;
    this.#isFromCourse = this.page === 'course';
    this.go('train');
    void this.trainer.start(training);
  }

  /** Puzzles at your level, for as long as you like. `first` comes before the others. */
  async puzzles(themes: string[] = [], first: Exercise[] = []) {
    const more = () => api.themePuzzles(themes, puzzleRating(settings.values), BATCH);
    const exercises = await notices.attempt(more);
    if (!exercises) return;
    const keys = new Set(first.map(({ key }) => key));
    const rest = exercises.filter(({ key }) => !keys.has(key));
    this.solve({ title: t('Puzzles'), exercises: [...first, ...rest], more });
  }

  /** As many puzzles as you can, each harder than the last. */
  async sprint(mode: SprintMode) {
    const seen = new Set<string>();
    const more = async () => {
      const found = await api.themePuzzles([], ratingAt(seen.size), SPRINT_BATCH);
      const fresh = found.filter(({ key }) => !seen.has(key));
      for (const { key } of fresh) seen.add(key);
      return fresh.sort((a, b) => (a.rating ?? 0) - (b.rating ?? 0));
    };
    const exercises = await notices.attempt(more);
    if (exercises)
      this.solve({ title: t(SPRINTS[mode].name), exercises, more, sprint: new Sprint(mode) });
  }

  see(mode: 'coordinates' | 'vision') {
    this.vision = mode;
    this.go('vision');
  }

  async guessMaster() {
    const exercises = await notices.attempt(api.masterGame);
    if (!exercises) return;
    this.solve({ title: t('Guess the master’s move'), exercises, more: api.masterGame });
  }

  /** Failed puzzles or mistakes, before they are due. */
  async practise(kind: 'puzzle' | 'mistake') {
    const exercises = await notices.attempt(() => api.practise(kind, BATCH));
    const title = kind === 'puzzle' ? t('Failed puzzles') : t('My mistakes');
    if (exercises) this.solve({ title, exercises });
  }

  /** Plays a move the repertoire has no answer to, so you can add one. */
  async answer(fen: string, san: string) {
    const node = this.study.nodeAt(fen);
    if (!node) return;
    await this.study.select(node.id, false);
    if (await this.study.type(san)) notices.tell(t('Now play your answer.'));
  }

  /** Leaves the bot game but keeps its moves on the board. */
  analyseGame() {
    this.game.leave();
    this.nearby.leave();
    this.go('board');
    if (!this.drill) return;
    this.drill = undefined;
    // From here on it is a game like any other.
    void this.study.keep();
  }

  /** Returns whether the game is now reviewed. */
  async report(isNew = false): Promise<boolean> {
    this.show('report');
    if (this.review.isComplete && !isNew) return true;
    if (!this.analysis.active) this.dialog = 'setup';
    else if (!this.review.isEmpty) return this.review.run(isNew);
    return false;
  }

  /** Plays out what happens after a bad move. */
  showWhy() {
    const node = this.study.current;
    const found = node && this.study.evalOf(node);
    if (node && found?.moves.length)
      return this.demo.show(t('After {move}', { move: node.san }), node, found.moves);
  }

  showBest() {
    const node = this.study.current;
    const from = this.study.nodes.get(node?.parent ?? -1) ?? node;
    const found = from && this.study.evalOf(from);
    if (from && found?.moves.length) return this.demo.show(t('Best line'), from, found.moves);
  }

  /** Keeps the line that was shown as a side line. */
  async addDemo() {
    const { from, line } = this.demo;
    this.demo.stop();
    if (!from) return;
    await this.study.select(from.id, false);
    await this.study.edit([{ kind: 'play', node: from.id, moves: line }]);
  }

  /** Adds the best moves for one side from here on, and what people at your rating reply. */
  async grow(side: Color) {
    const { study } = this;
    const node = study.current;
    if (!node) return;
    if (!this.analysis.active) return (this.dialog = 'setup');
    if (!people.isInstalled) {
      const action = { label: t('Get it'), run: () => this.go('engines') };
      return notices.tell(t('This needs the model of how people play.'), action);
    }
    const { reportTime, yourRating, mapGrow } = settings.values;
    const judge = async (fen: string) => {
      const found = await api.evaluate(fen, reportTime);
      // Any error ends a stopped task quietly.
      if (tasks.of('grow')?.isStopping) throw new Error('Stopped.');
      if (found) study.recordEval(fen, found);
      return found;
    };
    const lines = await notices.attempt(() =>
      tasks.run('grow', t('Exploring'), (report) =>
        grow(
          node.fen,
          side,
          mapGrow,
          {
            judge,
            guess: (fen) => api.guessMoves(fen, yourRating),
            play: async (fen, uci) => (await api.tryMove(fen, uci)).fen,
          },
          (count) => report(count / mapGrow, t('{at} of {total}', { at: count, total: mapGrow })),
        ),
      ),
    );
    if (!this.review.progress) void notices.attempt(api.stopJudge);
    if (!lines) return;
    const before = study.nodes.size;
    const edits = lines.map((moves) => ({ kind: 'play' as const, node: node.id, moves }));
    if (!(await study.edit(edits, false))) return;
    const added = study.nodes.size - before;
    if (!added) return notices.tell(t('Nothing new to add here.'));
    const undo = { label: t('Undo'), run: () => void study.undo() };
    notices.tell(t('Added {n} moves.', { n: added }), undo);
  }

  nameOf(side: Color): string {
    // The game itself gets its names with the first move.
    if (this.game.isShared) return t(sideName(side));
    if (this.game.isOpen) {
      return side === this.game.you
        ? (collection.person?.name ?? t('You'))
        : showName(this.game.opponent);
    }
    const name = this.study.headers[side === 'white' ? 'White' : 'Black'];
    return name && name !== '?' ? showName(name) : t(side === 'white' ? 'White' : 'Black');
  }

  /** What the game says about a player, such as `GM` and `2830`. */
  standingOf(side: Color): { title?: string; rating?: string } {
    const { headers } = this.study;
    const [title, rating] =
      side === 'white'
        ? [headers.WhiteTitle, headers.WhiteElo]
        : [headers.BlackTitle, headers.BlackElo];
    // Files write `?`, `-` or `0` for unknown.
    return {
      title: /^[A-Z]{2,3}$/.test(title ?? '') ? title : undefined,
      rating: /^[1-9]\d*$/.test(rating ?? '') ? rating : undefined,
    };
  }

  replayMistakes(color: Color) {
    const mistakes = this.review.report.moves.filter(
      ({ color: mover, verdict }) => mover === color && verdict && isBlunt(verdict.label),
    );
    if (!mistakes.length) return notices.tell(t('No mistakes to replay in this game.'));
    this.retry(mistakes, color);
  }

  /** Lets you find a better move. */
  retry(mistakes: Reviewed[], color: Color) {
    this.demo.stop();
    this.replay.start(mistakes, color);
  }

  /** Opens one of your games, finds your mistakes and lets you replay them. */
  async learnFrom(id: number, color: Color) {
    if (!(await this.openFound(id))) return;
    const { session } = this.study;
    if ((await this.report()) && session === this.study.session) this.replayMistakes(color);
  }

  get #isNearby(): boolean {
    return this.game.isOpen && this.game.kind === 'nearby';
  }

  #clear(keepsLine = false) {
    this.trainer.stop();
    this.demo.stop();
    this.replay.stop();
    if (this.review.progress) this.review.stop();
    tasks.stop('grow');
    this.game.leave();
    if (!keepsLine) this.nearby.leave();
    this.drill = undefined;
  }
}

export const [getDesk, setDesk] = createContext<Desk>();
