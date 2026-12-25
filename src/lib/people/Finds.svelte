<script lang="ts">
  import * as api from '../api';
  import { showSan } from '../moves/notation';
  import { settings } from '../settings/settings.svelte';
  import { Lookup } from '../ui/lookup.svelte';
  import { people, showShare } from './people.svelte';

  interface Props {
    /** Before the move. */
    fen: string;
    best: string;
    /** What was played, if that was something else. */
    played?: string;
  }

  let { fen, best, played }: Props = $props();

  const { values } = $derived(settings);
  /** Stepping quickly through a game should not ask about every position. */
  const PAUSE = 150;
  const found = new Lookup(
    () => (people.isInstalled && values.people ? { fen, rating: values.yourRating } : undefined),
    ({ fen, rating }) => api.guessMoves(fen, rating),
    PAUSE,
  );
  const share = (san: string) => found.answer?.find((guess) => guess.san === san)?.share ?? 0;
  const show = (san: string) => showSan(san, values.notation === 'symbols');
</script>

{#if found.answer}
  <p>
    Of players rated {values.yourRating}, <b class="numbers">{showShare(share(best))}</b> find
    {show(best)}{#if played && played !== best}{' '}and
      <b class="numbers">{showShare(share(played))}</b> play {show(played)}{/if}.
  </p>
{/if}

<style>
  p {
    font-size: 0.875rem;
  }
</style>
