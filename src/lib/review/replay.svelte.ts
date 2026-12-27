import * as api from '../api';
import type { Color, MoveNode, Played } from '../api';
import { playSound } from '../board/sound';
import { settings } from '../settings/settings.svelte';
import type { Study } from '../study.svelte';
import { notices } from '../ui/notices.svelte';
import { judge, knownDrop, LIMITS, type Reviewed } from './judge';

type State = 'try' | 'checking' | 'wrong' | 'solved' | 'shown' | 'done';

/** Lets you find a better move where you went wrong. */
export class Replay {
  color = $state<Color>('white');
  mistakes = $state.raw<Reviewed[]>([]);
  at = $state(0);
  state = $state<State>('done');
  solved = $state(0);
  /** The move on the board: the last one you tried, or the one you were shown. */
  tried = $state.raw<Played & { drop?: number; atLeast?: boolean }>();
  isOn = $state(false);
  readonly #study: Study;
  #isReading = false;

  readonly mistake = $derived(this.mistakes[this.at]);
  /** The position after that move. */
  readonly node = $derived.by((): MoveNode | undefined => {
    const from = this.#study.current;
    if (this.state !== 'try' && from && this.tried) return { ...from, ...this.tried, shapes: [] };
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
    if (!mistake || !from || !this.canMove || this.#isReading) return;
    this.#isReading = true;
    const played = await notices.attempt(() => api.tryMove(from.fen, text));
    this.#isReading = false;
    if (this.mistake !== mistake || !this.canMove) return;
    // The board still shows the piece where it was dropped.
    if (!played) return this.#study.refresh();
    this.tried = played;
    this.state = 'checking';
    const found = await notices.attempt(() => this.#dropOf(from, played, mistake));
    if (this.mistake !== mistake || this.state !== 'checking') return;
    if (!found) {
      this.tried = undefined;
      this.state = 'try';
      return;
    }
    this.tried = { ...played, ...found };
    if (found.drop >= LIMITS.inaccuracy) this.state = 'wrong';
    else {
      this.solved += 1;
      this.state = 'solved';
    }
  }

  async #dropOf(from: MoveNode, played: Played, { node, verdict }: Reviewed) {
    if (played.uci === node.uci && verdict) return { drop: verdict.drop, atLeast: false };
    const before = this.#study.evalOf(from);
    const known = before && knownDrop(played, before, settings.values.analyseTries);
    if (known) return known;
    const after = await api.evaluate(played.fen, settings.values.reportTime);
    const judged = judge({ ...from, ...played }, before, after ?? undefined);
    return { drop: judged?.drop ?? 0, atLeast: false };
  }

  retry = () => {
    if (this.state === 'wrong') this.state = 'try';
  };

  /** Plays the best move for you. */
  async giveUp() {
    const { mistake } = this;
    const from = this.#study.nodes.get(mistake?.node.parent ?? -1);
    const best = mistake?.verdict?.best;
    if (!from || !best) return;
    const played = await notices.attempt(() => api.tryMove(from.fen, best));
    if (!played || this.mistake !== mistake || this.state === 'solved') return;
    playSound(played.san);
    this.tried = played;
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
