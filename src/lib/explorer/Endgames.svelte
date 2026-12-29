<script lang="ts">
  import * as api from '../api';
  import type { Endgame, EndgameVerdict } from '../api';
  import { t } from '../language/language.svelte';
  import { turnOf } from '../moves/notation';
  import San from '../moves/San.svelte';
  import { Lookup } from '../ui/lookup.svelte';

  let { fen, onplay }: { fen: string; onplay: (san: string) => void } = $props();

  /** Lichess asks for few requests. */
  const PAUSE = 400;
  const NAMES: Record<EndgameVerdict, string> = {
    win: t('Wins'),
    draw: t('Draws'),
    loss: t('Loses'),
    unknown: t('Unknown'),
  };

  const SENTENCES = {
    win: '{side} wins',
    draw: '{side} draws',
    loss: '{side} loses',
  };

  const found = new Lookup(() => fen, api.endgame, PAUSE);
  const side = $derived(turnOf(fen) === 'white' ? t('White') : t('Black'));

  const mateIn = (mate: number | null) => (mate ? t(', mate in {n}', { n: Math.abs(mate) }) : '');
  const sentence = ({ verdict, mate }: Endgame) =>
    verdict === 'unknown'
      ? t('Not in the tablebase.')
      : `${t(SENTENCES[verdict], { side })}${mateIn(mate)}.`;
</script>

{#if found.problem}
  <p role="alert">{found.problem}</p>
{:else if found.answer}
  <h3>{sentence(found.answer)} <span class="muted">{t('Perfect play')}</span></h3>
  <ul>
    {#each found.answer.moves as { san, verdict, mate } (san)}
      <li>
        <button type="button" onclick={() => onplay(san)}>
          <b><San {san} color={turnOf(fen)} /></b>
          <span class={verdict}>{NAMES[verdict]}{mateIn(mate)}</span>
        </button>
      </li>
    {/each}
  </ul>
{:else}
  <p class="muted">{t('Looking up the endgame…')}</p>
{/if}

<style>
  h3 {
    font-size: 1rem;
  }

  .muted {
    font-size: 0.875rem;
    font-weight: 400;
  }

  ul {
    max-height: 220px;
    overflow-y: auto;
  }

  button {
    display: grid;
    grid-template-columns: 4rem 1fr;
    width: 100%;
    padding: 4px 6px;
    text-align: start;
    background: none;
    border-color: transparent;
  }

  button:hover {
    background: var(--accent-soft);
  }

  .win {
    color: var(--best);
  }

  .loss {
    color: var(--danger);
  }
</style>
