<script lang="ts">
  import type { Color } from '../api';
  import { settings } from '../settings/settings.svelte';
  import { splitSan } from './notation';

  /** `color`: who played it. */
  let { san, color }: { san: string; color: Color } = $props();

  const parts = $derived(splitSan(san));
</script>

{#if settings.values.notation === 'symbols'}
  {#each parts as { text, piece }, index (index)}
    {#if piece}<i class={color} aria-hidden="true">{piece}</i><span class="visually-hidden">
        {text}
      </span>{:else}{text}{/if}
  {/each}
{:else}{san}{/if}

<style>
  i {
    margin-right: 0.06em;
    font-size: 1.2em;
    font-style: normal;
    line-height: 1;
    -webkit-text-stroke: 0.055em currentColor;
    paint-order: stroke fill;
  }

  /* White is light and Black is dark, whatever the background is. */
  .white {
    -webkit-text-fill-color: var(--white-side);
  }

  .black {
    -webkit-text-fill-color: var(--black-side);
  }
</style>
