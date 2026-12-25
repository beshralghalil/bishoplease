<script lang="ts">
  import * as api from '../api';
  import type { DatabaseOffer } from '../api';
  import Dialog from '../ui/Dialog.svelte';
  import { Lookup } from '../ui/lookup.svelte';
  import { collection } from './collection.svelte';

  let { onclose }: { onclose: () => void } = $props();

  const MONTH = new Intl.DateTimeFormat(undefined, { month: 'long', year: 'numeric' });
  const found = new Lookup(() => true, api.databaseOffers);

  const titleOf = (month: string) => MONTH.format(new Date(`${month}-15`));
  const isInstalled = ({ month }: DatabaseOffer) =>
    collection.databases.some(({ name }) => name.includes(month));
</script>

<Dialog title="Add a database" width="600px" {onclose}>
  <p>
    Tournament games collected by Lichess (CC BY-SA 4.0). They power the openings and the search,
    and work offline once added.
  </p>
  {#if collection.adding}
    <p role="status">
      Adding {collection.adding.name}: {collection.adding.progress || 'starting'}. You can close
      this window.
    </p>
  {/if}
  {#if found.problem}
    <p role="alert">{found.problem}</p>
  {:else if found.answer}
    <ul>
      {#each found.answer as offer (offer.month)}
        {const title = $derived(titleOf(offer.month))}
        <li>
          <span>{title}</span>
          <span class="muted numbers">{offer.games.toLocaleString()} games</span>
          {#if isInstalled(offer)}
            <span class="done">Added</span>
          {:else}
            <button
              type="button"
              aria-label="Add {title}"
              disabled={collection.adding !== undefined}
              onclick={() => collection.install(offer.month, title)}
            >
              Add
            </button>
          {/if}
        </li>
      {/each}
    </ul>
  {:else}
    <p class="muted">Looking for databases…</p>
  {/if}
  <button
    type="button"
    disabled={collection.adding !== undefined}
    onclick={() => collection.importFile()}
  >
    Use your own PGN file
  </button>
</Dialog>

<style>
  ul {
    max-height: min(340px, 45dvh);
    overflow-y: auto;
  }

  li {
    display: grid;
    grid-template-columns: 1fr auto 5rem;
    gap: 16px;
    align-items: center;
    min-height: 44px;
    padding-right: 8px;
    border-bottom: 1px solid var(--border);
  }

  .done {
    text-align: center;
    color: var(--accent);
  }
</style>
