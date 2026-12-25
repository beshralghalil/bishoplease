import * as api from '../api';
import { notices } from '../ui/notices.svelte';
import { tasks } from '../ui/tasks.svelte';

export const BOOK_ABOUT =
  'The plans and main lines of every opening, written by people on Wikibooks (CC BY-SA 4.0).';

/** The opening book. Its download goes on when you leave the page. */
class Book {
  isInstalled = $state(false);
  readonly task = $derived(tasks.of('book'));

  async refresh() {
    this.isInstalled = (await notices.attempt(api.hasBook)) ?? false;
  }

  async install() {
    const count = await notices.attempt(() => tasks.run('book', 'Opening book', api.installBook));
    await this.refresh();
    if (count) notices.tell(`The opening book is ready, with ${count.toLocaleString()} pages.`);
  }
}

export const book = new Book();
