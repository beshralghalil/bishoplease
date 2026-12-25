<script lang="ts">
  import * as api from '../api';
  import type { SavedGame } from '../api';
  import { matches } from '../settings/definitions';
  import type { Study } from '../study.svelte';
  import Dialog from '../ui/Dialog.svelte';
  import IconButton from '../ui/IconButton.svelte';
  import { notices } from '../ui/notices.svelte';

  interface Props {
    study: Study;
    /** Runs before another game replaces the open one. */
    onopen: () => void;
    onclose: () => void;
  }

  let { study, onopen, onclose }: Props = $props();

  let games = $state.raw<SavedGame[]>([]);
  let query = $state('');
  let text = $state('');
  let isBusy = $state(false);
  let deleting = $state<string>();

  const found = $derived(
    games.filter(({ name, white, black, date }) => matches(query, name, white, black, date)),
  );
  const day = new Intl.DateTimeFormat(undefined, { dateStyle: 'medium' });

  async function refresh() {
    games = (await notices.attempt(api.listGames)) ?? [];
  }
  void refresh();

  async function open(name: string) {
    onopen();
    if (await study.open(() => api.openGame(name))) onclose();
  }

  async function add(read: () => Promise<string[]>) {
    isBusy = true;
    const names = (await notices.attempt(read)) ?? [];
    isBusy = false;
    const [only] = names;
    if (names.length === 1 && only) return open(only);
    if (names.length) {
      notices.tell(`Added ${names.length} games.`);
      await refresh();
    }
  }

  function paste(event: SubmitEvent) {
    event.preventDefault();
    if (text.trim()) void add(() => api.importText(text));
  }

  async function remove(name: string) {
    const isOpen = study.name === name;
    if (isOpen) onopen();
    await notices.attempt(() => api.deleteGame(name));
    deleting = undefined;
    if (isOpen) await study.open(api.newGame);
    await refresh();
  }
</script>

<Dialog title="Open a game" width="640px" {onclose}>
  <form onsubmit={paste}>
    <textarea
      rows="2"
      aria-label="Link, PGN or FEN"
      placeholder="Paste a Lichess or Chess.com link, a PGN or a FEN"
      bind:value={text}></textarea>
    <div class="buttons">
      <button type="submit" class="primary" disabled={isBusy || !text.trim()}>
        {isBusy ? 'Opening…' : 'Open'}
      </button>
      <button type="button" disabled={isBusy} onclick={() => add(api.importFile)}>
        Choose a PGN file
      </button>
    </div>
  </form>

  <div class="saved">
    <h3>Saved games</h3>
    <input type="search" placeholder="Search" aria-label="Search games" bind:value={query} />
  </div>
  <ul>
    {#each found as { name, result, modified } (name)}
      <li>
        <button
          type="button"
          class="game"
          aria-current={study.name === name}
          onclick={() => open(name)}
        >
          <span class="name">{name}</span>
          {#if result && result !== '*'}<span class="numbers">{result}</span>{/if}
          <span class="muted date">{day.format(modified * 1000)}</span>
        </button>
        {#if deleting === name}
          <button type="button" class="danger" onclick={() => remove(name)}>Delete for good</button>
          <button type="button" onclick={() => (deleting = undefined)}>Keep</button>
        {:else}
          <IconButton icon="trash" label="Delete {name}" onclick={() => (deleting = name)} />
        {/if}
      </li>
    {:else}
      <li class="muted">
        {games.length
          ? 'No game matches your search.'
          : 'Games you analyse are saved here by themselves.'}
      </li>
    {/each}
  </ul>
</Dialog>

<style>
  textarea {
    width: 100%;
    resize: vertical;
  }

  .buttons,
  .saved,
  li {
    display: flex;
    gap: 8px;
    align-items: center;
  }

  .saved {
    justify-content: space-between;
  }

  h3 {
    font-size: 1rem;
  }

  ul {
    height: min(320px, 40dvh);
    overflow-y: auto;
  }

  .game {
    display: flex;
    flex: 1;
    gap: 12px;
    min-width: 0;
    text-align: left;
    background: none;
    border-color: transparent;
  }

  .game[aria-current='true'] {
    background: var(--accent-soft);
  }

  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .date {
    margin-left: auto;
    white-space: nowrap;
  }

  .danger {
    color: var(--danger);
    border-color: var(--danger);
  }
</style>
