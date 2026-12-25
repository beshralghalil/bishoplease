import * as api from '../api';
import { notices } from '../ui/notices.svelte';

/** The model that knows how people of each rating play. */
class People {
  isInstalled = $state(false);
  /** Percent, while it is being downloaded. */
  progress = $state<number>();

  async refresh() {
    this.isInstalled = (await notices.attempt(api.hasPeople)) ?? false;
  }

  async install() {
    if (this.progress !== undefined) return;
    this.progress = 0;
    await notices.attempt(() =>
      api.installPeople((done) => (this.progress = Math.round(done * 100))),
    );
    this.progress = undefined;
    await this.refresh();
  }
}

export const people = new People();

export function showShare(share: number): string {
  const percent = Math.round(share * 100);
  return percent < 1 ? 'fewer than 1%' : `${percent}%`;
}
