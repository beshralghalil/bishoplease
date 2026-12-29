<script lang="ts">
  import { t } from '../language/language.svelte';
  import { tick } from 'svelte';
  import type { MoveNode } from '../api';
  import { lineThrough } from '../map/lines';
  import Badge from '../review/Badge.svelte';
  import { isBad, isKey, type Label } from '../review/judge';
  import { settings } from '../settings/settings.svelte';
  import { describeResult } from '../play/endings';
  import type { Study } from '../study.svelte';
  import Icon from '../ui/Icon.svelte';
  import { moveNumber, symbolText } from './notation';
  import San from './San.svelte';
  import { showSpent, timesSpent } from './times';

  /** `labels` come from the review. */
  let { study, labels }: { study: Study; labels?: ReadonlyMap<number, Label> } = $props();

  interface Row {
    number: number;
    white?: MoveNode;
    black?: MoveNode;
  }

  const line = $derived(lineThrough(study.nodes, study.currentId));
  const rows = $derived.by(() => {
    const rows: Row[] = [];
    for (const node of line) {
      const { number, color } = moveNumber(node.fen);
      if (rows.at(-1)?.number !== number) rows.push({ number });
      rows.at(-1)![color] = node;
    }
    return rows;
  });
  const opening = $derived(
    line.findLast((node) => node.opening)?.opening ?? study.headers.Opening ?? '',
  );
  const result = $derived(describeResult(study.headers, study.ending));
  const spent = $derived(
    settings.values.moveTimes ? timesSpent(line, study.headers.TimeControl) : new Map(),
  );
  /** One very long think should not flatten all the others. */
  const longest = $derived.by(() => {
    const times = [...spent.values()].sort((a, b) => a - b);
    return Math.max(1000, times[Math.floor(times.length * 0.95)] ?? 0);
  });
  /** Moves from here on are not part of the game. */
  const branch = $derived(study.branch ? line.findIndex(({ id }) => id === study.branch!.id) : -1);
  const sideLine = $derived(new Set(branch < 0 ? [] : line.slice(branch).map(({ id }) => id)));

  function follow(list: HTMLElement) {
    $effect(() => {
      void study.currentId;
      void tick().then(() => {
        list.querySelector('[aria-current=true]')?.scrollIntoView({ block: 'nearest' });
      });
    });
  }
</script>

{#snippet move(node: MoveNode | undefined, color: 'white' | 'black')}
  {#if node}
    {const label = $derived(labels?.get(node.id))}
    <button
      type="button"
      class={{ side: sideLine.has(node.id) }}
      aria-current={node.id === study.currentId}
      tabindex="-1"
      onclick={() => study.select(node.id)}
    >
      <span><San san={node.san} {color} />{node.symbols.map(symbolText).join('')}</span>
      {#if label && (isKey(label) || isBad(label))}<Badge {label} />{/if}
    </button>
  {:else}
    <span class="muted">…</span>
  {/if}
{/snippet}

{#snippet time(node: MoveNode | undefined, color: 'white' | 'black')}
  {const taken = $derived(node && spent.get(node.id))}
  {#if taken !== undefined}
    <span class={['time', color]}>
      <i style:width="{Math.min(1, taken / longest) * 100}%"></i>{showSpent(taken)}
    </span>
  {/if}
{/snippet}

<section class="panel" aria-label={t('Move list')}>
  {#if opening}<h3><Icon name="learn" />{opening}</h3>{/if}
  <ol dir={rows.length ? 'ltr' : undefined} class={{ timed: spent.size > 0 }} {@attach follow}>
    {#each rows as { number, white, black } (number)}
      <li>
        <span class="muted numbers">{number}.</span>
        {@render move(white, 'white')}
        {#if black}{@render move(black, 'black')}{:else}<span></span>{/if}
        {#if spent.size}
          <span class="times numbers">
            {@render time(white, 'white')}{@render time(black, 'black')}
          </span>
        {/if}
      </li>
    {:else}
      <li class="empty muted">{t('No moves yet')}</li>
    {/each}
  </ol>
  {#if result}<p class="result">{result}</p>{/if}
</section>

<style>
  section {
    display: flex;
    flex: 1 1 200px;
    flex-direction: column;
    min-height: 140px;
  }

  h3 {
    display: flex;
    gap: 8px;
    align-items: center;
    padding: 8px 14px;
    font-size: 0.875rem;
    font-weight: 600;
    color: var(--muted);
    border-bottom: 1px solid var(--border);
  }

  ol {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
  }

  .result {
    padding: 8px 14px;
    font-weight: 600;
    border-top: 1px solid var(--border);
  }

  li {
    display: grid;
    grid-template-columns: 2.9rem repeat(2, minmax(0, 9rem));
    align-items: center;
    min-height: 32px;
    padding-inline-end: 8px;
  }

  .timed li {
    grid-template-columns: 2.9rem repeat(2, minmax(0, 9rem)) minmax(72px, 1fr);
  }

  li:nth-child(even) {
    background: color-mix(in oklab, var(--text) 4%, transparent);
  }

  li > .numbers:first-child {
    padding-inline-start: 14px;
  }

  .empty {
    display: block;
    padding: 6px 14px;
  }

  button {
    display: flex;
    gap: 6px;
    align-items: center;
    justify-self: start;
    max-width: 100%;
    margin-inline-end: 6px;
    padding: 3px 8px;
    font-weight: 600;
    text-align: start;
    white-space: nowrap;
    background: none;
    border: 0;
  }

  button:hover {
    background: var(--accent-soft);
  }

  button[aria-current='true'] {
    background: color-mix(in oklab, var(--text) 18%, transparent);
  }

  .side {
    border-inline-start: 3px solid var(--side-line);
    border-radius: 0 6px 6px 0;
  }

  .times {
    display: grid;
    gap: 1px;
  }

  .time {
    display: grid;
    grid-template-columns: 1fr 2.6rem;
    align-items: center;
    font-size: 0.75rem;
    line-height: 1.15;
    color: var(--muted);
    text-align: end;
  }

  .time i {
    justify-self: end;
    height: 8px;
    min-width: 2px;
    border: 1px solid var(--muted);
    border-radius: 2px;
  }

  .time.white i {
    background: var(--white-side);
  }

  .time.black i {
    background: var(--black-side);
  }
</style>
