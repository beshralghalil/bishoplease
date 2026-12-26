import * as api from '../api';
import type { Color, MoveNode, Played } from '../api';
import { settings } from '../settings/settings.svelte';
import type { Study } from '../study.svelte';
import { notices } from '../ui/notices.svelte';
import { judge, LIMITS, type Reviewed } from './judge';

type State = 'try' | 'checking' | 'wrong' | 'solved' | 'shown' | 'done';

/** Lets you find a better move where you went wrong. */
export class Replay {
  color = $state<Color>('white');
  mistakes = $state.raw<Reviewed[]>([]);
  at = $state(0);
  state = $state<State>('done');
  solved = $state(0);
  /** The last move you tried, and what it gives away. */
  tried = $state.raw<Played & { drop: number }>();
  isOn = $state(false);
  readonly #study: Study;

  readonly mistake = $derived(this.mistakes[this.at]);
  /** The move you tried, right or wrong. */
  readonly node = $derived.by((): MoveNode | undefined => {
    const from = this.#study.current;
    if ((this.state === 'solved' || this.state === 'wrong') && from && this.tried)
      return { ...from, ...this.tried, shapes: [] };
  });
  readonly canMove = $derived(this.isOn && this.state === 'try');

  constructor(study: Study) {
    this.#study = study;
  }

  start(mistakes: Reviewed[], color: Color) {
    this.color = color;
    this.mistakes = mistakes;
    this.solved = 0;
    this.isOn = true;
    this.#go(0);
  }

  next = () => this.#go(this.at + 1);

  stop() {
    this.isOn = false;
    void notices.attempt(api.stopJudge);
  }

  /** `text` can be a move from the board or a typed one. */
  async try(text: string) {
    const { mistake } = this;
    const from = this.#study.nodes.get(mistake?.node.parent ?? -1);
    const before = from && this.#study.evalOf(from);
    if (!from || !before || !this.canMove) return;
    this.state = 'checking';
    const answer = await notices.attempt(async () => {
      const played = await api.tryMove(from.fen, text);
      const isKnown = played.uci === before.moves[0];
      const after = isKnown ? before : await api.evaluate(played.fen, settings.values.reportTime);
      const verdict = judge({ ...from, ...played }, before, after ?? undefined);
      return { ...played, drop: verdict?.drop ?? 0 };
    });
    if (this.mistake !== mistake || this.state !== 'checking') return;
    this.tried = answer;
    if (!answer) this.state = 'try';
    else if (answer.drop >= LIMITS.inaccuracy) this.state = 'wrong';
    else {
      this.solved += 1;
      this.state = 'solved';
    }
    // The board still shows the piece where it was dropped.
    this.#study.refresh();
  }

  retry = () => {
    if (this.state === 'wrong') this.state = 'try';
  };

  giveUp() {
    this.state = 'shown';
  }

  #go(index: number) {
    this.at = index;
    this.tried = undefined;
    const parent = this.mistake?.node.parent;
    this.state = parent == null ? 'done' : 'try';
    if (parent != null) void this.#study.select(parent, false);
  }
}
