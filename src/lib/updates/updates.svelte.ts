import * as api from '../api';
import { t } from '../language/language.svelte';
import { settings } from '../settings/settings.svelte';
import { notices } from '../ui/notices.svelte';
import { isDue } from './due';

const LAST = 'looked-for-updates';

class Updates {
  /** The newest version, if this one is older. */
  newer = $state<string>();
  isLooking = $state(false);
  /** Also when it failed, so a computer without internet does not ask every minute. */
  #tried = 0;

  /** By itself, as often as the settings say. Says nothing when it fails. */
  async lookIfDue(isStart = false) {
    const last = Math.max(this.#tried, Number(localStorage.getItem(LAST)));
    if (this.isLooking || !isDue(settings.values.updates, last, Date.now(), isStart)) return;
    try {
      await this.#look();
    } catch {
      return;
    }
    if (!this.newer) return;
    notices.tell(t('Version {version} is out.', { version: this.newer }), {
      label: t('Download'),
      run: this.download,
    });
  }

  look = () =>
    notices.attempt(async () => {
      await this.#look();
      if (!this.newer) notices.tell(t('You have the newest version.'));
    });

  download = () => void notices.attempt(api.openDownloads);

  async #look() {
    this.isLooking = true;
    this.#tried = Date.now();
    try {
      this.newer = (await api.newerVersion()) ?? undefined;
      localStorage.setItem(LAST, String(this.#tried));
    } finally {
      this.isLooking = false;
    }
  }
}

export const updates = new Updates();
