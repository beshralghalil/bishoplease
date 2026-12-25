<script lang="ts">
  import { tick } from 'svelte';
  import type { MoveNode } from '../api';
  import { lineThrough } from '../map/lines';
  import { LABELS, type Label } from '../review/judge';
  import { settings } from '../settings/settings.svelte';
  import type { Study } from '../study.svelte';
  import { moveNumber, showSan, symbolText } from './notation';

  /** `labels` come from the game report. */
  let { study, labels }: { study: Study; labels?: ReadonlyMap<number, Label> } = $props();

  interface Row {
    number: number;
    white?: MoveNode;
    black?: MoveNode;
  }

  const rows = $derived.by(() => {
    const rows: Row[] = [];
    for (const node of lineThrough(study.nodes, study.currentId)) {
      const { number, color } = moveNumber(node.fen);
      if (rows.at(-1)?.number !== number) rows.push({ number });
      rows.at(-1)![color] = node;
    }
    return rows;
  });

  function follow(list: HTMLElement) {
    $effect(() => {
      void study.currentId;
      void tick().then(() => {
        list.querySelector('[aria-current=true]')?.scrollIntoView({ block: 'nearest' });
      });
    });
  }
</script>

{#snippet move(node: MoveNode | undefined)}
  {#if node}
    {const label = $derived(labels?.get(node.id))}
    <button
      type="button"
      aria-current={node.id === study.currentId}
      tabindex="-1"
      onclick={() => study.select(node.id)}
    >
      {showSan(node.san, settings.values.notation === 'symbols')}{node.symbols
        .map(symbolText)
        .join('')}{#if label}<span class={label} title={LABELS[label].name}>
          {LABELS[label].symbol}
        </span>{/if}
    </button>
  {:else}
    <span class="muted">…</span>
  {/if}
{/snippet}

<section class="panel" aria-label="Move list">
  <h2>Moves</h2>
  <ol {@attach follow}>
    {#each rows as { number, white, black } (number)}
      <li>
        <span class="muted numbers">{number}</span>
        {@render move(white)}
        {#if black}{@render move(black)}{/if}
      </li>
    {:else}
      <li class="empty muted">No moves yet</li>
    {/each}
  </ol>
</section>

<style>
  section {
    display: flex;
    flex: 1 1 160px;
    flex-direction: column;
    min-height: 120px;
  }

  h2 {
    padding: 10px 16px 6px;
  }

  ol {
    flex: 1;
    min-height: 0;
    padding: 0 8px 8px;
    overflow-y: auto;
  }

  li {
    display: grid;
    grid-template-columns: 2.25rem 1fr 1fr;
    align-items: baseline;
  }

  li > .numbers {
    padding-right: 8px;
    text-align: right;
  }

  .empty {
    display: block;
    padding: 4px 8px;
  }

  button {
    padding: 2px 8px;
    text-align: left;
    background: none;
    border: 0;
  }

  button:hover {
    background: var(--accent-soft);
  }

  .inaccuracy {
    color: var(--inaccuracy);
  }

  .mistake {
    color: var(--mistake);
  }

  .blunder {
    color: var(--blunder);
  }

  [aria-current='true'] span {
    color: inherit;
  }

  button[aria-current='true'] {
    font-weight: 600;
    color: var(--on-accent);
    background: var(--accent);
  }
</style>
