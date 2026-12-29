import * as api from '../api';
import type { Linked, Round } from '../api';
import { collection } from '../games/collection.svelte';
import { t } from '../language/language.svelte';
import type { Study } from '../study.svelte';
import { notices } from '../ui/notices.svelte';
import { tasks } from '../ui/tasks.svelte';

/** The line between your phone and your computer. */
class Link {
  state = $state.raw<Linked>();
  /** On a computer, until a phone has used it. */
  isQrShown = $state(false);

  async refresh() {
    this.state = await notices.attempt(api.linked);
  }

  /** Shows the new state also when it failed, because phones may be out by then. */
  async change(action: () => Promise<void>) {
    await notices.attempt(action);
    await this.refresh();
  }

  /** Shows what a round changed here. */
  async settle({ accounts, isReloaded }: Round, study: Study) {
    this.isQrShown = false;
    if (isReloaded) await study.open(api.resumeGame);
    await collection.refresh();
    await this.refresh();
    if (accounts) await collection.syncNew(true);
  }

  /** Returns whether it worked. Quiet when it starts by itself: the computer may be off. */
  async sync(study: Study, start = api.syncComputer, isQuiet = false): Promise<boolean> {
    if (!isQuiet) notices.dismiss();
    try {
      const round = await tasks.run('sync', t('Syncing with your computer'), start);
      if (!round) return false;
      await this.settle(round, study);
      // Reviews and mistakes need the games of a new account, which are here only now.
      if (round.accounts) await this.settle(await api.syncComputer(), study);
      return true;
    } catch (error) {
      if (!isQuiet) notices.fail(error);
      return false;
    }
  }
}

export const link = new Link();
