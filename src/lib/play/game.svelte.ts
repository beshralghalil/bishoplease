import * as api from '../api';
import type { Color, Edit, InstalledEngine, Strength } from '../api';
import { play } from '../board/sound';
import { showName } from '../games/found';
import { t } from '../language/language.svelte';
import { lineThrough } from '../map/lines';
import { turnOf } from '../moves/notation';
import type { Values } from '../settings/definitions';
import { settings } from '../settings/settings.svelte';
import type { Study } from '../study.svelte';
import { notices } from '../ui/notices.svelte';
import { chosenClock, Clock, thinkingTime } from './clock';
import { describeEnding, ENDINGS, RESULTS, type Winner } from './endings';
import type { Nearby, State, Wish } from './nearby.svelte';

const TICK = 100;
/** An instant reply feels like a glitch. */
const SHORTEST_THINK = 400;
/** When your clock warns you, in milliseconds. */
const LOW = 10_000;
/** Seconds, so the last move is heard first. */
const AFTER_MOVE = 0.35;
/** Of a name from another device. */
const LONGEST_NAME = 40;

const other = (color: Color): Color => (color === 'white' ? 'black' : 'white');
/** For the saved game. Translate it to show it. */
export const sideName = (color: Color) => (color === 'white' ? 'White' : 'Black');

export function chosenStrength({ botOpponent, botStrength, botElo, botPerson }: Values): Strength {
  if (botOpponent === 'person') return { kind: 'person', value: botPerson };
  if (botStrength === 'full') return { kind: 'full' };
  if (botStrength === 'elo') return { kind: 'elo', value: botElo };
  return { kind: 'beginner', value: Number(botStrength.at(-1)) };
}

export type Versus =
  /** The engine is not needed against a person. */
  | { kind: 'bot'; engine: InstalledEngine | undefined; strength: Strength }
  /** Somebody beside you, on the same board. */
  | { kind: 'friend' }
  /** Somebody with another device. */
  | { kind: 'nearby'; line: Nearby; name: string };

/** What the last position does not show. */
type Reason = 'by resignation' | 'on time';

export interface Match {
  versus: Versus;
  you?: Color;
  /** Where it starts. The usual start if missing. */
  fen?: string;
  /** Moves that are already played, as UCI. */
  opening?: string[];
  /** What the host calls this game. */
  id?: number;
  /** Has no clock, and is not saved. Hears who won. */
  ondrill?: (winner: Winner) => void;
}

/** A game that is being played. The moves live in the study, like any other game. */
export class Game {
  /** Also true after the end, until you leave. */
  isOpen = $state(false);
  kind = $state<Versus['kind']>('bot');
  you = $state<Color>('white');
  opponent = $state('');
  isThinking = $state(false);
  outcome = $state<string>();
  winner = $state<Winner>();
  time = $state.raw<Record<Color, number>>();
  /** Who offers a draw to the player with the other device. */
  offer = $state<Color>();
  readonly #study: Study;
  #clock: Clock | undefined;
  #timer: ReturnType<typeof setInterval> | undefined;
  #isWarned = false;
  #ondrill: Match['ondrill'];
  #line = $state.raw<Nearby>();
  /** The same on both devices. */
  #id = 0;
  #fen: string | undefined;
  /** Your move is on its way to the host. */
  #isSent = false;
  #end: State['end'] = null;
  /** Changes whenever an answer the bot is working on no longer matters. */
  #turn = 0;
  /** The last move. There are no side lines. */
  readonly #tip = $derived.by(() => lineThrough(this.#study.nodes, 0).at(-1)?.id ?? 0);
  readonly turn = $derived.by(() => turnOf(this.#study.nodes.get(this.#tip)?.fen ?? ''));

  readonly isPlaying = $derived(this.isOpen && this.outcome === undefined);
  /** Both players move on this board. */
  readonly isShared = $derived(this.isOpen && this.kind === 'friend');

  constructor(study: Study) {
    this.#study = study;
  }

  /** The game itself is on the other device. */
  readonly #isGuest = $derived(this.#line?.role === 'guest');
  /** The other player has a device that cannot be reached now. */
  readonly isCutOff = $derived(this.isPlaying && this.#line?.isConnected === false);

  /** You are looking at the last move, not an earlier one. */
  readonly #isAtTip = $derived.by(() => this.#study.currentId === this.#tip);
  readonly isYourTurn = $derived.by(() => {
    const { current } = this.#study;
    const isReady = this.isPlaying && this.#isAtTip && !this.isThinking && !this.isCutOff;
    return isReady && current !== undefined && (this.isShared || this.turn === this.you);
  });

  /** Which pieces you may touch now. With premoves, also while the bot thinks. */
  get movable(): Color | undefined {
    if (this.isShared) return this.isYourTurn ? this.turn : undefined;
    const canPremove = this.isPlaying && this.#isAtTip && settings.values.premoves;
    return this.isYourTurn || canPremove ? this.you : undefined;
  }

  /** Returns whether the game started. */
  async start({
    versus,
    you,
    fen,
    opening = [],
    id = Date.now(),
    ondrill,
  }: Match): Promise<boolean> {
    this.leave();
    const { values } = settings;
    const started = await notices.attempt(async () => {
      if (versus.kind !== 'bot') return true;
      const { engine, strength } = versus;
      if (strength.kind === 'person') await api.startPerson(strength.value);
      else await api.startBot(engine?.id ?? '', strength);
      return true;
    });
    const load = () => (ondrill && fen ? api.newDrill(fen) : api.newGame(fen));
    if (!started || !(await this.#study.open(load))) return false;

    const random = Math.random() < 0.5 ? 'white' : 'black';
    const chosen = values.botColor === 'random' ? random : values.botColor;
    this.kind = versus.kind;
    this.you = you ?? (versus.kind === 'friend' ? 'white' : chosen);
    this.opponent = nameOf(versus);
    this.#line = versus.kind === 'nearby' ? versus.line : undefined;
    this.#id = id;
    this.#fen = fen;
    this.#isSent = false;
    this.#end = null;
    this.offer = undefined;
    this.outcome = undefined;
    this.winner = undefined;
    this.#ondrill = ondrill;
    this.time = undefined;
    this.#clock = undefined;
    this.#isWarned = false;
    this.isOpen = true;
    if (opening.length) await this.#move({ kind: 'play', node: 0, moves: opening });
    // The host says how much time there is.
    const clock = ondrill || this.#isGuest ? undefined : chosenClock(values);
    this.#clock = clock && new Clock(...clock);
    if (this.#clock) {
      this.#clock.start(this.turn, performance.now());
      this.#timer = setInterval(() => this.#tick(), TICK);
      this.#tick();
    }
    this.#tell();
    if (this.turn !== this.you) void this.#think();
    return true;
  }

  /** For the host: the guest is back. */
  goOn() {
    if (this.isPlaying) this.#clock?.start(this.turn, performance.now());
    this.#tell();
  }

  /** The other device is gone. Nobody loses time for that. */
  pause() {
    this.#clock?.stop(performance.now());
    if (!this.#isSent) return;
    this.#isSent = false;
    this.#study.refresh();
  }

  /** For the host: what the guest wants. */
  async hear(wish: Wish) {
    const guest = other(this.you);
    if (!this.isPlaying) return this.#tell();
    if (wish.kind === 'resign') return this.#lose(guest, 'by resignation');
    if (wish.kind === 'draw') return this.#offerDraw(guest);
    if (wish.kind !== 'move') {
      this.offer = undefined;
    } else if (this.turn === guest && wish.at === this.#moves().length) {
      await this.#catchUp();
      if (await this.#move({ kind: 'play', node: this.#tip, moves: [wish.uci] })) return;
    }
    this.#tell();
  }

  /** For the guest: whether this is the game that is open here. */
  isSame = (state: State) => this.isOpen && this.#id === state.game;

  /** For the guest: how things are. */
  async follow(state: State) {
    const moves = state.moves.slice(this.#moves().length);
    if (moves.length) {
      await this.#catchUp();
      const move: Edit = { kind: 'play', node: this.#tip, moves };
      await this.#study.edit([...(this.#tip === 0 ? this.#headers() : []), move]);
    } else if (this.#isSent) this.#study.refresh();
    this.#isSent = false;
    if (!this.isPlaying) return;
    this.offer = state.offer ?? undefined;
    this.#follow(state.time);
    if (!state.end) return;
    const { winner, reason } = state.end;
    if (reason && winner !== 'draw') await this.#lose(other(winner), reason);
    else await this.#finish(winner, this.#describe(winner));
  }

  /** The clock of the host. This one only shows it. */
  #follow(time: State['time']) {
    clearInterval(this.#timer);
    if (!time) return;
    const [minutes, blackMinutes] = [time.white / 60_000, time.black / 60_000];
    this.#clock = new Clock(minutes, 0, { blackMinutes });
    this.#clock.start(this.turn, performance.now());
    this.#timer = setInterval(() => this.#tick(), TICK);
    this.#tick();
  }

  /**
   * You may be looking at an earlier move. If not, the board stays as it is, because it already
   * shows a move that the host has not confirmed.
   */
  async #catchUp() {
    if (!this.#isAtTip) await this.#study.select(this.#tip, false);
  }

  readonly #moves = () => lineThrough(this.#study.nodes, 0).map(({ uci }) => uci);

  /** Tells the guest how things are. */
  #tell() {
    if (this.#line?.role !== 'host') return;
    const now = performance.now();
    const clock = this.#clock;
    this.#line.send({
      kind: 'state',
      game: this.#id,
      name: this.#line.name,
      you: other(this.you),
      fen: this.#fen ?? null,
      moves: this.#moves(),
      time: clock ? { white: clock.left('white', now), black: clock.left('black', now) } : null,
      offer: this.offer ?? null,
      end: this.#end,
    });
  }

  async play(uci: string) {
    if (!this.isYourTurn || this.#isSent) return this.#study.refresh();
    if (this.#isGuest) return this.#ask(uci);
    if (await this.#move({ kind: 'play', node: this.#tip, moves: [uci] })) await this.#think();
    else this.#study.refresh();
  }

  async type(text: string) {
    if (!this.isYourTurn || this.#isSent) return;
    if (this.#isGuest) {
      const fen = this.#study.current?.fen ?? '';
      const move = await notices.attempt(() => api.tryMove(fen, text));
      if (move) this.#ask(move.uci);
    } else if (await this.#move({ kind: 'type', node: this.#tip, text })) await this.#think();
  }

  /** The board shows it only when the host has it. */
  #ask(uci: string) {
    this.#isSent = true;
    this.#line?.send({ kind: 'move', at: this.#moves().length, uci });
  }

  /** Removes your last move and the reply to it. On a shared board, only the last move. */
  async takeBack() {
    const { nodes } = this.#study;
    let node = nodes.get(this.#tip);
    // The side to move after a move is the one that did not play it.
    while (node && (node.parent === null || (!this.isShared && turnOf(node.fen) === this.you))) {
      if (node.parent === null) return;
      node = nodes.get(node.parent);
    }
    if (!node || node.parent === null) return;
    this.#turn += 1;
    this.isThinking = false;
    const { parent } = node;
    await this.#study.edit([{ kind: 'delete', node: node.id }]);
    await this.#study.select(parent, false);
    this.#clock?.start(this.turn, performance.now());
  }

  resign = () => {
    if (this.#isGuest) this.#line?.send({ kind: 'resign' });
    else void this.#lose(this.isShared ? this.turn : this.you, 'by resignation');
  };

  agreeDraw = () => this.#finish('draw', t('Draw'));

  /** To the player with the other device. Accepts the offer of that one, if there is one. */
  offerDraw = () =>
    this.#isGuest ? this.#line?.send({ kind: 'draw' }) : this.#offerDraw(this.you);

  declineDraw = () => {
    if (this.#isGuest) return this.#line?.send({ kind: 'decline' });
    this.offer = undefined;
    this.#tell();
  };

  #offerDraw(side: Color) {
    if (this.offer === other(side)) return this.agreeDraw();
    this.offer = side;
    this.#tell();
  }

  #lose(side: Color, reason: Reason) {
    const isYours = !this.isShared && side === this.you;
    if (reason === 'on time') void play(isYours ? 'lose' : 'win');
    const rival = this.kind === 'bot' ? t('The bot') : showName(this.opponent);
    const name = this.isShared ? t(sideName(side)) : rival;
    const [yours, theirs] =
      reason === 'on time'
        ? (['You ran out of time', '{name} ran out of time'] as const)
        : (['You resigned', '{name} resigned'] as const);
    return this.#finish(other(side), isYours ? t(yours) : t(theirs, { name }), reason);
  }

  /** Ends the game if it is still going, and frees the board. */
  leave() {
    // Somebody is waiting for your move.
    if (this.isPlaying && this.#line?.isConnected) {
      if (this.#isGuest) this.resign();
      void this.#lose(this.you, 'by resignation');
    }
    this.#turn += 1;
    clearInterval(this.#timer);
    if (this.isOpen && this.kind === 'bot') void notices.attempt(api.stopBot);
    this.isOpen = false;
    this.isThinking = false;
    this.#line = undefined;
  }

  async #think() {
    const turn = ++this.#turn;
    const fen = this.#study.nodes.get(this.#tip)?.fen;
    if (!fen || !this.isPlaying || this.kind !== 'bot') return;
    this.isThinking = true;
    const bot = other(this.you);
    const time = thinkingTime(this.#clock?.left(bot, performance.now()));
    const wait = new Promise((done) => setTimeout(done, SHORTEST_THINK));
    const uci = await notices.attempt(() => api.botMove(fen, time));
    await wait;
    if (turn !== this.#turn) return;
    this.isThinking = false;
    if (uci) {
      await this.#catchUp();
      await this.#move({ kind: 'play', node: this.#tip, moves: [uci] });
    } else {
      await this.#finish('draw', t('The bot could not move'));
    }
  }

  /** Returns whether the game goes on. */
  async #move(move: Edit): Promise<boolean> {
    // Names come with the first move, because the saved game is named after them.
    const headers = this.#tip === 0 ? this.#headers() : [];
    if (!(await this.#study.edit([...headers, move]))) return false;
    this.#clock?.press(performance.now());
    // Who moves on does not want the draw.
    if (this.offer === this.turn) this.offer = undefined;
    const ending = this.#study.position?.ending;
    if (ending) {
      const { winner } = ENDINGS[ending];
      await this.#finish(winner, this.#describe(winner));
      return false;
    }
    this.#tell();
    return true;
  }

  /** How a game ended that nobody gave up. */
  #describe(winner: Winner): string {
    const { ending } = this.#study;
    if (!ending) return t('Draw');
    if (this.isShared) return describeEnding(ending);
    const result = winner === 'draw' ? 'Draw' : winner === this.you ? 'You won' : 'You lost';
    return `${t(result)} ${t(ENDINGS[ending].reason)}`;
  }

  readonly #yourName = () => this.#line?.name || 'You';

  #headers(): Edit[] {
    const names = this.isShared
      ? { white: 'White', black: 'Black' }
      : { [this.you]: this.#yourName(), [other(this.you)]: this.opponent };
    const today = new Date().toLocaleDateString('sv').replaceAll('-', '.');
    const Event = this.kind === 'bot' ? 'Bot game' : 'Casual game';
    const headers = { Event, Date: today, White: names.white!, Black: names.black! };
    return Object.entries(headers).map(([name, value]) => ({ kind: 'header', name, value }));
  }

  async #finish(winner: Winner, outcome: string, reason?: Reason) {
    if (!this.isPlaying) return;
    this.#turn += 1;
    this.isThinking = false;
    this.outcome = outcome;
    this.winner = winner;
    this.#ondrill?.(winner);
    // Checkmate has its own sound, and you know when you resign.
    if (winner === 'draw') void play('draw', AFTER_MOVE);
    this.#clock?.stop(performance.now());
    clearInterval(this.#timer);
    this.offer = undefined;
    this.#end = { winner, reason: reason ?? null };
    this.#tell();
    if (this.#tip === 0) return;
    const headers: Edit[] = [{ kind: 'header', name: 'Result', value: RESULTS[winner] }];
    if (reason && winner !== 'draw') {
      const yours = winner === this.you ? this.#yourName() : this.opponent;
      const name = this.isShared ? sideName(winner) : yours;
      headers.push({ kind: 'header', name: 'Termination', value: `${name} won ${reason}` });
    }
    await this.#study.edit(headers, false);
  }

  #tick() {
    const now = performance.now();
    if (!this.#clock) return;
    this.time = { white: this.#clock.left('white', now), black: this.#clock.left('black', now) };
    const flagged = this.#clock.flagged(now);
    if (!flagged || this.#isGuest) {
      const watched = this.isShared ? this.turn : this.you;
      if (this.time[watched] < LOW && !this.#isWarned) void play('low');
      this.#isWarned ||= this.time[watched] < LOW;
      return;
    }
    void this.#lose(flagged, 'on time');
  }
}

function nameOf(versus: Versus): string {
  if (versus.kind === 'friend') return 'a friend';
  if (versus.kind === 'nearby') return versus.name.trim().slice(0, LONGEST_NAME) || 'Your opponent';
  const { engine, strength } = versus;
  const name = strength.kind === 'person' ? 'Maia' : (engine?.name ?? 'Bot');
  const hasRating = strength.kind === 'person' || strength.kind === 'elo';
  return hasRating ? `${name} (${strength.value})` : name;
}
