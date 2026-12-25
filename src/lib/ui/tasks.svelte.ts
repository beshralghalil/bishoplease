import { SvelteMap } from 'svelte/reactivity';

/** Something that takes a while, such as a download. */
export interface Task {
  id: string;
  title: string;
  /** From 0 to 1. Missing while nobody knows how much there is. */
  done?: number;
  /** Such as `1,200 games`. */
  detail: string;
}

export type Report = (done?: number, detail?: string) => void;

/** Everything that is running. It goes on when you leave the page. */
class Tasks {
  readonly #running = new SvelteMap<string, Task>();
  readonly list = $derived([...this.#running.values()]);

  of = (id: string) => this.#running.get(id);

  /** Returns nothing if it was already running. */
  async run<T>(
    id: string,
    title: string,
    action: (report: Report) => Promise<T>,
  ): Promise<T | undefined> {
    if (this.#running.has(id)) return;
    const show = (done?: number, detail = '') => this.#running.set(id, { id, title, done, detail });
    show();
    try {
      return await action(show);
    } finally {
      this.#running.delete(id);
    }
  }
}

export const tasks = new Tasks();
