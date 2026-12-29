import * as api from '../api';
import type { Eval } from '../api';
import { t } from '../language/language.svelte';
import { settings } from '../settings/settings.svelte';
import { notices } from '../ui/notices.svelte';
import { looseNode, reviewOf } from './slips';

/** Goes through your games, one after the other, while you do something else. */
class Reviewer {
  isOn = $state(false);
  /** The game it is looking at, and how much of it is done, from 0 to 1. */
  current = $state.raw<{ title: string; left: number; done: number }>();
  /** Goes up with every finished game. */
  version = $state(0);
  /** Only the newest run may go on. */
  #run = 0;

  /**
   * `among` leaves out the older games. A run that starts by itself says nothing at the end, and
   * leaves out accounts that do not want it.
   */
  async start(among?: number, isAutomatic = false) {
    if (this.isOn) return;
    this.isOn = true;
    const run = ++this.#run;
    const isDone = await notices.attempt(async () => {
      while (await this.#reviewNext(run, among, isAutomatic));
      return run === this.#run;
    });
    if (run !== this.#run) return;
    this.stop();
    if (isDone && !isAutomatic) notices.tell(t('All your games are reviewed.'));
  }

  stop() {
    this.#run += 1;
    this.isOn = false;
    this.current = undefined;
    void notices.attempt(() => api.stopJudge(true));
  }

  /** Returns whether to go on. */
  async #reviewNext(
    run: number,
    among: number | undefined,
    isAutomatic: boolean,
  ): Promise<boolean> {
    const game = await api.nextReview(among, isAutomatic);
    if (!game || run !== this.#run) return false;
    const { id, title, left, you } = game;
    const line = game.line.map(looseNode);
    const evals = new Map<number, Eval>();
    for (const [index, node] of line.entries()) {
      this.current = { title, left, done: index / line.length };
      const found = await api.judgePosition(node.fen, settings.values.reviewTime, true);
      if (run !== this.#run) return false;
      if (found) evals.set(node.id, found);
    }
    const { review, mistakes } = reviewOf(line, (node) => evals.get(node.id), you, title, id);
    await api.keepReview(game, review, mistakes);
    this.version += 1;
    return run === this.#run;
  }
}

export const reviewer = new Reviewer();
