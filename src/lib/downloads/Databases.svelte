<script lang="ts">
  import * as api from '../api';
  import type { DatabaseOffer } from '../api';
  import { getDesk } from '../desk.svelte';
  import { collection } from '../games/collection.svelte';
  import { Lookup } from '../ui/lookup.svelte';
  import Row from './Row.svelte';

  const desk = getDesk();
  const COLLECTIONS = [
    {
      id: 'broadcasts',
      title: 'Tournaments',
      about:
        'Games of masters from tournaments all over the world, collected by Lichess (CC BY-SA 4.0). About 25 MB and 100 MB on your disk for each month.',
    },
    {
      id: 'elite',
      title: 'Lichess Elite',
      about:
        'Online games between players rated 2300 and higher, without bullet, picked by Nikonoel (CC0). About 100 MB for each month, and 800 MB on your disk.',
    },
  ] as const;
  const MONTH = new Intl.DateTimeFormat(undefined, { month: 'long' });
  const found = new Lookup(() => true, api.databaseOffers);

  let removing = $state<number>();

  /** The names Rust gives them. */
  const titleOf = ({ collection, month }: DatabaseOffer) =>
    `${collection === 'elite' ? 'Lichess Elite' : 'Tournaments'} ${month}`;
  const isInstalled = (offer: DatabaseOffer) =>
    collection.databases.some(({ name }) => name === titleOf(offer));
  const isBusy = $derived(collection.adding !== undefined);

  function years(id: DatabaseOffer['collection']) {
    const offers = (found.answer ?? []).filter((offer) => offer.collection === id);
    return Object.entries(Object.groupBy(offers, ({ month }) => month.slice(0, 4))).reverse();
  }
</script>

<section>
  <h2>Installed</h2>
  {#if collection.adding}
    <p role="status">
      Adding {collection.adding.name}: {collection.adding.progress || 'starting'}. You can do
      something else.
    </p>
  {/if}
  <ul>
    {#each collection.databases as { id, name, games } (id)}
      <Row title={name} about="{games.toLocaleString()} games">
        <button type="button" onclick={() => desk.findGames({ scope: 'databases', source: id })}>
          Search<span class="visually-hidden"> {name}</span>
        </button>
        {#if removing === id}
          <button type="button" class="danger" onclick={() => collection.remove(id)}>
            Remove {games.toLocaleString()} games
          </button>
        {:else}
          <button type="button" onclick={() => (removing = id)}>
            Remove<span class="visually-hidden"> {name}</span>
          </button>
        {/if}
      </Row>
    {:else}
      <li class="muted">
        No database yet. They power the openings and the search, and work offline.
      </li>
    {/each}
  </ul>
  <div class="row">
    <button type="button" disabled={isBusy} onclick={() => collection.importFile()}>
      Add your own PGN file
    </button>
  </div>
</section>

{#if found.problem}
  <p role="alert">{found.problem}</p>
{:else if !found.answer}
  <p class="muted">Looking for databases…</p>
{:else}
  {#each COLLECTIONS as { id, title, about } (id)}
    <section>
      <h2>{title}</h2>
      <p>{about}</p>
      {#each years(id) as [year, offers = []], index (year)}
        <details open={index === 0}>
          <summary><b>{year}</b> <span class="muted">{offers.length} months</span></summary>
          <ul class="months">
            {#each offers as offer (offer.id)}
              {const name = $derived(MONTH.format(new Date(`${offer.month}-15`)))}
              <li>
                <span>{name}</span>
                <small class="muted numbers">
                  {offer.games ? `${offer.games.toLocaleString()} games` : ''}
                </small>
                {#if isInstalled(offer)}
                  <b class="on">Added</b>
                {:else}
                  <button
                    type="button"
                    aria-label="Add {title}, {name} {year}"
                    disabled={isBusy}
                    onclick={() => collection.install(offer.id, titleOf(offer))}
                  >
                    Add
                  </button>
                {/if}
              </li>
            {/each}
          </ul>
        </details>
      {:else}
        <p class="muted">Not available right now.</p>
      {/each}
    </section>
  {/each}
{/if}

<style>
  details {
    border-bottom: 1px solid var(--border);
  }

  summary {
    padding: 8px 0;
    cursor: pointer;
  }

  .months {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(230px, 1fr));
    gap: 8px 24px;
    padding-bottom: 14px;
  }

  .months li {
    display: grid;
    grid-template-columns: 1fr auto;
    align-items: center;
  }

  small {
    grid-row: 2;
  }

  .months button,
  .months .on {
    grid-row: 1 / 3;
    grid-column: 2;
    padding: 3px 12px;
  }

  .danger {
    color: var(--danger);
  }
</style>
