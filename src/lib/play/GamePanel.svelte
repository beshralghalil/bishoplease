<script lang="ts">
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

<section class="panel parts" aria-label="Game against {game.opponent}">
  <div class="ask">
    <h2 class={{ words: game.isPlaying }}>{game.outcome ?? `Playing ${game.opponent}`}</h2>
    {#if game.isPlaying}
      <p class="muted" aria-live="polite">
        {#if game.isThinking}The bot is thinking…{:else if game.isYourTurn}Your move{:else}Go to the
          last move to play on{/if}
      </p>
    {/if}
  </div>
  {#if game.isPlaying}
    <div class="actions">
      {#if isAsking}
        <button type="button" onclick={() => (isAsking = false)}>
          <span class="on-phone"><Icon name="play" /></span>Play on
        </button>
        <button type="button" class="danger" onclick={() => ((isAsking = false), game.resign())}>
          <span class="on-phone"><Icon name="flag" /></span>Really resign
        </button>
      {:else}
        {#if settings.values.takebacks}
          <button type="button" onclick={() => game.takeBack()}>
            <span class="on-phone"><Icon name="undo" /></span>Take back
          </button>
        {/if}
        <button type="button" onclick={() => (isAsking = true)}>
          <span class="on-phone"><Icon name="flag" /></span>Resign
        </button>
      {/if}
    </div>
  {:else}
    <div class="actions">
      <button type="button" class="primary" onclick={onanalyse}>
        Review <span class="words">this game</span>
      </button>
      <button type="button" onclick={onnew}>
        <span class="on-phone"><Icon name="sync" /></span>Play again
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
