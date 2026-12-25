<script lang="ts">
  import * as api from '../api';
  import type { Endgame, EndgameVerdict } from '../api';
  import { showSan, turnOf } from '../moves/notation';
  import { settings } from '../settings/settings.svelte';
  import { Lookup } from '../ui/lookup.svelte';

  let { fen, onplay }: { fen: string; onplay: (san: string) => void } = $props();

  /** Lichess asks for few requests. */
  const PAUSE = 400;
  const NAMES: Record<EndgameVerdict, string> = {
    win: 'Wins',
    draw: 'Draws',
    loss: 'Loses',
    unknown: 'Unknown',
  };

  const found = new Lookup(() => fen, api.endgame, PAUSE);
  const side = $derived(turnOf(fen) === 'white' ? 'White' : 'Black');

  const mateIn = (mate: number | null) => (mate ? `, mate in ${Math.abs(mate)}` : '');
  const sentence = ({ verdict, mate }: Endgame) =>
    verdict === 'unknown'
      ? 'Not in the tablebase.'
      : `${side} ${NAMES[verdict].toLowerCase()}${mateIn(mate)}.`;
</script>

{#if found.problem}
  <p role="alert">{found.problem}</p>
{:else if found.answer}
  <h3>{sentence(found.answer)} <span class="muted">Perfect play</span></h3>
  <ul>
    {#each found.answer.moves as { san, verdict, mate } (san)}
      <li>
        <button type="button" onclick={() => onplay(san)}>
          <b>{showSan(san, settings.values.notation === 'symbols')}</b>
          <span class={verdict}>{NAMES[verdict]}{mateIn(mate)}</span>
        </button>
      </li>
    {/each}
  </ul>
{:else}
  <p class="muted">Looking up the endgame…</p>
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
    text-align: left;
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
