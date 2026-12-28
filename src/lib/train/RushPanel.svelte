<script lang="ts">
  import { getDesk } from '../desk.svelte';
  import { formatTime } from '../play/clock';
  import Icon from '../ui/Icon.svelte';
  import { RUSHES, type Rush } from './rush.svelte';

  let { rush }: { rush: Rush } = $props();

  const desk = getDesk();
  const { trainer } = desk;
  const { misses } = $derived(RUSHES[rush.mode]);
  const isRecord = $derived(rush.best !== undefined && rush.score > rush.best);
  const focus = (button: HTMLElement) => button.focus();
</script>

<section class={['panel', rush.isOver ? 'over' : 'ask']} aria-label="Puzzle rush">
  {#if rush.isOver}
    <h2>{rush.score} solved</h2>
    <p aria-live="polite">
      {#if isRecord && rush.best}
        A new record. Your best was {rush.best}.
      {:else if isRecord}
        Your first score here.
      {:else if rush.best}
        Your best is {rush.best}.
      {/if}
    </p>
    <div class="actions">
      <button type="button" class="primary" onclick={() => desk.rush(rush.mode)} {@attach focus}>
        Again
      </button>
      {#if rush.missed.length}
        <button
          type="button"
          onclick={() => desk.solve({ title: 'Missed puzzles', exercises: rush.missed })}
        >
          Try the {rush.missed.length === 1 ? 'missed one' : `${rush.missed.length} missed ones`}
        </button>
      {/if}
      <button type="button" onclick={() => desk.go(desk.trainedFrom)}>Done</button>
    </div>
  {:else}
    {#if rush.left !== undefined}
      <p class={['clock', 'numbers', { short: rush.left < 20_000 }]} role="timer">
        {formatTime(rush.left)}
      </p>
    {/if}
    <p class="score numbers"><b>{rush.score}</b> solved</p>
    <p class="misses" role="img" aria-label="{rush.misses} of {misses} misses">
      {#each { length: misses }, index}
        <span class={{ used: index < rush.misses }}><Icon name="close" /></span>
      {/each}
    </p>
    <h2>{trainer.exercise?.side === 'black' ? 'Black' : 'White'} to move</h2>
    <p class={['answer', trainer.state]} aria-live="polite">
      {trainer.state === 'wrong' ? 'Wrong.' : trainer.state === 'solved' ? 'Right.' : ''}
    </p>
  {/if}
</section>

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: 12px;
    align-items: start;
    padding: 16px;
  }

  .clock {
    font-size: 2.5rem;
    font-weight: 650;
    line-height: 1.1;
  }

  .short {
    color: var(--danger);
  }

  .score {
    font-size: 1.125rem;
  }

  .misses {
    display: flex;
    gap: 6px;
  }

  .misses span {
    display: grid;
    place-items: center;
    width: 28px;
    height: 28px;
    color: transparent;
    border: 1px solid var(--border);
    border-radius: 6px;
  }

  .misses .used {
    color: var(--danger);
    border-color: var(--danger);
  }

  .answer {
    min-height: 1.5em;
    font-weight: 600;
    color: var(--accent);
  }

  .wrong {
    color: var(--danger);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  /* Its buttons are near your thumb too. */
  @media (max-width: 720px), (max-height: 500px) {
    .over {
      flex: 1;
    }

    .panel.ask {
      flex-flow: row wrap;
      gap: 8px 20px;
      align-content: safe center;
    }

    .ask h2,
    .answer {
      width: 100%;
    }

    .over .actions {
      width: 100%;
      margin-top: auto;
    }

    .over .actions button {
      flex: 1;
      min-height: 48px;
    }
  }
</style>
