<script lang="ts">
  import type { Score } from '../api';
  import { betterSide, describeScore, formatScore } from '../engine/score';
  import { settings } from '../settings/settings.svelte';

  let { score }: { score: Score } = $props();

  const side = $derived(settings.values.branchColours ? betterSide(score) : 'even');
</script>

<span dir="ltr" class={['chip', 'numbers', side]} title={describeScore(score)}>
  {formatScore(score)}
</span>

<style>
  .chip {
    flex: none;
    min-width: 3.25rem;
    padding: 0 6px;
    font-size: 0.8125rem;
    font-weight: 600;
    text-align: center;
    border: 1px solid var(--border);
    border-radius: 4px;
  }

  .white {
    color: var(--on-white-side);
    background: var(--white-side);
  }

  .black {
    color: var(--on-black-side);
    background: var(--black-side);
  }

  .even {
    background: var(--even-side);
  }
</style>
