<script lang="ts">
  import { getDesk } from '../desk.svelte';
  import { moveNumber, showSan } from '../moves/notation';
  import { settings } from '../settings/settings.svelte';
  import Icon from '../ui/Icon.svelte';

  const desk = getDesk();
  const { replay } = desk;
  const { mistake, state, tried } = $derived(replay);
  const san = (text = '') => showSan(text, settings.values.notation === 'symbols');
  const side = $derived(replay.color === 'white' ? 'White' : 'Black');
  const focus = (button: HTMLElement) => button.focus();
  const isLast = $derived(replay.at === replay.mistakes.length - 1);
</script>

<section class="panel parts" aria-label="Replay mistakes">
  {#if state === 'done'}
    <div class="ask"><h2>You found {replay.solved} of {replay.mistakes.length}</h2></div>
    <div class="actions">
      <button type="button" class="primary" onclick={() => replay.stop()}>Back to the game</button>
      <button type="button" onclick={() => replay.start(replay.mistakes, replay.color)}>
        <span class="on-phone"><Icon name="sync" /></span>Again
      </button>
    </div>
  {:else if mistake}
    <div class={['ask', state]}>
      <h2>Mistake {replay.at + 1} of {replay.mistakes.length}</h2>
      <p>
        On move {moveNumber(mistake.node.fen).number}, {side} played
        <b>{san(mistake.node.san)}</b>. Find something better.
      </p>
      <p class="answer" aria-live="polite">
        {#if state === 'checking'}
          Analysing…
        {:else if state === 'wrong' && tried}
          {san(tried.san)} gives away {tried.atLeast ? 'at least ' : ''}{Math.round(
            tried.drop ?? 0,
          )}% of the winning chances.
        {:else if state === 'solved' && tried}
          {tried.san === mistake.verdict?.best
            ? `${san(tried.san)} is the best move.`
            : `${san(tried.san)} works. The engine likes ${san(mistake.verdict?.best)} most.`}
        {:else if state === 'shown'}
          {san(mistake.verdict?.best)} was the move.
        {/if}
      </p>
    </div>
    <div class="actions">
      {#if state === 'solved' || state === 'shown'}
        <button type="button" class="primary" onclick={replay.next}>
          {isLast ? 'Finish' : 'Next mistake'}
        </button>
      {:else}
        {#if state === 'wrong'}
          <button type="button" class="primary" onclick={replay.retry} {@attach focus}>
            Retry
          </button>
        {/if}
        <button type="button" onclick={() => replay.giveUp()}>
          <span class="on-phone"><Icon name="show" /></span>
          <span>Show <span class="words">the</span> move</span>
        </button>
        <button type="button" onclick={replay.next}>
          <span class="on-phone"><Icon name="skip" /></span>Skip
        </button>
      {/if}
      <button type="button" class="stop" onclick={() => replay.stop()}>Stop</button>
    </div>
  {/if}
</section>

<style>
  section,
  .ask {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  section {
    padding: 16px;
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  .answer {
    min-height: 3em;
    font-weight: 600;
  }

  .wrong .answer {
    color: var(--danger);
  }

  .solved .answer {
    color: var(--accent);
  }

  /* The bar at the top has a button for it. */
  @media (max-width: 720px) {
    section .actions .stop {
      display: none;
    }
  }

  @media (max-width: 720px), (max-height: 500px) {
    .answer {
      min-height: 0;
    }

    .answer:empty {
      display: none;
    }
  }
</style>
