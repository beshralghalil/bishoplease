<script lang="ts">
  import { t } from '../language/language.svelte';
  import { tick } from 'svelte';
  import { lineThrough } from '../map/lines';
  import type { Study } from '../study.svelte';
  import { moveNumber } from './notation';
  import San from './San.svelte';

  /** All moves in one row that scrolls sideways, for screens without room for a list. */
  let { study }: { study: Study } = $props();

  const line = $derived(lineThrough(study.nodes, study.currentId));

  function follow(list: HTMLElement) {
    $effect(() => {
      void study.currentId;
      void tick().then(() => {
        list
          .querySelector('[aria-current=true]')
          ?.scrollIntoView({ block: 'nearest', inline: 'center' });
      });
    });
  }
</script>

<ol dir={line.length ? 'ltr' : undefined} aria-label={t('Moves')} {@attach follow}>
  {#each line as { id, fen, san }, index (id)}
    {const { number, color } = $derived(moveNumber(fen))}
    <li>
      {#if color === 'white' || index === 0}
        <span class="muted numbers">{number}{color === 'white' ? '.' : '…'}</span>
      {/if}
      <button
        type="button"
        class="quiet"
        aria-current={id === study.currentId}
        onclick={() => study.select(id)}
      >
        <San {san} {color} />
      </button>
    </li>
  {:else}
    <li class="muted">{t('The moves show up here.')}</li>
  {/each}
</ol>

<style>
  ol {
    display: flex;
    flex: none;
    gap: 2px;
    align-items: center;
    height: 48px;
    padding-inline: 12px;
    overflow: auto hidden;
    white-space: nowrap;
    scrollbar-width: none;
    background: var(--surface);
    border-bottom: 1px solid var(--border);
  }

  li {
    display: flex;
    flex: none;
    align-items: center;
  }

  .numbers {
    margin-inline-start: 6px;
    font-size: 0.875rem;
  }

  button {
    padding: 4px 7px;
    font-weight: 600;
  }

  [aria-current='true'] {
    background: color-mix(in oklab, var(--text) 16%, transparent);
  }
</style>
