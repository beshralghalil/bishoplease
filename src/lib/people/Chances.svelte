<script lang="ts">
  import * as api from '../api';
  import { t } from '../language/language.svelte';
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
    {t(
      'Between players rated {rating}, White wins {white} from here, Black {black}, and {draw} are draws.',
      {
        rating: String(values.yourRating),
        white: showShare(white),
        black: showShare(black),
        draw: showShare(draw),
      },
    )}
  </p>
{/if}

<style>
  p {
    font-size: 0.875rem;
  }
</style>
