import * as api from '../api';
import type { MoveNode } from '../api';
import { lineThrough } from '../map/lines';
import { settings } from '../settings/settings.svelte';
import type { Study } from '../study.svelte';
import { notices } from '../ui/notices.svelte';
import { buildReport, judge, type Label, type Verdict } from './judge';

/** What the engine thinks of the whole game, and the work to find out. */
export class Review {
  /** Set while a report is being made. */
  progress = $state.raw<{ done: number; total: number }>();
  readonly #study: Study;
  /** Only the newest run may go on. */
  #run = 0;

  readonly #line = $derived.by(() => {
    const start = this.#study.nodes.get(0);
    return start ? [start, ...lineThrough(this.#study.nodes, 0)] : [];
  });
  readonly report = $derived(buildReport(this.#line, (node) => this.#study.evalOf(node)));
  readonly isEmpty = $derived(this.#line.length < 2);
  readonly isComplete = $derived(
    !this.isEmpty &&
      this.report.moves.length === this.#line.length - 1 &&
      this.report.moves.every(({ verdict }) => verdict?.best),
  );
  readonly labels = $derived(
    new Map<number, Label>(
      this.isComplete
        ? this.report.moves.flatMap(({ node, verdict }) =>
            verdict ? [[node.id, verdict.label]] : [],
          )
        : [],
    ),
  );

  constructor(study: Study) {
    this.#study = study;
  }

  verdictOf(node: MoveNode): Verdict | undefined {
    const { nodes } = this.#study;
    const evalOf = (node?: MoveNode) => node && this.#study.evalOf(node);
    const parent = nodes.get(node.parent ?? -1);
    const earlier = parent && { node: parent, eval: evalOf(nodes.get(parent.parent ?? -1)) };
    return judge(node, evalOf(parent), evalOf(node), earlier);
  }

  /** Judges every move of the game. Returns whether it got to the end. */
  async run(): Promise<boolean> {
    const run = ++this.#run;
    const { session } = this.#study;
    const line = this.#line;
    const isWanted = () => run === this.#run && session === this.#study.session;
    this.progress = { done: 0, total: line.length };
    const isDone = await notices.attempt(async () => {
      for (const [index, node] of line.entries()) {
        const found = await api.evaluate(node.fen, settings.values.reportTime);
        if (!isWanted()) return false;
        if (found) this.#study.recordEval(node.fen, found);
        this.progress = { done: index + 1, total: line.length };
      }
      return true;
    });
    // A newer run still needs the engine.
    if (run === this.#run) this.stop();
    if (session === this.#study.session) await this.#study.keep();
    return isDone ?? false;
  }

  stop() {
    this.#run += 1;
    this.progress = undefined;
    void notices.attempt(api.stopJudge);
  }
}
