import * as api from '../api';
import type { MoveNode, Played } from '../api';
import { playSound } from '../board/sound';
import { moveNumber } from '../moves/notation';
import { notices } from '../ui/notices.svelte';

const STEP = 1000;
const LONGEST = 6;

/** Plays a line on the board without adding it to the game. */
export class Demo {
  title = $state('');
  #from = $state.raw<MoveNode>();
  #steps = $state.raw<Played[]>([]);
  /** How many moves have been played. */
  #at = $state(0);
  #timer: ReturnType<typeof setInterval> | undefined;

  readonly isOn = $derived(this.#from !== undefined);
  readonly from = $derived(this.#from);
  readonly moves = $derived(
    this.#steps.map(({ san, fen }) => ({ san, color: moveNumber(fen).color })),
  );
  readonly at = $derived(this.#at);
  /** What the board shows. */
  readonly node = $derived<MoveNode | undefined>(
    this.#from && { ...this.#from, ...this.#steps[this.#at - 1], shapes: [] },
  );

  async show(title: string, from: MoveNode, moves: string[]) {
    this.stop();
    const steps = await notices.attempt(() => api.playLine(from.fen, moves.slice(0, LONGEST)));
    if (!steps?.length) return;
    this.title = title;
    this.#steps = steps;
    this.#at = 0;
    this.#from = from;
    this.#timer = setInterval(() => this.#advance(1), STEP);
  }

  /** Taking over by hand stops the show. */
  step(by: 1 | -1) {
    clearInterval(this.#timer);
    this.#advance(by);
  }

  stop() {
    clearInterval(this.#timer);
    this.#from = undefined;
  }

  /** The moves of the line, to add them to the game. */
  get line(): string[] {
    return this.#steps.map(({ uci }) => uci);
  }

  #advance(by: 1 | -1) {
    const at = this.#at + by;
    if (at < 0 || at > this.#steps.length) return clearInterval(this.#timer);
    this.#at = at;
    if (by > 0) playSound(this.#steps[at - 1]?.san ?? '');
  }
}
