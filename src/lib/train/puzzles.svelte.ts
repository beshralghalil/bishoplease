import * as api from '../api';
import { notices } from '../ui/notices.svelte';

/** The puzzle download. It goes on when you leave the page. */
class Puzzles {
  /** Percent, while it is running. */
  progress = $state<number>();
  /** Goes up when there are other puzzles. */
  version = $state(0);

  async install() {
    if (this.progress !== undefined) return;
    this.progress = 0;
    const count = await notices.attempt(() =>
      api.installPuzzles((done) => (this.progress = Math.round(done * 100))),
    );
    this.progress = undefined;
    this.version += 1;
    if (count) notices.tell(`Added ${count.toLocaleString()} puzzles.`);
  }
}

export const puzzles = new Puzzles();
