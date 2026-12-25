<script lang="ts">
  import * as api from '../api';
  import type { Period, Tally } from '../api';
  import { getDesk } from '../desk.svelte';
  import { collection, SITES } from '../games/collection.svelte';
  import LinkAccount from '../games/LinkAccount.svelte';
  import { Lookup } from '../ui/lookup.svelte';
  import ShareBar from '../ui/ShareBar.svelte';

  const desk = getDesk();
  const PERIODS: { value: Period; label: string }[] = [
    { value: 'all', label: 'All time' },
    { value: 'year', label: 'Last 12 months' },
    { value: 'quarter', label: 'Last 3 months' },
  ];

  let period = $state<Period>('all');
  let speed = $state('');

  const found = new Lookup(
    () => {
      void collection.version;
      return collection.accounts.length ? { period, speed } : undefined;
    },
    ({ period, speed }) => api.profile(period, speed),
  );
  /** All of them, also while one is chosen. */
  const speeds = new Lookup(
    () => (collection.accounts.length ? collection.version : undefined),
    async () => (await api.profile('all', '')).speeds.map(({ name }) => name),
  );

  const count = ({ won, drawn, lost }: Tally) => won + drawn + lost;
  const score = (tally: Tally) =>
    count(tally) ? Math.round(((tally.won + tally.drawn / 2) / count(tally)) * 100) : 0;
  const siteOf = (id: number) => {
    const source = collection.accounts.find((account) => account.id === id);
    return source && source.kind !== 'database' ? SITES[source.kind] : '';
  };
  const capital = (text: string) => text.charAt(0).toUpperCase() + text.slice(1);
</script>

{#snippet row(name: string, tally: Tally, side = '')}
  <tr>
    <th scope="row">
      {name}{#if side}<small>{side}</small>{/if}
    </th>
    <td>{count(tally).toLocaleString()}</td>
    <td>{score(tally)}%</td>
    <td class="bar">
      <ShareBar parts={[tally.won, tally.drawn, tally.lost]} labels={['Won', 'Drawn', 'Lost']} />
    </td>
  </tr>
{/snippet}

{#snippet head(title: string)}
  <thead>
    <tr>
      <th scope="col">{title}</th>
      <th scope="col">Games</th>
      <th scope="col">Score</th>
      <th scope="col" class="bar">Won, drawn, lost</th>
    </tr>
  </thead>
{/snippet}

<main class="page">
  <header>
    <h1>Your chess</h1>
    {#if collection.accounts.length}
      <select aria-label="Period" bind:value={period}>
        {#each PERIODS as { value, label } (value)}<option {value}>{label}</option>{/each}
      </select>
      <select aria-label="Speed" bind:value={speed}>
        <option value="">Every speed</option>
        {#each speeds.answer ?? [] as name (name)}<option value={name}>{capital(name)}</option>
        {/each}
      </select>
    {/if}
  </header>

  {#if !collection.accounts.length}
    {#if collection.isLoaded}
      <p>Link your accounts to see one set of statistics for all of them.</p>
      <div class="link-box"><LinkAccount /></div>
    {/if}
  {:else if found.problem}
    <p role="alert">{found.problem}</p>
  {:else if found.answer && count(found.answer.total)}
    {const { total, white, black, speeds, openings, ratings } = $derived(found.answer)}
    <div class="columns numbers">
      <div>
        <table class="panel">
          {@render head('Overall')}
          <tbody>
            {@render row('All games', total)}
            {@render row('As White', white)}
            {@render row('As Black', black)}
          </tbody>
        </table>
        <table class="panel">
          {@render head('Speed')}
          <tbody>
            {#each speeds as tally (tally.name)}{@render row(capital(tally.name), tally)}{/each}
          </tbody>
        </table>
        {#if ratings.length}
          <table class="panel">
            <thead>
              <tr>
                <th scope="col">Rating now</th>
                <th scope="col">Site</th>
                <th scope="col">Rating</th>
              </tr>
            </thead>
            <tbody>
              {#each ratings as { source, speed, rating } (`${source} ${speed}`)}
                <tr>
                  <th scope="row">{capital(speed)}</th>
                  <td>{siteOf(source)}</td>
                  <td>{rating}</td>
                </tr>
              {/each}
            </tbody>
          </table>
        {/if}
      </div>
      <table class="panel">
        {@render head('Openings you play most')}
        <tbody>
          {#each openings as tally (`${tally.name} ${tally.you}`)}
            {@render row(tally.name, tally, tally.you === 'white' ? 'as White' : 'as Black')}
          {/each}
        </tbody>
      </table>
    </div>
  {:else if found.answer}
    <p class="muted">
      {collection.syncing === undefined ? 'No games in this period.' : 'Getting your games…'}
    </p>
    <p><button type="button" onclick={() => desk.go('games')}>Go to your games</button></p>
  {/if}
</main>

<style>
  header {
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
    align-items: center;
  }

  h1 {
    margin-right: 12px;
  }

  .link-box {
    max-width: 460px;
  }

  .columns {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 420px), 1fr));
    gap: 20px;
    align-items: start;
    max-width: 1200px;
  }

  .columns > div {
    display: grid;
    gap: 20px;
  }

  table {
    width: 100%;
    padding: 8px 14px 12px;
    border-spacing: 0;
  }

  th,
  td {
    padding: 6px 0 6px 12px;
    text-align: right;
  }

  th:first-child {
    padding-left: 0;
    text-align: left;
  }

  thead th {
    font-size: 0.875rem;
    font-weight: 400;
    color: var(--muted);
  }

  thead th:first-child {
    font-size: 1rem;
    font-weight: 650;
    color: var(--text);
  }

  tbody th {
    font-weight: 400;
  }

  small {
    margin-left: 6px;
    color: var(--muted);
  }

  .bar {
    width: 38%;
    min-width: 110px;
  }
</style>
