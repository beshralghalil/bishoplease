<script lang="ts">
  import type { Color } from '../api';
  import { settings } from '../settings/settings.svelte';
  import { splitSan } from './notation';

  /** `color`: who played it. */
  let { san, color }: { san: string; color: Color } = $props();
</script>

{#if settings.values.notation === 'symbols'}
  <span class="visually-hidden">{san}</span>
  <span class="san" aria-hidden="true">
    {#each splitSan(san) as { text, piece }, index (index)}
      {#if piece}<i class={color}>{piece}</i>{:else}{text}{/if}
    {/each}
  </span>
{:else}
  <span class="san">{san}</span>
{/if}

<style>
  .san {
    white-space: nowrap;
  }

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
