import * as api from '../api';
import type { Color, Person, Source } from '../api';
import { settings } from '../settings/settings.svelte';
import { notices } from '../ui/notices.svelte';

export const SITES = { lichess: 'Lichess', chessCom: 'Chess.com' } as const;

/** Linked accounts and databases, and the work of filling them. */
class Collection {
  sources = $state.raw<Source[]>([]);
  people = $state.raw<Person[]>([]);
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
  /** The one the statistics and the training are about. */
  readonly person = $derived(this.people.find(({ active }) => active));
  readonly own = $derived(this.accountsOf(this.person));
  readonly databases = $derived(this.sources.filter(({ kind }) => kind === 'database'));

  accountsOf(owner?: Person): Source[] {
    return this.accounts.filter(({ person }) => owner && person === owner.id);
  }

  async refresh() {
    await notices.attempt(async () => {
      [this.sources, this.people] = await Promise.all([api.listSources(), api.listPeople()]);
    });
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
  async link(person: number, kind: Source['kind'], name: string): Promise<boolean> {
    const isLinked = await notices.attempt(async () => {
      await api.linkAccount(person, kind, name);
      return true;
    });
    if (!isLinked) return false;
    await this.refresh();
    void this.sync();
    return true;
  }

  /** Adds somebody with their accounts. A name that does not exist adds nothing. */
  async add(name: string, accounts: [Source['kind'], string][]): Promise<boolean> {
    let id: number | undefined;
    const isAdded = await notices.attempt(async () => {
      id = await api.addPerson(name);
      for (const [kind, account] of accounts) await api.linkAccount(id, kind, account);
      return true;
    });
    if (!isAdded && id !== undefined) await notices.attempt(() => api.removePerson(id!));
    if (isAdded && id !== undefined) await notices.attempt(() => api.usePerson(id!));
    await this.refresh();
    if (isAdded) void this.sync();
    return isAdded ?? false;
  }

  async change(action: () => Promise<unknown>) {
    await notices.attempt(action);
    await this.refresh();
  }

  remove = (id: number) => this.change(() => api.removeSource(id));

  async install(id: string, title: string) {
    await this.#add(title, (show) =>
      api.installDatabase(id, (done) => show(`${Math.round(done * 100)}%`)),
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

  /** The side you played, if this is a game of yours or of somebody else here. */
  yourSide({ White, Black }: Record<string, string>): Color | undefined {
    for (const accounts of [this.own, this.accounts]) {
      const names = new Set(['you', ...accounts.map(({ name }) => name.toLowerCase())]);
      if (White && names.has(White.toLowerCase())) return 'white';
      if (Black && names.has(Black.toLowerCase())) return 'black';
    }
  }
}

export const collection = new Collection();
