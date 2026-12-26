<script lang="ts">
  import { showDay } from '../games/found';
  import { readTitle } from './slips';

  /** Such as `Ann vs Bob, 2026-12-24`. */
  let { title }: { title: string } = $props();
  const { white, black, played } = $derived(readTitle(title));
</script>

<b>{white}</b> vs <b>{black}</b>{#if played}, <span>{showDay(played)}</span>{/if}

<style>
  span {
    white-space: nowrap;
  }
</style>
