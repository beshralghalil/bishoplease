<script lang="ts">
  import { t } from '../language/language.svelte';
  import Words from '../ui/Words.svelte';
  import { settings } from '../settings/settings.svelte';
  import Icon from '../ui/Icon.svelte';
  import { showName } from '../games/found';
  import { sideName, type Game } from './game.svelte';

  interface Props {
    game: Game;
    onnew: () => void;
    onleave: () => void;
    onanalyse: () => void;
  }

  let { game, onnew, onleave, onanalyse }: Props = $props();

  /** One slip of the thumb must not end a game. */
  let asked = $state<'resign' | 'draw'>();
  const isNearby = $derived(game.kind === 'nearby');
  const opponent = $derived(showName(game.opponent));
  const title = $derived(
    game.isShared
      ? t('Two players')
      : isNearby
        ? t('Nearby game')
        : t('Playing {opponent}', { opponent }),
  );
  const isOffered = $derived(game.offer !== undefined && game.offer !== game.you);
  const loser = $derived(
    game.isShared ? t('{name} resigns', { name: t(sideName(game.turn)) }) : t('Really resign'),
  );

  function confirm() {
    if (asked === 'draw') void (isNearby ? game.offerDraw() : game.agreeDraw());
    else void game.resign();
    asked = undefined;
  }
</script>

<section class="panel parts" aria-label={title}>
  <div class="ask">
    <h2 class={{ words: game.isPlaying }}>{game.outcome ?? title}</h2>
    {#if game.isPlaying}
      <p class="muted" aria-live="polite">
        {#if game.isThinking}
          {t('The bot is thinking…')}
        {:else if game.isCutOff}
          {t('{opponent} is not connected. The clock waits.', { opponent })}
        {:else if isOffered}
          {t('{opponent} offers a draw', { opponent })}
        {:else if game.offer}
          {t('You offer a draw')}
        {:else if isNearby && game.turn !== game.you}
          {t('{opponent} to move', { opponent })}
        {:else if !game.isYourTurn}
          {t('Go to the last move to play on')}
        {:else if game.isShared}
          {t(game.turn === 'white' ? 'White to move' : 'Black to move')}
        {:else}
          {t('Your move')}
        {/if}
      </p>
    {/if}
  </div>
  {#if game.isPlaying}
    <div class="actions">
      {#if game.isCutOff}
        <button type="button" onclick={onleave}>
          <span class="on-phone"><Icon name="search" /></span>{t('End the game')}
        </button>
      {:else if isOffered}
        <button type="button" onclick={() => game.declineDraw()}>
          <span class="on-phone"><Icon name="play" /></span>{t('Play on')}
        </button>
        <button type="button" onclick={() => game.offerDraw()}>
          <span class="on-phone"><Icon name="done" /></span>{t('Accept the draw')}
        </button>
      {:else if asked}
        <button type="button" onclick={() => (asked = undefined)}>
          <span class="on-phone"><Icon name="play" /></span>{t('Play on')}
        </button>
        <button type="button" class="danger" onclick={confirm}>
          <span class="on-phone"><Icon name={asked === 'draw' ? 'done' : 'flag'} /></span>
          {asked === 'draw' ? (isNearby ? t('Offer a draw') : t('Both agree')) : loser}
        </button>
      {:else}
        {#if settings.values.takebacks && !isNearby}
          <button type="button" onclick={() => game.takeBack()}>
            <span class="on-phone"><Icon name="undo" /></span>{t('Take back')}
          </button>
        {/if}
        {#if game.isShared || isNearby}
          <button
            type="button"
            disabled={game.offer !== undefined}
            onclick={() => (asked = 'draw')}
          >
            <span class="on-phone"><Icon name="done" /></span>{t('Draw')}
          </button>
        {/if}
        <button type="button" onclick={() => (asked = 'resign')}>
          <span class="on-phone"><Icon name="flag" /></span>{t('Resign')}
        </button>
      {/if}
    </div>
  {:else}
    <div class="actions">
      <button type="button" class="primary" onclick={onanalyse}>
        <Words long={t('Review this game')} short={t('Review')} />
      </button>
      <button type="button" onclick={onnew}>
        <span class="on-phone"><Icon name="sync" /></span>{t('Play again')}
      </button>
    </div>
  {/if}
</section>

<style>
  section,
  .ask {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  section {
    padding: 14px 16px;
  }

  .actions {
    display: flex;
    gap: 8px;
  }

  .danger {
    color: var(--danger);
  }
</style>
