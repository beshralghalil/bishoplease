import * as api from '../api';
import type { Color, Source } from '../api';
import { settings } from '../settings/settings.svelte';
import { notices } from '../ui/notices.svelte';

export const SITES = { lichess: 'Lichess', chessCom: 'Chess.com' } as const;

/** Linked accounts and databases, and the work of filling them. */
class Collection {
  sources = $state.raw<Source[]>([]);
  isLoaded = $state(false);
  /** Goes up when there are other games to show. */
  version = $state(0);
  /** Games read so far, while accounts are being read. */
  syncing = $state<number>();
  /** What went wrong in the last round. */
  problems = $state.raw<string[]>([]);
  /** A database on its way in. */
  adding = $state.raw<{ name: string; progress: string }>();

  readonly accounts = $derived(this.sources.filter(({ kind }) => kind !== 'database'));
  readonly databases = $derived(this.sources.filter(({ kind }) => kind === 'database'));

  async refresh() {
    this.sources = (await notices.attempt(api.listSources)) ?? this.sources;
    this.isLoaded = true;
    this.version += 1;
  }

  /** Rounds that start by themselves do not interrupt with errors. */
  async sync(isQuiet = false) {
    if (!this.accounts.length || this.syncing !== undefined) return;
    this.syncing = 0;
    const { syncFirst } = settings.values;
    try {
      const result = await api.syncAccounts(syncFirst, (games) => (this.syncing = games));
      this.problems = result?.problems ?? [];
      const added = result?.added ?? 0;
      if (added) notices.tell(added === 1 ? 'Added 1 new game.' : `Added ${added} new games.`);
      else if (!isQuiet && !this.problems.length) notices.tell('No new games.');
    } catch (error) {
      this.problems = [String(error)];
    }
    if (!isQuiet && this.problems.length) notices.fail(this.problems.join(' '));
    this.syncing = undefined;
    await this.refresh();
  }

  /** Returns whether the account exists. Its games follow by themselves. */
  async link(kind: Source['kind'], name: string): Promise<boolean> {
    const isLinked = await notices.attempt(async () => {
      await api.linkAccount(kind, name);
      return true;
    });
    if (!isLinked) return false;
    await this.refresh();
    void this.sync();
    return true;
  }

  async remove(id: number) {
    await notices.attempt(() => api.removeSource(id));
    await this.refresh();
  }

  async install(month: string, title: string) {
    await this.#add(title, (show) =>
      api.installDatabase(month, (done) => show(`${Math.round(done * 100)}%`)),
    );
  }

  async importFile() {
    await this.#add('Your PGN file', (show) =>
      api.importDatabase((games) => show(`${games.toLocaleString()} games`)),
    );
  }

  async #add(name: string, run: (show: (progress: string) => void) => Promise<number>) {
    if (this.adding) return;
    this.adding = { name, progress: '' };
    const added = await notices.attempt(() =>
      run((progress) => (this.adding = { name, progress })),
    );
    this.adding = undefined;
    if (added) notices.tell(`Added ${added.toLocaleString()} games.`);
    await this.refresh();
  }

  /** The side you played, if this is one of your games. */
  yourSide({ White, Black }: Record<string, string>): Color | undefined {
    const yours = new Set(['you', ...this.accounts.map(({ name }) => name.toLowerCase())]);
    if (White && yours.has(White.toLowerCase())) return 'white';
    return Black && yours.has(Black.toLowerCase()) ? 'black' : undefined;
  }
}

export const collection = new Collection();
