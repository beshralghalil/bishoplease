<script lang="ts">
  import * as api from '../api';
  import type { SavedGame } from '../api';
  import { getDesk } from '../desk.svelte';
  import { locale, t } from '../language/language.svelte';
  import { matches } from '../settings/definitions';
  import IconButton from '../ui/IconButton.svelte';
  import { notices } from '../ui/notices.svelte';

  interface Props {
    games: SavedGame[];
    folders: string[];
    /** Missing means every folder. */
    folder: string | undefined;
    onchange: () => Promise<void>;
    ondeletefolder: (folder: string) => void;
  }

  let { games, folders, folder, onchange, ondeletefolder }: Props = $props();

  const desk = getDesk();
  const { study } = desk;

  let query = $state('');
  /** The row that asks a question. */
  let asking = $state.raw<{ name: string; what: 'delete' | 'move' }>();

  const inFolder = $derived(
    folder === undefined ? games : games.filter((game) => game.folder === folder),
  );
  const found = $derived(
    inFolder.filter(({ name, white, black, date }) => matches(query, name, white, black, date)),
  );
  const day = new Intl.DateTimeFormat(locale(), { dateStyle: 'medium' });

  const titleOf = ({ name, folder }: SavedGame) => (folder ? name.slice(folder.length + 1) : name);

  async function remove(name: string) {
    asking = undefined;
    const isOpen = study.name === name;
    await notices.attempt(() => api.deleteGame(name));
    if (isOpen) {
      desk.game.leave();
      await study.open(() => api.newGame());
    }
    await onchange();
  }

  async function move(name: string, target: string) {
    asking = undefined;
    const moved = await notices.attempt(() => api.moveGame(name, target));
    if (moved && study.name === name) study.name = moved;
    await onchange();
  }
</script>

<header>
  <input
    type="search"
    placeholder={t('Search')}
    aria-label={t('Search saved games')}
    bind:value={query}
  />
  {#if folder !== undefined && !inFolder.length}
    <button type="button" onclick={() => ondeletefolder(folder)}>{t('Delete this folder')}</button>
  {/if}
</header>
<ul>
  {#each found as game (game.name)}
    {const { name, result, modified } = $derived(game)}
    {const title = $derived(titleOf(game))}
    <li>
      <button
        type="button"
        class="game"
        aria-current={study.name === name}
        onclick={() => desk.openSaved(name)}
      >
        <span class="name" dir="auto">{title}</span>
        {#if folder === undefined && game.folder}<span class="muted">{game.folder}</span>{/if}
        {#if result && result !== '*'}<span class="numbers">{result}</span>{/if}
        <span class="muted date">{day.format(modified * 1000)}</span>
      </button>
      {#if asking?.name === name && asking.what === 'delete'}
        <button type="button" class="danger" onclick={() => remove(name)}>
          {t('Delete for good')}
        </button>
        <button type="button" onclick={() => (asking = undefined)}>{t('Keep')}</button>
      {:else if asking?.name === name}
        <select
          aria-label={t('Move {title} to', { title })}
          value={game.folder}
          onchange={(event) => move(name, event.currentTarget.value)}
        >
          <option value="">{t('No folder')}</option>
          {#each folders as folder (folder)}<option value={folder}>{folder}</option>{/each}
        </select>
        <button type="button" onclick={() => (asking = undefined)}>{t('Cancel')}</button>
      {:else}
        {#if folders.length}
          <IconButton
            icon="open"
            label={t('Move {title} to a folder', { title })}
            onclick={() => (asking = { name, what: 'move' })}
          />
        {/if}
        <IconButton
          icon="trash"
          label={t('Delete {title}', { title })}
          onclick={() => (asking = { name, what: 'delete' })}
        />
      {/if}
    </li>
  {:else}
    <li class="empty muted">
      {#if inFolder.length}
        {t('No game matches your search.')}
      {:else if folder === undefined}
        {t('Games you analyse or play are saved here by themselves.')}
      {:else}
        {t('This folder is empty. Move a game here from the list of all games.')}
      {/if}
    </li>
  {/each}
</ul>

<style>
  header {
    display: flex;
    gap: 8px;
    padding: 12px;
    border-bottom: 1px solid var(--border);
  }

  input {
    flex: 1;
    max-width: 320px;
  }

  ul {
    flex: 1;
    min-height: 0;
    padding: 6px;
    overflow-y: auto;
  }

  li {
    display: flex;
    gap: 6px;
    align-items: center;
  }

  .empty {
    padding: 10px;
  }

  .game {
    display: flex;
    flex: 1;
    gap: 12px;
    min-width: 0;
    text-align: start;
    background: none;
    border-color: transparent;
  }

  .game:hover {
    background: var(--accent-soft);
  }

  .game[aria-current='true'] {
    font-weight: 650;
  }

  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .game .numbers {
    white-space: nowrap;
  }

  .date {
    margin-inline-start: auto;
    white-space: nowrap;
  }

  .danger {
    color: var(--danger);
    border-color: var(--danger);
  }

  /* The name gets a row of its own. */
  @media (max-width: 720px) {
    input {
      max-width: none;
    }

    li {
      border-bottom: 1px solid var(--border);
    }

    .game {
      flex-wrap: wrap;
      gap: 0 12px;
      font-size: 0.875rem;
    }

    .name {
      flex: 1 0 100%;
      max-width: 100%;
      font-size: 0.9375rem;
      font-weight: 600;
    }

    .date {
      margin: 0;
    }
  }
</style>
