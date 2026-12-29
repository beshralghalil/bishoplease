<script lang="ts">
  import * as api from '../api';
  import type { GameQuery, Scope, Source } from '../api';
  import { getDesk } from '../desk.svelte';
  import { small } from '../ui/device';
  import Icon from '../ui/Icon.svelte';
  import { Lookup } from '../ui/lookup.svelte';
  import { collection } from './collection.svelte';
  import GameList from './GameList.svelte';

  interface Props {
    source: Source | undefined;
    scope: Scope;
    /** Filters to start with. */
    first: Partial<GameQuery> | undefined;
  }

  let { source, scope, first }: Props = $props();

  const desk = getDesk();
  const PAGE = 100;
  const TYPING_PAUSE = 250;

  let player = $state('');
  let event = $state('');
  let opening = $state('');
  let minRating = $state<number | null>(null);
  let outcome = $state<GameQuery['outcome'] | ''>('');
  let fen = $derived(first?.fen);
  let shown = $derived(first?.shown);
  /** A small screen shows the other filters when asked. */
  let isFiltering = $state(false);
  const count = $derived([event, opening, minRating, outcome, fen, shown].filter(Boolean).length);

  const filters = $derived({
    scope,
    source: source?.id,
    player,
    event,
    opening,
    minRating: minRating || undefined,
    outcome: outcome || undefined,
    fen,
    shown,
  });
  /** Any other filter starts from the first page again. */
  let skip = $derived.by(() => {
    void filters;
    return 0;
  });

  const found = new Lookup(
    () => {
      void collection.version;
      return { ...filters, skip };
    },
    api.searchGames,
    TYPING_PAUSE,
  );
  const total = $derived(found.answer?.total ?? 0);
  const isYours = $derived(scope === 'accounts');
</script>

<header>
  <input type="search" aria-label="Player" placeholder="Player" bind:value={player} />
  {#if small.current}
    <button
      type="button"
      class="filters"
      aria-expanded={isFiltering}
      onclick={() => (isFiltering = !isFiltering)}
    >
      <Icon name="filter" />Filters{count ? ` (${count})` : ''}
    </button>
  {/if}
  {#if isFiltering || !small.current}
    <input type="search" aria-label="Opening" placeholder="Opening" bind:value={opening} />
    <input type="search" aria-label="Event" placeholder="Event" bind:value={event} />
    <input
      type="number"
      aria-label="Lowest rating"
      placeholder="Rating from"
      min="0"
      max="4000"
      step="100"
      bind:value={minRating}
    />
    <select aria-label="Result" bind:value={outcome}>
      <option value="">Any result</option>
      {#if isYours}
        <option value="won">You won</option>
        <option value="lost">You lost</option>
      {:else}
        <option value="white">White won</option>
        <option value="black">Black won</option>
      {/if}
      <option value="draw">Draw</option>
    </select>
    {#if shown}
      <select
        aria-label="The pieces"
        bind:value={() => shown?.by, (by) => shown && by && (shown = { ...shown, by })}
      >
        <option value="squares">On these squares</option>
        <option value="material">Exactly these pieces, anywhere</option>
      </select>
    {/if}
    {#if fen || shown}
      <button type="button" onclick={() => (fen = shown = undefined)}>Any position</button>
    {:else}
      <button
        type="button"
        title="Only games that reached the position on the board"
        disabled={!desk.study.current}
        onclick={() => (fen = desk.study.current?.fen)}
      >
        Position on the board
      </button>
      <button
        type="button"
        title="Games with some pieces that you put on a board"
        onclick={desk.setUp}
      >
        Pieces…
      </button>
    {/if}
  {/if}
</header>

<div class="results" aria-busy={found.isBusy}>
  {#if found.problem}
    <p role="alert">{found.problem}</p>
  {:else if found.answer?.games.length}
    <GameList games={found.answer.games} onopen={({ id, at }) => desk.openFound(id, at)} />
  {:else if found.answer}
    <p class="muted">No game matches.</p>
  {/if}
</div>

<footer>
  <span class="muted numbers" role="status">
    {#if total}
      {(skip + 1).toLocaleString()} to {Math.min(skip + PAGE, total).toLocaleString()} of
      {total.toLocaleString()}
      {fen ? 'that reached the position' : shown ? 'with these pieces' : ''}
    {/if}
  </span>
  <button
    type="button"
    title="Puts the games of this page into one map, so you see where they split"
    disabled={(found.answer?.games.length ?? 0) < 2}
    onclick={() => desk.openMerged(found.answer?.games ?? [])}
  >
    Merge <span class="words">into one map</span>
  </button>
  <button type="button" disabled={skip === 0} onclick={() => (skip -= PAGE)}>Newer</button>
  <button type="button" disabled={skip + PAGE >= total} onclick={() => (skip += PAGE)}>
    Older
  </button>
</footer>

<style>
  header,
  footer {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    padding: 12px;
  }

  header {
    border-bottom: 1px solid var(--border);
  }

  header input {
    flex: 1 1 110px;
    min-width: 0;
  }

  @media (max-width: 720px) {
    header input:first-child {
      flex: 1 0 55%;
    }

    footer {
      flex-wrap: nowrap;
      gap: 6px;
    }

    footer button {
      padding-inline: 10px;
    }
  }

  .filters {
    display: flex;
    gap: 6px;
    align-items: center;
  }

  .results {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
  }

  .results > p {
    padding: 14px 16px;
  }

  footer {
    align-items: center;
    padding-block: 8px;
    border-top: 1px solid var(--border);
  }

  footer span {
    margin-right: auto;
  }
</style>
