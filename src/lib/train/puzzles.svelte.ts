import * as api from '../api';
import { t } from '../language/language.svelte';
import { notices } from '../ui/notices.svelte';
import { tasks } from '../ui/tasks.svelte';

/** The puzzle download. It goes on when you leave the page. */
class Puzzles {
  readonly task = $derived(tasks.of('puzzles'));
  /** Goes up when there are other puzzles. */
  version = $state(0);

  async install() {
    const count = await notices.attempt(() =>
      tasks.run('puzzles', t('Lichess puzzles'), api.installPuzzles),
    );
    this.version += 1;
    if (count) notices.tell(t('Added {n} puzzles.', { n: count }));
  }
}

export const puzzles = new Puzzles();
