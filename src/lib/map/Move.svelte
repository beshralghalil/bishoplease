<script lang="ts">
  import type { MoveNode } from '../api';
  import { moveNumber, showSan, symbolText } from '../moves/notation';
  import { settings } from '../settings/settings.svelte';
  import { getMapView } from './view.svelte';

  /** `isFirst`: the move starts a row, so Black's move needs its number too. */
  let { node, isFirst }: { node: MoveNode; isFirst: boolean } = $props();

  const { study } = getMapView();
  const isCurrent = $derived(study.currentId === node.id);
  const isOnPath = $derived(study.path.has(node.id));
  const { number, color } = $derived(moveNumber(node.fen));
  const twin = $derived(
    settings.values.joinLines && node.twin !== null ? study.nodes.get(node.twin) : undefined,
  );
</script>

{#if node.name && !isFirst}<span class="name">{node.name}</span>{/if}
<button
  type="button"
  class={['move', { path: isOnPath }]}
  data-move={node.id}
  aria-current={isCurrent}
  tabindex={isCurrent ? 0 : -1}
  onclick={() => study.select(node.id)}
>
  {#if node.parent === null}
    Start
  {:else}
    {#if color === 'white'}<span class="number">{number}.</span>
    {:else if isFirst}<span class="number">{number}…</span>{/if}
    {showSan(node.san, settings.values.notation === 'symbols')}{node.symbols
      .map(symbolText)
      .join('')}
  {/if}
</button>
{#if twin}
  <button type="button" class="twin" title="Same position" onclick={() => study.select(twin.id)}>
    joins {moveNumber(twin.fen).number}{moveNumber(twin.fen).color === 'white' ? '.' : '…'}
    {twin.san || 'the start'}
  </button>
{/if}
{#if settings.values.mapComments && node.comment}
  <span class="comment">{node.comment}</span>
{/if}

<style>
  button {
    padding: 1px 5px;
    color: var(--muted);
    background: none;
    border: 0;
    border-radius: 4px;
  }

  .move:hover {
    background: var(--accent-soft);
  }

  .path {
    color: var(--text);
    font-weight: 600;
  }

  .move[aria-current='true'] {
    color: var(--on-accent);
    background: var(--accent);
  }

  .number {
    font-weight: 400;
  }

  .name {
    font-weight: 650;
  }

  .twin {
    font-size: 0.8125rem;
    color: var(--accent);
    background: var(--accent-soft);
  }

  .comment {
    padding: 0 4px;
    font-style: italic;
    color: var(--muted);
  }
</style>
