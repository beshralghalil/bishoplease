<script lang="ts">
  import { betterSide, formatScore } from '../engine/score';
  import type { Study } from '../study.svelte';
  import { CARD, type Card } from './cards';

  let { card, study }: { card: Card; study: Study } = $props();

  const isCurrent = $derived(study.currentId === card.move.id);
  const evaluation = $derived(study.scores.get(card.move.id));
  const side = $derived(evaluation && betterSide(evaluation.score, evaluation.turn));
</script>

<!-- Not a tab stop: arrow keys move through the game. -->
<button
  class={side}
  tabindex="-1"
  aria-current={isCurrent}
  style:left="{card.x}px"
  style:top="{card.y}px"
  style:width="{CARD.width}px"
  style:height="{CARD.height}px"
  onclick={() => study.select(card.move.id)}
>
  {card.move.san || 'Start'}
  {#if evaluation}<small>{formatScore(evaluation.score, evaluation.turn)}</small>{/if}
</button>

<style>
  button {
    position: absolute;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 8px;
    font: inherit;
    color: inherit;
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 6px;
    cursor: pointer;
    pointer-events: all;
  }

  button:hover {
    border-color: var(--accent);
  }

  .white {
    border-color: var(--good-for-white);
  }

  .black {
    border-color: var(--good-for-black);
  }

  [aria-current='true'] {
    outline: 2px solid var(--accent);
  }

  small {
    color: var(--muted);
  }
</style>
