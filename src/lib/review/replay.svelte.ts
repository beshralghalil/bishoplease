import * as api from '../api';
import type { Color, Eval, MoveNode, Played } from '../api';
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
  /** The last move you tried, and what it gives away once that is known. */
  tried = $state.raw<Played & { drop?: number; atLeast?: boolean }>();
  isOn = $state(false);
  readonly #study: Study;
  /** What the engine says about the position, with the next best moves. */
  #before: Promise<Eval | undefined> = Promise.resolve(undefined);
  #isReading = false;

  readonly mistake = $derived(this.mistakes[this.at]);
  /** The move you tried, right or wrong. */
  readonly node = $derived.by((): MoveNode | undefined => {
    const from = this.#study.current;
    if (this.state !== 'try' && this.state !== 'shown' && from && this.tried)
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
    const before = await this.#before;
    const known = before && knownDrop(played, before);
    if (known) return known;
    const after = await api.evaluate(played.fen, settings.values.reportTime);
    const judged = judge({ ...from, ...played }, before, after ?? undefined);
    return { drop: judged?.drop ?? 0, atLeast: false };
  }

  /** Games from a file lack the next best moves. The engine finds them while you think. */
  async #look(from: MoveNode): Promise<Eval | undefined> {
    const known = this.#study.evalOf(from);
    if (known?.others.length) return known;
    const found = api.judgePosition(from.fen, settings.values.reportTime, false);
    return (await found.catch(() => null)) ?? known;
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
    const from = this.#study.nodes.get(parent ?? -1);
    if (!from) return;
    this.#before = this.#look(from);
    void this.#study.select(from.id, false);
  }
}
