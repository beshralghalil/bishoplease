<script lang="ts">
  import { settings } from '../settings/settings.svelte';
  import Icon from '../ui/Icon.svelte';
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
  const title = $derived(
    game.isShared ? 'Two players' : isNearby ? 'Nearby game' : `Playing ${game.opponent}`,
  );
  const isOffered = $derived(game.offer !== undefined && game.offer !== game.you);
  const loser = $derived(game.isShared ? `${sideName(game.turn)} resigns` : 'Really resign');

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
        {#if game.isThinking}The bot is thinking…{:else if game.isCutOff}{game.opponent} is not connected.
          The clock waits.{:else if isOffered}{game.opponent} offers a draw{:else if game.offer}You
          offer a draw{:else if isNearby && game.turn !== game.you}{game.opponent} to move{:else if !game.isYourTurn}Go
          to the last move to play on{:else if game.isShared}{sideName(game.turn)} to move{:else}Your
          move{/if}
      </p>
    {/if}
  </div>
  {#if game.isPlaying}
    <div class="actions">
      {#if game.isCutOff}
        <button type="button" onclick={onleave}>
          <span class="on-phone"><Icon name="search" /></span>End the game
        </button>
      {:else if isOffered}
        <button type="button" onclick={() => game.declineDraw()}>
          <span class="on-phone"><Icon name="play" /></span>Play on
        </button>
        <button type="button" onclick={() => game.offerDraw()}>
          <span class="on-phone"><Icon name="done" /></span>Accept the draw
        </button>
      {:else if asked}
        <button type="button" onclick={() => (asked = undefined)}>
          <span class="on-phone"><Icon name="play" /></span>Play on
        </button>
        <button type="button" class="danger" onclick={confirm}>
          <span class="on-phone"><Icon name={asked === 'draw' ? 'done' : 'flag'} /></span>
          {asked === 'draw' ? (isNearby ? 'Offer a draw' : 'Both agree') : loser}
        </button>
      {:else}
        {#if settings.values.takebacks && !isNearby}
          <button type="button" onclick={() => game.takeBack()}>
            <span class="on-phone"><Icon name="undo" /></span>Take back
          </button>
        {/if}
        {#if game.isShared || isNearby}
          <button
            type="button"
            disabled={game.offer !== undefined}
            onclick={() => (asked = 'draw')}
          >
            <span class="on-phone"><Icon name="done" /></span>Draw
          </button>
        {/if}
        <button type="button" onclick={() => (asked = 'resign')}>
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
