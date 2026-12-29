import * as api from '../api';
import type { EngineLine, MoveNode } from '../api';
import { Lookup } from '../ui/lookup.svelte';

/** So crossing the panel does not move the pieces. */
const DELAY = 80;

interface Held {
  /** Which engine said it. */
  list: string;
  fen: string;
  lines: EngineLine[];
  line: number;
  /** Which move of the line the board shows. -1 is the position before it. */
  step: number;
}

/** The engine's line under the mouse, shown on the board. Its list stands still meanwhile. */
export class Peek {
  #held = $state.raw<Held>();
  readonly #from: () => MoveNode | undefined;
  readonly #answer: Lookup<{ from: MoveNode; moves: string[] }, MoveNode>;

  /** Only for the position on the board. After a move, nothing is held. */
  readonly held = $derived.by(() =>
    this.#held?.fen === this.#from()?.fen ? this.#held : undefined,
  );
  readonly #question = $derived.by(() => {
    const [from, held] = [this.#from(), this.held];
    const moves = held?.lines[held.line]?.moves.slice(0, held.step + 1);
    return from && moves?.length ? { from, moves } : undefined;
  });
  /** What the board shows. */
  readonly node = $derived.by(() => (this.#question ? this.#answer.answer : undefined));

  /** Create it while a component starts. */
  constructor(from: () => MoveNode | undefined) {
    this.#from = from;
    this.#answer = new Lookup(
      () => this.#question,
      async ({ from, moves }) => {
        const steps = await api.playLine(from.fen, moves);
        return { ...from, ...steps.at(-1), shapes: [] };
      },
      DELAY,
    );
  }

  hold(held: Held) {
    this.#held = held;
  }

  /** Goes along the line. */
  turn(by: 1 | -1) {
    if (this.#held) this.#held = turned(this.#held, by);
  }

  letGo = () => {
    this.#held = undefined;
  };
}

export function turned(held: Held, by: 1 | -1): Held {
  const last = (held.lines[held.line]?.moves.length ?? 0) - 1;
  return { ...held, step: Math.min(Math.max(held.step + by, -1), last) };
}
