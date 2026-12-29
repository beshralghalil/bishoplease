<script lang="ts">
  import * as api from '../api';
  import type { Period, Tally } from '../api';
  import { getDesk } from '../desk.svelte';
  import { collection } from '../games/collection.svelte';
  import { showNumber, t } from '../language/language.svelte';
  import { nameSpeed } from './rules';
  import { Lookup } from '../ui/lookup.svelte';
  import ShareBar from '../ui/ShareBar.svelte';

  const desk = getDesk();
  const PERIODS: { value: Period; label: string }[] = [
    { value: 'all', label: t('All time') },
    { value: 'year', label: t('Last 12 months') },
    { value: 'quarter', label: t('Last 3 months') },
  ];

  let period = $state<Period>('all');
  let speed = $state('');

  const found = new Lookup(
    () => {
      void collection.version;
      return collection.own.length ? { period, speed } : undefined;
    },
    ({ period, speed }) => api.profile(period, speed),
  );
  /** All of them, also while one is chosen. */
  const speeds = new Lookup(
    () => (collection.own.length ? collection.version : undefined),
    async () => (await api.profile('all', '')).speeds.map(({ name }) => name),
  );

  const count = ({ won, drawn, lost }: Tally) => won + drawn + lost;
  const score = (tally: Tally) =>
    count(tally) ? Math.round(((tally.won + tally.drawn / 2) / count(tally)) * 100) : 0;
</script>

{#snippet row(name: string, tally: Tally, side = '')}
  <tr>
    <th scope="row">
      {name}{#if side}<small>{side}</small>{/if}
    </th>
    <td>{showNumber(count(tally))}</td>
    <td>{score(tally)}%</td>
    <td class="bar">
      <ShareBar
        parts={[tally.won, tally.drawn, tally.lost]}
        labels={[t('Won'), t('Drawn'), t('Lost')]}
      />
    </td>
  </tr>
{/snippet}

{#snippet head(title: string)}
  <thead>
    <tr>
      <th scope="col">{title}</th>
      <th scope="col">{t('Games')}</th>
      <th scope="col">{t('Score')}</th>
      <th scope="col" class="bar">{t('Won, drawn, lost')}</th>
    </tr>
  </thead>
{/snippet}

<section aria-label={t('Statistics')}>
  <header>
    <h2>{t('Results of {name}', { name: collection.person?.name ?? '' })}</h2>
    <select aria-label={t('Period')} bind:value={period}>
      {#each PERIODS as { value, label } (value)}<option {value}>{label}</option>{/each}
    </select>
    <select aria-label={t('Speed')} bind:value={speed}>
      <option value="">{t('Every speed')}</option>
      {#each speeds.answer ?? [] as name (name)}<option value={name}>
          {nameSpeed(name)}
        </option>{/each}
    </select>
  </header>

  {#if found.problem}
    <p role="alert">{found.problem}</p>
  {:else if found.answer && count(found.answer.total)}
    {const { total, white, black, speeds, openings } = $derived(found.answer)}
    <div class="columns numbers">
      <div>
        <table class="panel">
          {@render head(t('Overall'))}
          <tbody>
            {@render row(t('All games'), total)}
            {@render row(t('As White'), white)}
            {@render row(t('As Black'), black)}
          </tbody>
        </table>
        <table class="panel">
          {@render head(t('Speed'))}
          <tbody>
            {#each speeds as tally (tally.name)}{@render row(nameSpeed(tally.name), tally)}{/each}
          </tbody>
        </table>
      </div>
      <table class="panel">
        {@render head(t('Openings you play most'))}
        <tbody>
          {#each openings as tally (`${tally.name} ${tally.you}`)}
            {@render row(tally.name, tally, t(tally.you === 'white' ? 'as White' : 'as Black'))}
          {/each}
        </tbody>
      </table>
    </div>
  {:else if found.answer}
    <p class="muted">
      {collection.syncing ? t('Getting your games…') : t('No games in this period.')}
    </p>
    <p><button type="button" onclick={() => desk.go('games')}>{t('Go to your games')}</button></p>
  {/if}
</section>

<style>
  section {
    display: grid;
    gap: 16px;
    min-width: 0;
  }

  header {
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
    align-items: center;
  }

  h2 {
    margin-inline-end: auto;
    font-size: 1.25rem;
  }

  .columns {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 380px), 1fr));
    gap: 20px;
    align-items: start;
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
    padding-block: 6px;
    padding-inline: 12px 0;
    text-align: end;
  }

  th:first-child {
    padding-inline-start: 0;
    text-align: start;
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
    margin-inline-start: 6px;
    color: var(--muted);
  }

  .bar {
    width: 38%;
    min-width: 110px;
  }
</style>
