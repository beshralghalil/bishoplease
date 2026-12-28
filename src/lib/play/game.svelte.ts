import * as api from '../api';
import type { Color, Edit, InstalledEngine, Strength } from '../api';
import { play } from '../board/sound';
import { t } from '../language/language.svelte';
import { lineThrough } from '../map/lines';
import { turnOf } from '../moves/notation';
import type { Values } from '../settings/definitions';
import { settings } from '../settings/settings.svelte';
import type { Study } from '../study.svelte';
import { notices } from '../ui/notices.svelte';
import { chosenClock, Clock, thinkingTime } from './clock';
import { ENDINGS, RESULTS, type Winner } from './endings';

const TICK = 100;
/** An instant reply feels like a glitch. */
const SHORTEST_THINK = 400;
/** When your clock warns you, in milliseconds. */
const LOW = 10_000;
/** Seconds, so the last move is heard first. */
const AFTER_MOVE = 0.35;

const other = (color: Color): Color => (color === 'white' ? 'black' : 'white');

export function chosenStrength({ botOpponent, botStrength, botElo, botPerson }: Values): Strength {
  if (botOpponent === 'person') return { kind: 'person', value: botPerson };
  if (botStrength === 'full') return { kind: 'full' };
  if (botStrength === 'elo') return { kind: 'elo', value: botElo };
  return { kind: 'beginner', value: Number(botStrength.at(-1)) };
}

export interface Match {
  /** Not needed against a person. */
  engine: InstalledEngine | undefined;
  strength: Strength;
  you?: Color;
  /** Where it starts. The usual start if missing. */
  fen?: string;
  /** Moves that are already played, as UCI. */
  opening?: string[];
  /** Has no clock, and is not saved. Hears who won. */
  ondrill?: (winner: Winner) => void;
}

/** A game against a bot. The moves live in the study, like any other game. */
export class BotGame {
  /** Also true after the end, until you leave. */
  isOpen = $state(false);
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
  /** The last move. A bot game has no side lines. */
  readonly #tip = $derived.by(() => lineThrough(this.#study.nodes, 0).at(-1)?.id ?? 0);

  readonly isPlaying = $derived(this.isOpen && this.outcome === undefined);

  constructor(study: Study) {
    this.#study = study;
  }

  /** You are looking at the last move, not an earlier one. */
  readonly #isAtTip = $derived.by(() => this.#study.currentId === this.#tip);
  readonly isYourTurn = $derived.by(() => {
    const { current } = this.#study;
    const isReady = this.isPlaying && this.#isAtTip && !this.isThinking;
    return isReady && current !== undefined && turnOf(current.fen) === this.you;
  });

  /** Which pieces you may touch now. With premoves, also while the bot thinks. */
  get movable(): Color | undefined {
    const canPremove = this.isPlaying && this.#isAtTip && settings.values.premoves;
    return this.isYourTurn || canPremove ? this.you : undefined;
  }

  /** Returns whether the game started. */
  async start({ engine, strength, you, fen, opening = [], ondrill }: Match): Promise<boolean> {
    this.leave();
    const { values } = settings;
    const started = await notices.attempt(async () => {
      if (strength.kind === 'person') await api.startPerson(strength.value);
      else await api.startBot(engine?.id ?? '', strength);
      return true;
    });
    const load = () => (ondrill && fen ? api.newDrill(fen) : api.newGame(fen));
    if (!started || !(await this.#study.open(load))) return false;

    const random = Math.random() < 0.5 ? 'white' : 'black';
    this.you = you ?? (values.botColor === 'random' ? random : values.botColor);
    const name = strength.kind === 'person' ? 'Maia' : (engine?.name ?? 'Bot');
    const hasRating = strength.kind === 'person' || strength.kind === 'elo';
    this.opponent = hasRating ? `${name} (${strength.value})` : name;
    this.outcome = undefined;
    this.winner = undefined;
    this.#ondrill = ondrill;
    this.time = undefined;
    this.#clock = undefined;
    this.#isWarned = false;
    this.isOpen = true;
    if (opening.length) await this.#move({ kind: 'play', node: 0, moves: opening });
    const turn = turnOf(this.#study.nodes.get(this.#tip)?.fen ?? '');
    const clock = ondrill ? undefined : chosenClock(values);
    this.#clock = clock && new Clock(...clock);
    if (this.#clock) {
      this.#clock.start(turn, performance.now());
      this.#timer = setInterval(() => this.#tick(), TICK);
      this.#tick();
    }
    if (turn !== this.you) void this.#think();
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

  /** Removes your last move and the reply to it. */
  async takeBack() {
    const { nodes } = this.#study;
    let node = nodes.get(this.#tip);
    // The side to move after a move is the one that did not play it.
    while (node && (node.parent === null || turnOf(node.fen) === this.you)) {
      if (node.parent === null) return;
      node = nodes.get(node.parent);
    }
    if (!node || node.parent === null) return;
    this.#turn += 1;
    this.isThinking = false;
    const { parent } = node;
    await this.#study.edit([{ kind: 'delete', node: node.id }]);
    await this.#study.select(parent, false);
    this.#clock?.start(this.you, performance.now());
  }

  resign = () => this.#finish(other(this.you), t('You resigned'), 'by resignation');

  agreeDraw = () => this.#finish('draw', t('Draw'));

  /** Ends the game if it is still going, and frees the board. */
  leave() {
    this.#turn += 1;
    clearInterval(this.#timer);
    if (this.isOpen) void notices.attempt(api.stopBot);
    this.isOpen = false;
    this.isThinking = false;
  }

  async #think() {
    const turn = ++this.#turn;
    const fen = this.#study.nodes.get(this.#tip)?.fen;
    if (!fen || !this.isPlaying) return;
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
      await this.#finish('draw', t('The bot could not move'));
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
    await this.#finish(winner, `${t(result)} ${t(reason)}`);
    return false;
  }

  #headers(): Edit[] {
    const names = { [this.you]: 'You', [other(this.you)]: this.opponent };
    const today = new Date().toLocaleDateString('sv').replaceAll('-', '.');
    const headers = { Event: 'Bot game', Date: today, White: names.white!, Black: names.black! };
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
      const name = winner === this.you ? 'You' : this.opponent;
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
      if (this.time[this.you] < LOW && !this.#isWarned) void play('low');
      this.#isWarned ||= this.time[this.you] < LOW;
      return;
    }
    void play(flagged === this.you ? 'lose' : 'win');
    const text = flagged === this.you ? t('You ran out of time') : t('The bot ran out of time');
    void this.#finish(other(flagged), text, 'on time');
  }
}
