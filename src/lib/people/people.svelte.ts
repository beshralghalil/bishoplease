import * as api from '../api';
import { t } from '../language/language.svelte';
import { notices } from '../ui/notices.svelte';
import { tasks } from '../ui/tasks.svelte';

/** The model that knows how people of each rating play. */
class People {
  isInstalled = $state(false);
  readonly task = $derived(tasks.of('people'));

  async refresh() {
    this.isInstalled = (await notices.attempt(api.hasPeople)) ?? false;
  }

  async install() {
    await notices.attempt(() =>
      tasks.run('people', t('Maia-3, a model of people'), api.installPeople),
    );
    await this.refresh();
  }
}

export const people = new People();

export function showShare(share: number): string {
  const percent = Math.round(share * 100);
  return percent < 1 ? t('fewer than 1%') : `${percent}%`;
}
