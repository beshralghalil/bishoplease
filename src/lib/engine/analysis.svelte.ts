import * as api from '../api';
import type { AnalysisUpdate, EngineList, Eval, Thinking } from '../api';
import { notices } from '../ui/notices.svelte';

/** The installed engines, and what the active one says about a position. */
export class Analysis {
  list = $state.raw<EngineList>();
  isRunning = $state(false);
  /** The position being analysed. Not the one on the board while showing a threat. */
  target = $state<string>();
  #latest = $state.raw<Thinking>();
  #finished = $state<string>();
  #wanted = '';
  #starting: Promise<void> = Promise.resolve();
  /** What Lichess knows about the position, if you allow the question. */
  #known = $state.raw<Thinking>();
  #cloudPause = 0;
  #startedAt = 0;
  readonly #onEval: (fen: string, found: Eval) => void;
  /** Another engine that looks at the same positions. */
  readonly second: Analysis | undefined;

  readonly isFromCloud = $derived(
    this.#known !== undefined &&
      this.#known.fen === this.target &&
      (this.#latest?.fen !== this.target || this.#latest!.depth < this.#known.depth),
  );
  readonly thinking = $derived.by(() => {
    if (this.isFromCloud) return this.#known;
    return this.#latest?.fen === this.target ? this.#latest : undefined;
  });
  // Short searches can end before `analyse` has returned, so compare here, not on arrival.
  readonly isFinished = $derived(this.#finished !== undefined && this.#finished === this.target);
  readonly active = $derived(
    this.list?.engines.find(({ id }) => id === this.list?.[this.second ? 'active' : 'second']),
  );

  constructor(onEval?: (fen: string, found: Eval) => void) {
    this.#onEval = onEval ?? (() => {});
    if (onEval) this.second = new Analysis();
  }

  /**
   * Reads the list of engines and starts the active one, if there is one.
   * One start at a time, so the newest settings always win.
   */
  start(): Promise<void> {
    this.#starting = this.#starting.then(async () => {
      await this.#restart();
      if (!this.isRunning && this.active?.id === 'computer') await this.#useOwn();
      await this.second?.start();
    });
    return this.#starting;
  }

  async #restart() {
    this.isRunning = false;
    this.#forget();
    this.list = await notices.attempt(api.listEngines);
    if (!this.active) return;
    await notices.attempt(async () => {
      await api.startEngine(!this.second, (update) => this.#hear(update));
      this.isRunning = true;
      this.#startedAt = Date.now();
    });
  }

  /** Away from the computer, a phone goes on with its own engine. */
  async #useOwn() {
    const own = this.list?.engines.find(({ id }) => id !== 'computer');
    if (!own) return;
    await notices.attempt(() => api.useEngine(own.id));
    await this.#restart();
    if (this.isRunning) notices.tell(`Your computer did not answer, so ${own.name} runs here.`);
  }

  /** Phones cut the lines of apps in the background, so this waits until you are back. */
  async #reconnect() {
    while (document.hidden) {
      await new Promise((resolve) =>
        document.addEventListener('visibilitychange', resolve, { once: true }),
      );
    }
    await this.start();
  }

  async look(fen: string, threat: boolean, cloud = false) {
    if (this.second?.isRunning) void this.second.look(fen, threat);
    const wanted = `${fen} ${threat}`;
    if (wanted === this.#wanted) return;
    this.#wanted = wanted;
    this.#finished = undefined;
    const target = await notices.attempt(() => api.analyse(fen, threat, !this.second));
    if (this.#wanted !== wanted) return;
    this.target = target;
    if (cloud && !threat) this.#askCloud(fen, () => this.#wanted === wanted);
  }

  /** Only once you stay at a position, and not for a minute after a failure. */
  #askCloud(fen: string, isWanted: () => boolean) {
    setTimeout(async () => {
      if (!isWanted() || Date.now() < this.#cloudPause) return;
      try {
        const known = await api.cloudAnalysis(fen);
        if (known && isWanted()) this.#take((this.#known = { ...known, fen: this.target ?? fen }));
      } catch {
        this.#cloudPause = Date.now() + 60_000;
      }
    }, 300);
  }

  stop() {
    this.second?.stop();
    if (!this.#wanted) return;
    this.#forget();
    void notices.attempt(() => api.stopAnalysis(!this.second));
  }

  #forget() {
    this.#wanted = '';
    this.target = undefined;
    this.#latest = undefined;
    this.#known = undefined;
    this.#finished = undefined;
  }

  #hear(update: AnalysisUpdate) {
    if (update.kind === 'exited') {
      this.isRunning = false;
      this.#forget();
      if (this.active?.id === 'computer' && Date.now() - this.#startedAt > 5000) {
        return void this.#reconnect();
      }
      notices.fail('The engine stopped unexpectedly. Turn it on again in the Engine panel.');
    } else if (update.kind === 'finished') {
      this.#finished = update.fen;
    } else {
      this.#latest = update;
      this.#take(update);
    }
  }

  #take({ fen, depth, lines: [best, next] }: Thinking) {
    if (best && depth > 0) this.#onEval(fen, { ...best, second: next?.score ?? null, depth });
  }
}
