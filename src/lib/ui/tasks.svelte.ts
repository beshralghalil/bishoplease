import { SvelteMap } from 'svelte/reactivity';
import * as api from '../api';
import { notices } from './notices.svelte';

/** Something that takes a while, such as a download. */
export interface Task {
  id: string;
  title: string;
  /** From 0 to 1. Missing while nobody knows how much there is. */
  done?: number;
  /** Such as `1,200 games`. */
  detail: string;
  /** It ends as soon as Rust notices. */
  isStopping: boolean;
}

export type Report = (done?: number, detail?: string) => void;

/** Everything that is running. It goes on when you leave the page. */
class Tasks {
  readonly #running = new SvelteMap<string, Task>();
  /** Exploring the map and syncing are no downloads, and show themselves where they start. */
  readonly downloads = $derived(
    [...this.#running.values()].filter(({ id }) => id !== 'grow' && id !== 'sync'),
  );

  of = (id: string) => this.#running.get(id);

  stop(id: string) {
    const task = this.#running.get(id);
    if (!task || task.isStopping) return;
    this.#running.set(id, { ...task, isStopping: true });
    void notices.attempt(() => api.stopTask(id));
  }

  /** Returns nothing if it was stopped or already running. */
  async run<T>(
    id: string,
    title: string,
    action: (report: Report) => Promise<T>,
  ): Promise<T | undefined> {
    if (this.#running.has(id)) return;
    const isStopping = () => this.#running.get(id)?.isStopping ?? false;
    const show = (done?: number, detail = '') =>
      this.#running.set(id, { id, title, done, detail, isStopping: isStopping() });
    show();
    try {
      return await action(show);
    } catch (error) {
      if (!isStopping()) throw error;
    } finally {
      this.#running.delete(id);
    }
  }
}

export const tasks = new Tasks();
