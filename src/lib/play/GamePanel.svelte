<script lang="ts">
  import { t } from '../language/language.svelte';
  import Words from '../ui/Words.svelte';
  import { settings } from '../settings/settings.svelte';
  import Icon from '../ui/Icon.svelte';
  import type { BotGame } from './game.svelte';

  interface Props {
    game: BotGame;
    onnew: () => void;
    onanalyse: () => void;
  }

  let { game, onnew, onanalyse }: Props = $props();

  /** One slip of the thumb must not lose a game. */
  let isAsking = $state(false);
</script>

<section class="panel parts" aria-label={t('Game against {opponent}', { opponent: game.opponent })}>
  <div class="ask">
    <h2 class={{ words: game.isPlaying }}>
      {game.outcome ?? t('Playing {opponent}', { opponent: game.opponent })}
    </h2>
    {#if game.isPlaying}
      <p class="muted" aria-live="polite">
        {#if game.isThinking}{t('The bot is thinking…')}{:else if game.isYourTurn}{t(
            'Your move',
          )}{:else}{t('Go to the last move to play on')}{/if}
      </p>
    {/if}
  </div>
  {#if game.isPlaying}
    <div class="actions">
      {#if isAsking}
        <button type="button" onclick={() => (isAsking = false)}>
          <span class="on-phone"><Icon name="play" /></span>{t('Play on')}
        </button>
        <button type="button" class="danger" onclick={() => ((isAsking = false), game.resign())}>
          <span class="on-phone"><Icon name="flag" /></span>{t('Really resign')}
        </button>
      {:else}
        {#if settings.values.takebacks}
          <button type="button" onclick={() => game.takeBack()}>
            <span class="on-phone"><Icon name="undo" /></span>{t('Take back')}
          </button>
        {/if}
        <button type="button" onclick={() => (isAsking = true)}>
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
