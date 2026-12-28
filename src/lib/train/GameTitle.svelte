<script lang="ts">
  import { showDay, showName } from '../games/found';
  import { t } from '../language/language.svelte';
  import { readTitle } from './slips';

  /** Such as `Ann vs Bob, 2026-12-24`. */
  let { title }: { title: string } = $props();
  const { white, black, played } = $derived(readTitle(title));
</script>

<b><bdi>{showName(white)}</bdi></b>
{t('vs')} <b><bdi>{showName(black)}</bdi></b>{#if played}{t(',')}
  <span>{showDay(played)}</span>{/if}

<style>
  span {
    white-space: nowrap;
  }
</style>
