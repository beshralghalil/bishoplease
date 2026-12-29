<script lang="ts">
  import type { FoundGame } from '../api';
  import { nameSpeed } from '../accounts/rules';
  import { collection, SITES } from '../games/collection.svelte';
  import { ratingTrends } from '../games/found';
  import { t } from '../language/language.svelte';

  let { games }: { games: FoundGame[] } = $props();

  const SHOWN = 3;
  const [WIDTH, HEIGHT] = [96, 28];
  const trends = $derived(ratingTrends(games).slice(0, SHOWN));

  function siteOf(source: number): string {
    const kind = collection.sources.find(({ id }) => id === source)?.kind;
    return kind && kind !== 'database' ? SITES[kind] : '';
  }

  function draw(ratings: number[]): string {
    const [low, high] = [Math.min(...ratings), Math.max(...ratings)];
    return ratings
      .map((rating, index) => {
        const x = (index / (ratings.length - 1)) * WIDTH;
        const y = HEIGHT - ((rating - low) / (high - low || 1)) * HEIGHT;
        return `${x.toFixed(1)},${y.toFixed(1)}`;
      })
      .join(' ');
  }
</script>

{#if trends.length}
  <section class="panel" aria-labelledby="ratings">
    <h2 id="ratings">{t('Your ratings')}</h2>
    <ul>
      {#each trends as { source, speed, ratings } (`${source} ${speed}`)}
        {const change = $derived(ratings.at(-1)! - ratings[0]!)}
        <li>
          <span class="speed">
            <b>{nameSpeed(speed)}</b>
            <small class="muted">{siteOf(source)}</small>
          </span>
          <svg
            viewBox="-2 -2 {WIDTH + 4} {HEIGHT + 4}"
            width={WIDTH}
            height={HEIGHT}
            preserveAspectRatio="none"
            aria-hidden="true"
          >
            <polyline points={draw(ratings)} />
          </svg>
          <span class="rating numbers">
            <b>{ratings.at(-1)}</b>
            <small class={change < 0 ? 'down' : 'up'}>
              {t('{change} in {n} games', {
                change: `${change < 0 ? '−' : '+'}${Math.abs(change)}`,
                n: ratings.length,
              })}
            </small>
          </span>
        </li>
      {/each}
    </ul>
  </section>
{/if}

<style>
  li {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) 6.75rem;
    gap: 14px;
    align-items: center;
    padding-block: 7px;
  }

  li + li {
    border-top: 1px solid var(--border);
  }

  svg {
    justify-self: end;
    max-width: 100%;
  }

  .speed,
  .rating {
    display: grid;
  }

  .speed b::first-letter {
    text-transform: uppercase;
  }

  .rating {
    text-align: end;
  }

  .rating b {
    font-size: 1.1875rem;
    line-height: 1.2;
  }

  .up {
    color: var(--accent);
  }

  .down {
    color: var(--danger);
  }

  polyline {
    fill: none;
    stroke: var(--accent);
    stroke-width: 2;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
</style>
