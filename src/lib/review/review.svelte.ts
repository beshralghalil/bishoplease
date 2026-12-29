import * as api from '../api';
import type { MoveNode } from '../api';
import { lineThrough } from '../map/lines';
import { settings } from '../settings/settings.svelte';
import type { Study } from '../study.svelte';
import { notices } from '../ui/notices.svelte';
import { buildReport, judge, type Label, type Verdict } from './judge';

/** Before this, what the engine likes changes many times a second. */
const TRUSTED_DEPTH = 12;

const isShown = (label: Label) => settings.values[`label-${label}`];

/** What the engine thinks of the whole game, and the work to find out. */
export class Review {
  /** Set while a game is being reviewed. */
  progress = $state.raw<{ done: number; total: number }>();
  readonly #study: Study;
  /** Only the newest run may go on. */
  #run = 0;

  readonly #line = $derived.by(() => {
    const start = this.#study.nodes.get(0);
    return start ? [start, ...lineThrough(this.#study.nodes, 0)] : [];
  });
  readonly report = $derived(
    // The saved ones first, so labels do not change while the engine thinks on.
    buildReport(this.#line, (node) => node.eval ?? this.#study.evalOf(node)),
  );
  readonly isEmpty = $derived(this.#line.length < 2);
  readonly isComplete = $derived(
    !this.isEmpty &&
      this.report.moves.length === this.#line.length - 1 &&
      this.report.moves.every(({ verdict }) => verdict?.best),
  );
  readonly #verdicts = $derived(
    new Map(
      this.isComplete ? this.report.moves.map(({ node, verdict }) => [node.id, verdict]) : [],
    ),
  );
  /** Without those the settings hide. */
  readonly labels = $derived.by(() => {
    const labels = new Map<number, Label>();
    for (const [id, verdict] of this.#verdicts) {
      if (verdict && isShown(verdict.label)) labels.set(id, verdict.label);
    }
    return labels;
  });

  constructor(study: Study) {
    this.#study = study;
  }

  verdictOf(node: MoveNode): Verdict | undefined {
    const known = this.#verdicts.get(node.id);
    if (known) return known;
    const { nodes } = this.#study;
    const evalOf = (node?: MoveNode) => node && this.#study.evalOf(node);
    const parent = nodes.get(node.parent ?? -1);
    const earlier = parent && { node: parent, eval: evalOf(nodes.get(parent.parent ?? -1)) };
    return judge(node, evalOf(parent), evalOf(node), earlier);
  }

  /** Also for side lines, once the engine has looked long enough to be trusted. */
  labelOf(node: MoveNode): Label | undefined {
    const verdict = this.verdictOf(node);
    if (!verdict || !isShown(verdict.label)) return undefined;
    return this.#verdicts.has(node.id) || verdict.depth >= TRUSTED_DEPTH
      ? verdict.label
      : undefined;
  }

  /** Judges every move of the game. Returns whether it got to the end. */
  async run(isFresh = false): Promise<boolean> {
    const run = ++this.#run;
    const { session } = this.#study;
    const line = this.#line;
    const isWanted = () => run === this.#run && session === this.#study.session;
    this.progress = { done: 0, total: line.length };
    const isDone = await notices.attempt(async () => {
      for (const [index, node] of line.entries()) {
        const found = await api.evaluate(node.fen, settings.values.reportTime, isFresh);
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
