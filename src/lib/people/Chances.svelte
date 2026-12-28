<script lang="ts">
  import * as api from '../api';
  import { settings } from '../settings/settings.svelte';
  import { Lookup } from '../ui/lookup.svelte';
  import { people, showShare } from './people.svelte';

  let { fen }: { fen: string } = $props();

  const { values } = $derived(settings);
  /** Stepping quickly through a game should not ask about every position. */
  const PAUSE = 150;
  const found = new Lookup(
    () => (people.isInstalled && values.people ? { fen, rating: values.yourRating } : undefined),
    ({ fen, rating }) => api.peopleChances(fen, rating),
    PAUSE,
  );
</script>

{#if found.answer}
  {const [white, draw, black] = $derived(found.answer)}
  <p>
    Between players rated {values.yourRating}, White wins <b class="numbers">{showShare(white)}</b>
    from here, Black <b class="numbers">{showShare(black)}</b>, and
    <b class="numbers">{showShare(draw)}</b> are draws.
  </p>
{/if}

<style>
  p {
    font-size: 0.875rem;
  }
</style>
