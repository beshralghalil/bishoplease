import * as api from '../api';
import type { Eval, Exercise, Mistake, MoveNode, NodeState, Played, Step } from '../api';
import { playSound } from '../board/sound';
import { judge, knownDrop, LIMITS } from '../review/judge';
import { settings } from '../settings/settings.svelte';
import { notices } from '../ui/notices.svelte';
import type { Sprint } from './sprint.svelte';
import { isYourTurn, looseNode } from './slips';

/**
 * `watch`: the other side moves. `wrong`: the move stays until you retry. `shown`: you were told the move.
 * `solved`: the end of an exercise.
 */
type State = 'watch' | 'try' | 'checking' | 'wrong' | 'shown' | 'solved' | 'done';

const PAUSE = 500;
/** In a sprint, between a puzzle and the next. Long enough to see what was wrong. */
const SPRINT_PAUSE = { right: 250, wrong: 900 };

const wait = (time: number) => new Promise((done) => setTimeout(done, time));

export interface Training {
  title: string;
  exercises: Exercise[];
  /** Gets more when they run out. Without it, failed ones come again at the end. */
  more?: () => Promise<Exercise[]>;
  /** Counts the answers. Each puzzle is asked once, and nothing is graded. */
  sprint?: Sprint;
}

/** Asks one exercise after the other: openings, puzzles and mistakes alike. */
export class Trainer {
  #more = $state.raw<Training['more']>();
  title = $state('');
  sprint = $state.raw<Sprint>();
  exercises = $state.raw<Exercise[]>([]);
  at = $state(0);
  state = $state<State>('done');
  /** How many steps are on the board. */
  ply = $state(0);
  /** Exercises without a wrong answer, and with one. */
  solved = $state(0);
  failed = $state(0);
  /** Moves of a master's game you were asked for, and the ones you found at once. */
  asked = $state(0);
  found = $state(0);
  /** Your last move, when it was not the expected one. */
  tried = $state.raw<Played>();
  node = $state.raw<MoveNode>();
  position = $state.raw<NodeState>();
  #isReading = false;
  /** The move you are asked for was already wrong once. */
  #hasMissed = false;
  /** What the engine says about the position of a mistake, with the second best score. */
  #known: Promise<Eval> | undefined;
  /** Where the last move was tried. */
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

  async start({ title, exercises, more, sprint }: Training) {
    this.sprint?.stop();
    this.sprint = sprint;
    this.title = title;
    this.exercises = exercises;
    this.#more = more;
    this.#again.clear();
    this.solved = 0;
    this.failed = 0;
    sprint?.start(() => this.#end());
    await this.#begin(0);
  }

  stop() {
    if (!this.exercises.length) return;
    this.sprint?.stop();
    this.#run += 1;
    this.exercises = [];
    this.state = 'done';
    void notices.attempt(api.stopJudge);
  }

  /** A sprint is over. */
  #end() {
    this.#run += 1;
    this.state = 'done';
  }

  /** In a sprint the next puzzle comes by itself. */
  async #sprintOn(sprint: Sprint, exercise: Exercise, isRight: boolean) {
    const run = this.#run;
    const goesOn = sprint.count(exercise, isRight);
    await wait(isRight ? SPRINT_PAUSE.right : SPRINT_PAUSE.wrong);
    if (run !== this.#run) return;
    if (goesOn) await this.next();
    else sprint.finish();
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
    if (!exercise || !step || !node || !position || !this.canMove || this.#isReading) return;
    const run = this.#run;
    this.#isReading = true;
    const played = await notices.attempt(() => api.tryMove(node.fen, text));
    this.#isReading = false;
    if (run !== this.#run || !this.canMove) return;
    this.#before = { node, position };
    // The board still shows the piece where it was dropped.
    if (!played) return this.retry();
    const isExpected = played.uci === step.uci;
    const isOther = step.others.includes(played.uci);
    this.tried = isExpected ? undefined : played;
    if (isExpected || isOther) {
      if (step.key) this.#grade(step.key, true);
      this.#count(isExpected);
      // An opening goes on with its own move.
      this.#show(step);
      this.ply += 1;
      return this.#play(run);
    }
    this.#show(played);
    this.state = 'checking';
    const isRight = await notices.attempt(() => this.#isRight(exercise, step, node, played));
    if (run !== this.#run) return;
    if (isRight === undefined) return this.retry();
    if (isRight && exercise.kind === 'master') {
      this.#count(false);
      this.#show(step);
      this.ply += 1;
      return this.#play(run);
    }
    // Any mate or good move ends it.
    if (isRight) return this.#finish();
    this.state = 'wrong';
    this.#hasMissed = true;
    if (this.sprint) {
      void this.#sprintOn(this.sprint, exercise, false);
      return;
    }
    this.#fail(step);
  }

  retry = () => {
    if (!this.#before) return;
    const { node, position } = this.#before;
    this.node = node;
    this.position = { ...position };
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
    this.#count(false);
    this.#show(step);
    this.ply += 1;
    this.state = 'shown';
  }

  /** After the move was shown. */
  goOn = () => this.#play(this.#run);

  #count(isFound: boolean) {
    this.asked += 1;
    if (isFound && !this.#hasMissed) this.found += 1;
    this.#hasMissed = false;
  }

  async #begin(at: number) {
    const run = ++this.#run;
    this.at = at;
    this.ply = 0;
    this.asked = 0;
    this.found = 0;
    this.#hasMissed = false;
    this.tried = undefined;
    this.hasFailed = false;
    const { exercise } = this;
    if (!exercise) {
      this.state = 'done';
      this.sprint?.finish();
      return;
    }
    this.state = 'watch';
    this.#before = undefined;
    this.#known = exercise.mistake ? this.#look(exercise.mistake) : undefined;
    const { fen } = exercise;
    this.#show({ san: '', uci: '', fen, sacrifice: false, opening: null });
    await this.#play(run);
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

  #finish() {
    const { exercise } = this;
    if (this.sprint && exercise) {
      this.state = 'solved';
      void this.#sprintOn(this.sprint, exercise, true);
      return;
    }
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
    // More than one mate can end a puzzle.
    if (kind === 'puzzle') return played.san.endsWith('#') && step.san.endsWith('#');
    if (kind === 'master') {
      const { reportTime } = settings.values;
      const before = await api.judgePosition(node.fen, reportTime, false);
      const after = await api.judgePosition(played.fen, reportTime, false);
      const verdict = judge({ ...node, ...played }, before ?? undefined, after ?? undefined);
      return (verdict?.drop ?? 100) < LIMITS.inaccuracy;
    }
    const before = await this.#known;
    if (!mistake || !before || played.san === mistake.san) return false;
    const known = knownDrop(played, before, settings.values.analyseTries);
    if (known) return known.drop < LIMITS.inaccuracy;
    const after = await api.judgePosition(played.fen, settings.values.reportTime, false);
    const verdict = judge({ ...node, ...played }, before, after ?? undefined);
    return (verdict?.drop ?? 100) < LIMITS.inaccuracy;
  }

  /** Kept from the review with the second best score. If not, the engine looks while you think. */
  async #look({ fen, score, depth, best }: Mistake): Promise<Eval> {
    const kept: Eval = { score, depth, moves: [best], san: [], second: null };
    const { reportTime, reviewTime } = settings.values;
    const found = api.judgePosition(fen, Math.min(reportTime, reviewTime), false);
    return (await found.catch(() => null)) ?? kept;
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
