import * as api from '../api';
import type { Color, Edit, InstalledEngine, Strength } from '../api';
import { play } from '../board/sound';
import { lineThrough } from '../map/lines';
import { turnOf } from '../moves/notation';
import type { Values } from '../settings/definitions';
import { settings } from '../settings/settings.svelte';
import type { Study } from '../study.svelte';
import { notices } from '../ui/notices.svelte';
import { chosenClock, Clock, thinkingTime } from './clock';
import { describeEnding, ENDINGS, RESULTS, type Winner } from './endings';

const TICK = 100;
/** An instant reply feels like a glitch. */
const SHORTEST_THINK = 400;
/** When your clock warns you, in milliseconds. */
const LOW = 10_000;
/** Seconds, so the last move is heard first. */
const AFTER_MOVE = 0.35;

const other = (color: Color): Color => (color === 'white' ? 'black' : 'white');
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
  | { kind: 'friend' };

export interface Match {
  versus: Versus;
  you?: Color;
  /** Where it starts. The usual start if missing. */
  fen?: string;
  /** Moves that are already played, as UCI. */
  opening?: string[];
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
  readonly #study: Study;
  #clock: Clock | undefined;
  #timer: ReturnType<typeof setInterval> | undefined;
  #isWarned = false;
  #ondrill: Match['ondrill'];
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

  /** You are looking at the last move, not an earlier one. */
  readonly #isAtTip = $derived.by(() => this.#study.currentId === this.#tip);
  readonly isYourTurn = $derived.by(() => {
    const { current } = this.#study;
    const isReady = this.isPlaying && this.#isAtTip && !this.isThinking;
    return isReady && current !== undefined && (this.isShared || this.turn === this.you);
  });

  /** Which pieces you may touch now. With premoves, also while the bot thinks. */
  get movable(): Color | undefined {
    if (this.isShared) return this.isYourTurn ? this.turn : undefined;
    const canPremove = this.isPlaying && this.#isAtTip && settings.values.premoves;
    return this.isYourTurn || canPremove ? this.you : undefined;
  }

  /** Returns whether the game started. */
  async start({ versus, you, fen, opening = [], ondrill }: Match): Promise<boolean> {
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
    this.outcome = undefined;
    this.winner = undefined;
    this.#ondrill = ondrill;
    this.time = undefined;
    this.#clock = undefined;
    this.#isWarned = false;
    this.isOpen = true;
    if (opening.length) await this.#move({ kind: 'play', node: 0, moves: opening });
    const clock = ondrill ? undefined : chosenClock(values);
    this.#clock = clock && new Clock(...clock);
    if (this.#clock) {
      this.#clock.start(this.turn, performance.now());
      this.#timer = setInterval(() => this.#tick(), TICK);
      this.#tick();
    }
    if (this.turn !== this.you) void this.#think();
    return true;
  }

  async play(uci: string) {
    if (!this.isYourTurn) return this.#study.refresh();
    if (await this.#move({ kind: 'play', node: this.#tip, moves: [uci] })) await this.#think();
    else this.#study.refresh();
  }

  async type(text: string) {
    if (!this.isYourTurn) return;
    if (await this.#move({ kind: 'type', node: this.#tip, text })) await this.#think();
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
    const loser = this.isShared ? this.turn : this.you;
    const text = this.isShared ? `${sideName(loser)} resigned` : 'You resigned';
    return this.#finish(other(loser), text, 'by resignation');
  };

  agreeDraw = () => this.#finish('draw', 'Draw');

  /** Ends the game if it is still going, and frees the board. */
  leave() {
    this.#turn += 1;
    clearInterval(this.#timer);
    if (this.isOpen && this.kind === 'bot') void notices.attempt(api.stopBot);
    this.isOpen = false;
    this.isThinking = false;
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
      // You may be looking at an earlier move.
      await this.#study.select(this.#tip, false);
      await this.#move({ kind: 'play', node: this.#tip, moves: [uci] });
    } else {
      await this.#finish('draw', 'The bot could not move');
    }
  }

  /** Returns whether the game goes on. */
  async #move(move: Edit): Promise<boolean> {
    // Names come with the first move, because the saved game is named after them.
    const headers = this.#tip === 0 ? this.#headers() : [];
    if (!(await this.#study.edit([...headers, move]))) return false;
    this.#clock?.press(performance.now());
    const ending = this.#study.position?.ending;
    if (!ending) return true;
    const { winner, reason } = ENDINGS[ending];
    const result = winner === 'draw' ? 'Draw' : winner === this.you ? 'You won' : 'You lost';
    await this.#finish(winner, this.isShared ? describeEnding(ending) : `${result} ${reason}`);
    return false;
  }

  #headers(): Edit[] {
    const names = this.isShared
      ? { white: 'White', black: 'Black' }
      : { [this.you]: 'You', [other(this.you)]: this.opponent };
    const today = new Date().toLocaleDateString('sv').replaceAll('-', '.');
    const Event = this.kind === 'bot' ? 'Bot game' : 'Casual game';
    const headers = { Event, Date: today, White: names.white!, Black: names.black! };
    return Object.entries(headers).map(([name, value]) => ({ kind: 'header', name, value }));
  }

  /** `reason`: what the last position does not show. */
  async #finish(winner: Winner, outcome: string, reason?: string) {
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
    if (this.#tip === 0) return;
    const headers: Edit[] = [{ kind: 'header', name: 'Result', value: RESULTS[winner] }];
    if (reason && winner !== 'draw') {
      const yours = winner === this.you ? 'You' : this.opponent;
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
    if (!flagged) {
      const watched = this.isShared ? this.turn : this.you;
      if (this.time[watched] < LOW && !this.#isWarned) void play('low');
      this.#isWarned ||= this.time[watched] < LOW;
      return;
    }
    const isYours = !this.isShared && flagged === this.you;
    void play(isYours ? 'lose' : 'win');
    const loser = this.isShared ? sideName(flagged) : 'The bot';
    const text = isYours ? 'You ran out of time' : `${loser} ran out of time`;
    void this.#finish(other(flagged), text, 'on time');
  }
}

function nameOf(versus: Versus): string {
  if (versus.kind === 'friend') return 'a friend';
  const { engine, strength } = versus;
  const name = strength.kind === 'person' ? 'Maia' : (engine?.name ?? 'Bot');
  const hasRating = strength.kind === 'person' || strength.kind === 'elo';
  return hasRating ? `${name} (${strength.value})` : name;
}
