import * as api from '../api';
import type { Color, Person, Rules, Source } from '../api';
import { isDue } from '../accounts/rules';
import { t, translateError } from '../language/language.svelte';
import { settings } from '../settings/settings.svelte';
import { notices } from '../ui/notices.svelte';
import { tasks, type Report } from '../ui/tasks.svelte';

export const SITES = { lichess: 'Lichess', chessCom: 'Chess.com' } as const;

/** Linked accounts and databases, and the work of filling them. */
class Collection {
  sources = $state.raw<Source[]>([]);
  people = $state.raw<Person[]>([]);
  isLoaded = $state(false);
  /** Goes up when there are other games to show. */
  version = $state(0);
  readonly syncing = $derived(tasks.of('games'));
  /** What went wrong in the last round. */
  problems = $state.raw<string[]>([]);
  /** The account that is being read now. */
  reading = $state<number>();
  /** A database on its way in. */
  readonly adding = $derived(tasks.of('database'));

  /** When each account was last read, in seconds since 1970. Also if it failed. */
  readonly #tried = new Map<number, number>();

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

  /** Reads the accounts whose turn it is. */
  syncDue(isStart = false) {
    const now = Date.now() / 1000;
    const general = settings.values.syncEvery;
    const due = this.accounts.filter((account) => {
      return isDue(account, general, now, this.#tried.get(account.id), isStart);
    });
    return this.sync(true, due);
  }

  /** Rounds that start by themselves do not interrupt with errors. */
  async sync(isQuiet = false, accounts = this.accounts) {
    if (!accounts.length || this.syncing) return;
    for (const { id } of accounts) this.#tried.set(id, Date.now() / 1000);
    const { syncFirst } = settings.values;
    const ids = accounts.map(({ id }) => id);
    try {
      const result = await tasks.run('games', t('New games'), (report) =>
        api.syncAccounts(ids, syncFirst, ({ source, games, done }) => {
          this.reading = source;
          const name = this.accounts.find(({ id }) => id === source)?.name ?? '';
          report(done ?? undefined, `${name}: ${t('{n} games', { n: games })}`);
        }),
      );
      this.problems = (result?.problems ?? []).map(translateError);
      const added = result?.added ?? 0;
      if (added) notices.tell(t('Added {n} new games.', { n: added }));
      else if (result && !isQuiet && !this.problems.length) notices.tell(t('No new games.'));
    } catch (error) {
      this.problems = [translateError(String(error))];
    }
    if (!isQuiet && this.problems.length) notices.fail(this.problems.join(' '));
    this.reading = undefined;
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
    void this.syncNew();
    return true;
  }

  /** Adds somebody with their accounts. A name that does not exist adds nothing. */
  async add(name: string, accounts: [Source['kind'], string][], isRival = false): Promise<boolean> {
    let id: number | undefined;
    const isAdded = await notices.attempt(async () => {
      id = await api.addPerson(name);
      for (const [kind, account] of accounts) await api.linkAccount(id, kind, account);
      return true;
    });
    if (!isAdded && id !== undefined) await notices.attempt(() => api.removePerson(id!));
    if (isAdded && id !== undefined && !isRival) await notices.attempt(() => api.usePerson(id!));
    await this.refresh();
    if (isAdded) void this.syncNew();
    return isAdded ?? false;
  }

  /** Accounts that were never read to the end. */
  syncNew(isQuiet = false) {
    return this.sync(
      isQuiet,
      this.accounts.filter(({ synced }) => synced === null),
    );
  }

  /** Games that are left out are only hidden, so changing it back loses nothing. */
  async setRules(id: number, rules: Rules): Promise<boolean> {
    const isKept = await notices.attempt(async () => {
      await api.setRules(id, rules);
      return true;
    });
    if (!isKept) return false;
    await this.refresh();
    void this.sync(
      true,
      this.accounts.filter((account) => account.id === id && account.synced === null),
    );
    return true;
  }

  async change(action: () => Promise<unknown>) {
    await notices.attempt(action);
    await this.refresh();
  }

  remove = (id: number) => this.change(() => api.removeSource(id));

  async install(id: string, title: string) {
    await this.#add(title, (report) => api.installDatabase(id, report));
  }

  async importFile() {
    await this.#add(t('Your PGN file'), api.importDatabase);
  }

  /** Returns what is left of them, or nothing if that did not work. */
  async removeDuplicates(): Promise<number | undefined> {
    const removed = await notices.attempt(api.removeDuplicates);
    if (removed === undefined) return;
    notices.tell(t('Removed {n} games.', { n: removed }));
    await this.refresh();
    return 0;
  }

  async #add(name: string, run: (report: Report) => Promise<number>) {
    const added = await notices.attempt(() => tasks.run('database', name, run));
    if (added) notices.tell(t('Added {n} new games.', { n: added }));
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
