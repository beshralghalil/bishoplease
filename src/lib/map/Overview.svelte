<script lang="ts">
  import { betterSide } from '../engine/score';
  import type { Study } from '../study.svelte';
  import { CARD, cardPaths, type Card } from './cards';

  let { cards, study }: { cards: Card[]; study: Study } = $props();

  const paths = $derived(
    cardPaths(cards, ({ move }) => {
      const evaluation = study.scores.get(move.id);
      return evaluation ? betterSide(evaluation.score, evaluation.turn) : 'even';
    }),
  );
  const current = $derived(cards.find(({ move }) => move.id === study.currentId));
</script>

<g stroke-width={CARD.height}>
  <path class="even" d={paths.even} />
  <path class="white" d={paths.white} />
  <path class="black" d={paths.black} />
  {#if current}<rect x={current.x} y={current.y} {...CARD} />{/if}
</g>

<style>
  .even {
    stroke: var(--muted);
  }

  .white {
    stroke: var(--good-for-white);
  }

  .black {
    stroke: var(--good-for-black);
  }

  rect {
    stroke: var(--accent);
  }
</style>
