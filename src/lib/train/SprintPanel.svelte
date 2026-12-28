<script lang="ts">
  import { getDesk } from '../desk.svelte';
  import { formatTime } from '../play/clock';
  import Icon from '../ui/Icon.svelte';
  import { SPRINTS, type Sprint } from './sprint.svelte';

  let { sprint }: { sprint: Sprint } = $props();

  const desk = getDesk();
  const { trainer } = desk;
  const { misses } = $derived(SPRINTS[sprint.mode]);
  const isRecord = $derived(sprint.best !== undefined && sprint.score > sprint.best);
  const focus = (button: HTMLElement) => button.focus();
</script>

<section class={['panel', sprint.isOver ? 'over' : 'ask']} aria-label="Puzzle sprint">
  {#if sprint.isOver}
    <h2>{sprint.score} solved</h2>
    <p aria-live="polite">
      {#if isRecord && sprint.best}
        A new record. Your best was {sprint.best}.
      {:else if isRecord}
        Your first score here.
      {:else if sprint.best}
        Your best is {sprint.best}.
      {/if}
    </p>
    <div class="actions">
      <button
        type="button"
        class="primary"
        onclick={() => desk.sprint(sprint.mode)}
        {@attach focus}
      >
        Again
      </button>
      {#if sprint.missed.length}
        <button
          type="button"
          onclick={() => desk.solve({ title: 'Missed puzzles', exercises: sprint.missed })}
        >
          Try the {sprint.missed.length === 1
            ? 'missed one'
            : `${sprint.missed.length} missed ones`}
        </button>
      {/if}
      <button type="button" onclick={desk.leave}>Done</button>
    </div>
  {:else}
    {#if sprint.left !== undefined}
      <p class={['clock', 'numbers', { short: sprint.left < 20_000 }]} role="timer">
        {formatTime(sprint.left)}
      </p>
    {/if}
    <p class="score numbers"><b>{sprint.score}</b> solved</p>
    <p class="misses" role="img" aria-label="{sprint.misses} of {misses} misses">
      {#each { length: misses }, index}
        <span class={{ used: index < sprint.misses }}><Icon name="close" /></span>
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
      align-items: stretch;
      padding: 0;
      background: none;
      border: 0;
    }

    .panel.ask {
      flex-flow: row wrap;
      gap: 6px 20px;
      align-content: safe end;
      justify-content: center;
    }

    .ask .clock {
      width: 100%;
    }

    .ask h2,
    .answer {
      flex: none;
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
