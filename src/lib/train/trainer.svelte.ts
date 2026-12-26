import * as api from '../api';
import type { Eval, Exercise, MoveNode, NodeState, Played, Step } from '../api';
import { playSound } from '../board/sound';
import { judge, LIMITS } from '../review/judge';
import { settings } from '../settings/settings.svelte';
import { notices } from '../ui/notices.svelte';
import { isYourTurn, looseNode } from './slips';

/**
 * `watch`: the other side moves. `wrong`: the move stays until you retry. `shown`: you were told the move.
 * `solved`: the end of an exercise.
 */
type State = 'watch' | 'try' | 'checking' | 'wrong' | 'shown' | 'solved' | 'done';

const PAUSE = 500;

const wait = (time: number) => new Promise((done) => setTimeout(done, time));

export interface Training {
  title: string;
  exercises: Exercise[];
  /** Gets more when they run out. Without it, failed ones come again at the end. */
  more?: () => Promise<Exercise[]>;
}

/** Asks one exercise after the other: openings, puzzles and mistakes alike. */
export class Trainer {
  #more = $state.raw<Training['more']>();
  title = $state('');
  exercises = $state.raw<Exercise[]>([]);
  at = $state(0);
  state = $state<State>('done');
  /** How many steps are on the board. */
  ply = $state(0);
  /** Exercises without a wrong answer, and with one. */
  solved = $state(0);
  failed = $state(0);
  /** Your last move, when it was not the expected one. */
  tried = $state.raw<Played>();
  node = $state.raw<MoveNode>();
  position = $state.raw<NodeState>();
  /** Where the wrong move was played. */
  #before: { node: MoveNode; position: NodeState } | undefined;
  /** The ones that come again. Their answers no longer count. */
  #again = new Set<number>();
  /** You got something wrong in this exercise, or were told a move. */
  hasFailed = $state(false);
  /** Only the newest exercise may go on. */
  #run = 0;
  #nodes = 0;

  readonly exercise = $derived<Exercise | undefined>(this.exercises[this.at]);
  readonly step = $derived<Step | undefined>(this.exercise?.steps[this.ply]);
  readonly canMove = $derived(this.state === 'try');
  /** Unknown when there are always more. */
  readonly total = $derived(this.#more ? undefined : this.exercises.length);
  readonly isLast = $derived(this.at + 1 === this.total);

  async start({ title, exercises, more }: Training) {
    this.title = title;
    this.exercises = exercises;
    this.#more = more;
    this.#again.clear();
    this.solved = 0;
    this.failed = 0;
    await this.#begin(0);
  }

  stop() {
    if (!this.exercises.length) return;
    this.#run += 1;
    this.exercises = [];
    this.state = 'done';
    void notices.attempt(api.stopJudge);
  }

  next = async () => {
    const { at } = this;
    if (at === this.exercises.length - 1 && this.#more) {
      const run = this.#run;
      const more = (await notices.attempt(this.#more)) ?? [];
      if (run !== this.#run || at !== this.at) return;
      this.exercises = [...this.exercises, ...more];
    }
    await this.#begin(at + 1);
  };

  /** `text` can be a move from the board or a typed one. */
  async try(text: string) {
    const { exercise, step, node, position } = this;
    if (!exercise || !step || !node || !position || !this.canMove) return;
    const run = this.#run;
    this.state = 'checking';
    const answer = await notices.attempt(async () => {
      const played = await api.tryMove(node.fen, text);
      return { played, isRight: await this.#isRight(exercise, step, node, played) };
    });
    if (run !== this.#run) return;
    if (!answer) {
      this.state = 'try';
      // The board still shows the piece where it was dropped.
      this.position = { ...position };
      return;
    }
    const { played, isRight } = answer;
    this.tried = played.uci === step.uci ? undefined : played;
    if (isRight) {
      if (step.key) this.#grade(step.key, true);
      // Any mate or good move ends it. In an opening the line goes on with its own move.
      const isEnd = exercise.kind !== 'opening' && played.uci !== step.uci;
      return isEnd ? this.#finish(played) : this.#goOn();
    }
    this.#fail(step);
    this.#before = { node, position };
    this.#show(played);
    this.state = 'wrong';
  }

  retry = () => {
    if (this.state !== 'wrong' || !this.#before) return;
    const { node, position } = this.#before;
    this.node = node;
    this.position = position;
    this.tried = undefined;
    this.state = 'try';
  };

  /** Goes on without an answer. It says nothing about what you know, so nothing is graded. */
  skip = () => {
    if (this.hasFailed && !this.#again.has(this.at)) this.failed += 1;
    return this.next();
  };

  /** Plays the move for you. */
  async giveUp() {
    const { step } = this;
    if (!step || !(this.canMove || this.state === 'wrong')) return;
    this.tried = undefined;
    this.#fail(step);
    this.#show(step);
    this.ply += 1;
    this.state = 'shown';
  }

  /** After the move was shown. */
  goOn = () => this.#play(this.#run);

  async #begin(at: number) {
    const run = ++this.#run;
    this.at = at;
    this.ply = 0;
    this.tried = undefined;
    this.hasFailed = false;
    const { exercise } = this;
    if (!exercise) {
      this.state = 'done';
      return;
    }
    this.state = 'watch';
    const { fen } = exercise;
    this.#show({ san: '', uci: '', fen, sacrifice: false, opening: null });
    await this.#play(run);
  }

  /** Your move was right. */
  async #goOn() {
    if (!this.step) return;
    this.#show(this.step);
    this.ply += 1;
    await this.#play(this.#run);
  }

  /** Shows moves until it is your turn or the exercise ends. */
  async #play(run: number) {
    const { exercise } = this;
    if (!exercise) return;
    this.state = 'watch';
    while (this.step && !this.#asks(exercise)) {
      await wait(PAUSE);
      if (run !== this.#run || !this.step) return;
      this.#show(this.step);
      this.ply += 1;
    }
    if (this.step) this.state = 'try';
    else this.#finish();
  }

  #asks({ from, side }: Exercise) {
    return this.ply >= from && this.node !== undefined && isYourTurn(this.node.fen, side);
  }

  #finish(played?: Played) {
    if (played) this.#show(played);
    const { exercise } = this;
    if (exercise?.key && !this.hasFailed) this.#grade(exercise.key, true);
    if (!this.#again.has(this.at)) {
      if (this.hasFailed) this.failed += 1;
      else this.solved += 1;
    }
    this.state = 'solved';
  }

  #fail(step: Step) {
    const { exercise } = this;
    if (!exercise) return;
    if (step.key) this.#grade(step.key, false);
    if (this.hasFailed) return;
    this.hasFailed = true;
    if (exercise.key) this.#grade(exercise.key, false);
    if (this.#more) return;
    this.#again.add(this.exercises.length);
    this.exercises = [...this.exercises, exercise];
  }

  /** Rust keeps only the first answer of a day, so asking twice does no harm. */
  #grade(key: string, correct: boolean) {
    const { exercise } = this;
    if (!exercise || this.#again.has(this.at)) return;
    const retention = settings.values.retention / 100;
    void notices.attempt(() => api.recordAnswer({ kind: exercise.kind, key, correct, retention }));
  }

  async #isRight({ kind, mistake }: Exercise, step: Step, node: MoveNode, played: Played) {
    if (played.uci === step.uci || step.others.includes(played.uci)) return true;
    // More than one mate can end a puzzle.
    if (kind === 'puzzle') return played.san.endsWith('#') && step.san.endsWith('#');
    if (!mistake || played.san === mistake.san) return false;
    const { score, depth, best } = mistake;
    const before: Eval = { score, depth, moves: [best], san: [step.san], second: null };
    const { reportTime } = settings.values;
    const after = await api.judgePosition(played.fen, reportTime, false);
    const verdict = judge({ ...node, ...played }, before, after ?? undefined);
    return (verdict?.drop ?? 100) < LIMITS.inaccuracy;
  }

  #show(played: Played) {
    if (played.san) playSound(played.san);
    // The next number each time, so the board knows what follows what.
    const node = looseNode(played, this.#nodes++);
    this.node = node;
    this.position = undefined;
    void notices
      .attempt(() => api.lookAt(node.fen))
      .then((position) => {
        if (this.node?.id === node.id) this.position = position;
      });
  }
}
