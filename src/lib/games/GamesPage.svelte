<script lang="ts">
  import { showNumber, t } from '../language/language.svelte';
  import { small } from '../ui/device';
  import * as api from '../api';
  import type { SavedGame, Scope, Source } from '../api';
  import { getDesk } from '../desk.svelte';
  import Icon from '../ui/Icon.svelte';
  import IconButton from '../ui/IconButton.svelte';
  import TaskBar from '../ui/TaskBar.svelte';
  import { notices } from '../ui/notices.svelte';
  import { collection, SITES } from './collection.svelte';
  import FoundGames from './FoundGames.svelte';
  import OpenBox from './OpenBox.svelte';
  import SavedGames from './SavedGames.svelte';

  const desk = getDesk();

  type Place =
    { kind: 'saved'; folder?: string } | { kind: 'found'; source?: Source; scope: Scope };

  function firstPlace(): Place {
    if (!desk.gamesQuery) return { kind: 'saved' };
    const { scope = 'all', source: id } = desk.gamesQuery;
    return { kind: 'found', scope, source: collection.sources.find((source) => source.id === id) };
  }

  let place = $state.raw<Place>(firstPlace());
  let games = $state.raw<SavedGame[]>([]);
  let folders = $state.raw<string[]>([]);
  let isAddingFolder = $state(false);
  let removing = $state<number>();

  async function refresh() {
    await notices.attempt(async () => {
      [games, folders] = await Promise.all([api.listGames(), api.listFolders()]);
    });
  }
  // A phone that syncs brings other games too.
  $effect(() => {
    void collection.version;
    void refresh();
  });

  async function addFolder(event: SubmitEvent) {
    event.preventDefault();
    const title = new FormData(event.currentTarget as HTMLFormElement).get('title');
    const folder = await notices.attempt(() => api.addFolder(String(title)));
    if (folder === undefined) return;
    isAddingFolder = false;
    await refresh();
    place = { kind: 'saved', folder };
  }

  async function deleteFolder(folder: string) {
    await notices.attempt(() => api.deleteFolder(folder));
    place = { kind: 'saved' };
    await refresh();
  }

  async function removeSource(id: number) {
    removing = undefined;
    place = { kind: 'saved' };
    await collection.remove(id);
  }

  const isIn = (folder?: string) => place.kind === 'saved' && place.folder === folder;
  const isFrom = (id: number) => place.kind === 'found' && place.source?.id === id;
  const focus = (input: HTMLInputElement) => input.focus();

  /** On a small screen, the places come up from the bottom. */
  const id = $props.id();
  let isOpening = $state(false);
  const name = $derived.by(() => {
    if (place.kind === 'saved') return place.folder ?? t('All saved games');
    const { source, scope } = place;
    if (source) return source.name;
    if (typeof scope === 'object')
      return collection.people.find(({ id }) => id === scope.person)?.name ?? '';
    return { all: t('All games'), accounts: t('All accounts'), databases: t('All databases') }[
      scope
    ];
  });

  function pick(chosen: typeof place) {
    place = chosen;
    if (small.current) document.getElementById(id)?.hidePopover();
  }
</script>

{#snippet sourceList(sources: Source[], scope: 'accounts' | 'databases')}
  {#each sources as source (source.id)}
    <li>
      <button
        type="button"
        class="quiet place"
        aria-pressed={isFrom(source.id)}
        onclick={() => pick({ kind: 'found', source, scope })}
      >
        <span>
          {source.name}
          {#if source.kind !== 'database'}<small>{SITES[source.kind]}</small>{/if}
        </span>
        <span class="muted numbers">{showNumber(source.games)}</span>
      </button>
      {#if removing === source.id}
        <button type="button" class="danger" onclick={() => removeSource(source.id)}>
          {t('Remove')}
        </button>
      {:else}
        <IconButton
          icon="trash"
          label={t('Remove {name} and its games', { name: source.name })}
          onclick={() => (removing = source.id)}
        />
      {/if}
    </li>
  {/each}
{/snippet}

<main class="page">
  <div class="top">
    <h1>{t('Games')}</h1>
    {#if small.current}
      <button type="button" aria-expanded={isOpening} onclick={() => (isOpening = !isOpening)}>
        <Icon name="add" />{t('Open a game')}
      </button>
    {/if}
  </div>
  {#if isOpening || !small.current}<OpenBox onadded={refresh} />{/if}
  {#if small.current}
    <button type="button" class="chosen" popovertarget={id}>
      <b>{name}</b><Icon name="down" />
    </button>
    {#if collection.syncing}<TaskBar task={collection.syncing} isTitled />{/if}
  {/if}

  <div class="layout">
    <nav
      {id}
      class="sheet"
      aria-label={t('Where games come from')}
      popover={small.current ? 'auto' : null}
    >
      <h2>{t('Saved')}</h2>
      <ul>
        <li>
          <button
            type="button"
            class="quiet place"
            aria-pressed={isIn()}
            onclick={() => pick({ kind: 'saved' })}
          >
            {t('All saved games')} <span class="muted numbers">{games.length}</span>
          </button>
        </li>
        {#each folders as folder (folder)}
          <li>
            <button
              type="button"
              class="quiet place"
              aria-pressed={isIn(folder)}
              onclick={() => pick({ kind: 'saved', folder })}
            >
              {folder}
              <span class="muted numbers">
                {games.filter((game) => game.folder === folder).length}
              </span>
            </button>
          </li>
        {/each}
      </ul>
      {#if isAddingFolder}
        <form onsubmit={addFolder}>
          <input
            type="text"
            name="title"
            aria-label={t('Name of the new folder')}
            maxlength="60"
            required
            onkeydown={(event) => event.key === 'Escape' && (isAddingFolder = false)}
            {@attach focus}
          />
          <button type="submit" class="primary">{t('Add')}</button>
        </form>
      {:else}
        <button type="button" class="link" onclick={() => (isAddingFolder = true)}>
          {t('New folder')}
        </button>
      {/if}

      <h2>
        {t('Accounts')}
        {#if collection.accounts.length}
          <IconButton
            icon="sync"
            label={t('Get new games')}
            disabled={collection.syncing !== undefined}
            onclick={() => collection.sync()}
          />
        {/if}
      </h2>
      {#if collection.syncing}<TaskBar task={collection.syncing} isTitled />{/if}
      {#each collection.problems as problem (problem)}<p class="problem">{problem}</p>{/each}
      <ul>{@render sourceList(collection.accounts, 'accounts')}</ul>
      <button type="button" class="link" onclick={() => desk.go('accounts')}>
        {collection.accounts.length ? t('Manage accounts') : t('Link an account')}
      </button>

      <h2>{t('Databases')}</h2>
      <ul>{@render sourceList(collection.databases, 'databases')}</ul>
      {#if collection.adding}<TaskBar task={collection.adding} isTitled />{/if}
      <button type="button" class="link" onclick={() => desk.download('databases')}>
        {t('Add a database')}
      </button>
    </nav>

    <section class="panel" aria-label={t('Games')}>
      {#if place.kind === 'saved'}
        <SavedGames
          {games}
          {folders}
          folder={place.folder}
          onchange={refresh}
          ondeletefolder={deleteFolder}
        />
      {:else}
        <FoundGames source={place.source} scope={place.scope} first={desk.gamesQuery} />
      {/if}
    </section>
  </div>
</main>

<style>
  .top,
  .top button {
    display: flex;
    gap: 6px;
    align-items: center;
  }

  h1 {
    flex: 1;
  }

  .chosen {
    display: flex;
    align-items: center;
    justify-content: space-between;
    min-height: 48px;
    text-align: start;
  }

  .layout {
    display: grid;
    flex: 1;
    grid-template-columns: 290px 1fr;
    gap: 24px;
    min-height: 420px;
  }

  nav {
    display: flex;
    flex-direction: column;
    gap: 6px;
    align-items: stretch;
    min-height: 0;
    overflow-y: auto;
  }

  nav h2 {
    display: flex;
    align-items: center;
    justify-content: space-between;
    min-height: 34px;
  }

  nav h2:not(:first-child) {
    margin-top: 12px;
  }

  li,
  form {
    display: flex;
    gap: 4px;
    align-items: center;
  }

  nav form input {
    flex: 1;
    min-width: 0;
  }

  .place {
    display: flex;
    flex: 1;
    gap: 8px;
    justify-content: space-between;
    min-width: 0;
    padding: 6px 10px;
    overflow-wrap: anywhere;
    text-align: start;
  }

  .place .numbers {
    white-space: nowrap;
  }

  small {
    display: block;
    color: var(--muted);
  }

  .link {
    align-self: flex-start;
    margin-inline-start: 10px;
  }

  p {
    padding-inline: 10px;
    font-size: 0.875rem;
  }

  .problem,
  .danger {
    color: var(--danger);
  }

  section {
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
    overflow: hidden;
  }

  @media (max-width: 820px) {
    .layout {
      grid-template-columns: 220px minmax(0, 1fr);
    }
  }

  @media (max-width: 720px) {
    .layout {
      display: flex;
      min-height: 0;
    }

    nav:not(:popover-open) {
      display: none;
    }

    .place {
      align-items: center;
      min-height: 44px;
    }

    section {
      flex: 1;
      margin: 0 -14px -20px;
      border-width: 1px 0 0;
      border-radius: 0;
    }
  }
</style>
