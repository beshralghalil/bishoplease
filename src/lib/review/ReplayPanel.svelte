<script lang="ts">
  import Words from '../ui/Words.svelte';
  import Say from '../language/Say.svelte';
  import { getDesk } from '../desk.svelte';
  import { t } from '../language/language.svelte';
  import { moveNumber, showSan } from '../moves/notation';
  import { settings } from '../settings/settings.svelte';
  import Icon from '../ui/Icon.svelte';

  const desk = getDesk();
  const { replay } = desk;
  const { mistake, state, tried } = $derived(replay);
  const san = (text = '') => showSan(text, settings.values.notation === 'symbols');
  const side = $derived(replay.color);
  const focus = (button: HTMLElement) => button.focus();
  const isLast = $derived(replay.at === replay.mistakes.length - 1);
</script>

<section class="panel parts" aria-label={t('Replay mistakes')}>
  {#if state === 'done'}
    <div class="ask">
      <h2>
        {t('You found {solved} of {length}', {
          solved: replay.solved,
          length: replay.mistakes.length,
        })}
      </h2>
    </div>
    <div class="actions">
      <button type="button" class="primary" onclick={() => replay.stop()}>
        {t('Back to the game')}
      </button>
      <button type="button" onclick={() => replay.start(replay.mistakes, replay.color)}>
        <span class="on-phone"><Icon name="sync" /></span>{t('Again')}
      </button>
    </div>
  {:else if mistake}
    <div class={['ask', state]}>
      <h2>
        {t('Mistake {at} of {length}', { at: replay.at + 1, length: replay.mistakes.length })}
      </h2>
      <p>
        <Say
          text={side === 'white'
            ? 'On move {number}, White played {move}. Find something better.'
            : 'On move {number}, Black played {move}. Find something better.'}
        >
          {#snippet number()}{moveNumber(mistake.node.fen).number}{/snippet}
          {#snippet move()}<b>{san(mistake.node.san)}</b>{/snippet}
        </Say>
      </p>
      <p class="answer" aria-live="polite">
        {#if state === 'checking'}
          {t('Analysing…')}
        {:else if state === 'wrong' && tried}
          {t(
            tried.atLeast
              ? '{move} gives away at least {share} of the winning chances.'
              : '{move} gives away {share} of the winning chances.',
            { move: san(tried.san), share: `${Math.round(tried.drop ?? 0)}%` },
          )}
        {:else if state === 'solved' && tried}
          {tried.san === mistake.verdict?.best
            ? t('{move} is the best move.', { move: san(tried.san) })
            : t('{move} works. The engine likes {best} most.', {
                move: san(tried.san),
                best: san(mistake.verdict?.best),
              })}
        {:else if state === 'shown'}
          {t('{move} was the move.', { move: san(mistake.verdict?.best) })}
        {/if}
      </p>
    </div>
    <div class="actions">
      {#if state === 'solved' || state === 'shown'}
        <button type="button" class="primary" onclick={replay.next}>
          {isLast ? t('Finish') : t('Next mistake')}
        </button>
      {:else}
        {#if state === 'wrong'}
          <button type="button" class="primary" onclick={replay.retry} {@attach focus}>
            {t('Retry')}
          </button>
        {/if}
        <button type="button" onclick={() => replay.giveUp()}>
          <span class="on-phone"><Icon name="show" /></span>
          <Words long={t('Show the move')} short={t('Show move')} />
        </button>
        <button type="button" onclick={replay.next}>
          <span class="on-phone"><Icon name="skip" /></span>{t('Skip')}
        </button>
      {/if}
      <button type="button" class="stop" onclick={() => replay.stop()}>{t('Stop')}</button>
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
