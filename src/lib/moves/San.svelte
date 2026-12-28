<script lang="ts">
  import type { Color } from '../api';
  import PieceIcon from '../board/PieceIcon.svelte';
  import { settings } from '../settings/settings.svelte';
  import { splitSan } from './notation';

  /** `color`: who played it. */
  let { san, color }: { san: string; color: Color } = $props();
</script>

{#if settings.values.notation === 'symbols'}
  <!-- No hidden text: lists have hundreds of these, and each one would be laid out by itself. -->
  <span class="san" dir="ltr" role="img" aria-label={san}>
    {#each splitSan(san) as { text, piece }, index (index)}
      {#if piece}<PieceIcon letter={text} {color} />{:else}{text}{/if}
    {/each}
  </span>
{:else}
  <span class="san" dir="ltr">{san}</span>
{/if}

<style>
  .san {
    white-space: nowrap;
  }
</style>
