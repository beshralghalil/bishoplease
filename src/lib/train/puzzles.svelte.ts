import * as api from '../api';
import { notices } from '../ui/notices.svelte';
import { tasks } from '../ui/tasks.svelte';

/** The puzzle download. It goes on when you leave the page. */
class Puzzles {
  readonly task = $derived(tasks.of('puzzles'));
  /** Goes up when there are other puzzles. */
  version = $state(0);

  async install() {
    const count = await notices.attempt(() =>
      tasks.run('puzzles', 'Lichess puzzles', api.installPuzzles),
    );
    this.version += 1;
    if (count) notices.tell(`Added ${count.toLocaleString()} puzzles.`);
  }
}

export const puzzles = new Puzzles();
