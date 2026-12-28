<script lang="ts">
  import { small } from '../ui/device';
  import * as api from '../api';
  import type { SavedGame, Source } from '../api';
  import { getDesk } from '../desk.svelte';
  import IconButton from '../ui/IconButton.svelte';
  import TaskBar from '../ui/TaskBar.svelte';
  import { notices } from '../ui/notices.svelte';
  import { collection, SITES } from './collection.svelte';
  import FoundGames from './FoundGames.svelte';
  import OpenBox from './OpenBox.svelte';
  import SavedGames from './SavedGames.svelte';

  const desk = getDesk();

  type Place =
    | { kind: 'saved'; folder?: string }
    | { kind: 'found'; source?: Source; scope: 'all' | 'accounts' | 'databases' };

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

  let list: HTMLElement;

  function pick(chosen: typeof place) {
    place = chosen;
    // On a phone the games are below the accounts.
    if (small.current) list.scrollIntoView({ block: 'start' });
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
        <span class="muted numbers">{source.games.toLocaleString()}</span>
      </button>
      {#if removing === source.id}
        <button type="button" class="danger" onclick={() => removeSource(source.id)}>Remove</button>
      {:else}
        <IconButton
          icon="trash"
          label="Remove {source.name} and its games"
          onclick={() => (removing = source.id)}
        />
      {/if}
    </li>
  {/each}
{/snippet}

<main class="page">
  <h1>Games</h1>
  <OpenBox onadded={refresh} />

  <div class="layout">
    <nav aria-label="Where games come from">
      <h2>Saved</h2>
      <ul>
        <li>
          <button
            type="button"
            class="quiet place"
            aria-pressed={isIn()}
            onclick={() => pick({ kind: 'saved' })}
          >
            All saved games <span class="muted numbers">{games.length}</span>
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
            aria-label="Name of the new folder"
            maxlength="60"
            required
            onkeydown={(event) => event.key === 'Escape' && (isAddingFolder = false)}
            {@attach focus}
          />
          <button type="submit" class="primary">Add</button>
        </form>
      {:else}
        <button type="button" class="link" onclick={() => (isAddingFolder = true)}>
          New folder
        </button>
      {/if}

      <h2>
        Accounts
        {#if collection.accounts.length}
          <IconButton
            icon="sync"
            label="Get new games"
            disabled={collection.syncing !== undefined}
            onclick={() => collection.sync()}
          />
        {/if}
      </h2>
      {#if collection.syncing}<TaskBar task={collection.syncing} isTitled />{/if}
      {#each collection.problems as problem (problem)}<p class="problem">{problem}</p>{/each}
      <ul>{@render sourceList(collection.accounts, 'accounts')}</ul>
      <button type="button" class="link" onclick={() => desk.go('accounts')}>
        {collection.accounts.length ? 'Manage accounts' : 'Link an account'}
      </button>

      <h2>Databases</h2>
      <ul>{@render sourceList(collection.databases, 'databases')}</ul>
      {#if collection.adding}<TaskBar task={collection.adding} isTitled />{/if}
      <button type="button" class="link" onclick={() => desk.download('databases')}>
        Add a database
      </button>
    </nav>

    <section class="panel" aria-label="Games" bind:this={list}>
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
    text-align: left;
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
    margin-left: 10px;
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
      flex: none;
      grid-template-columns: minmax(0, 1fr);
    }

    nav,
    section {
      overflow: visible;
    }

    section {
      min-height: 80dvh;
    }
  }
</style>
