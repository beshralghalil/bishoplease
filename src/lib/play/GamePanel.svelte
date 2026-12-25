<script lang="ts">
  import { settings } from '../settings/settings.svelte';
  import type { BotGame } from './game.svelte';

  interface Props {
    game: BotGame;
    onnew: () => void;
    onanalyse: () => void;
  }

  let { game, onnew, onanalyse }: Props = $props();
</script>

<section class="panel" aria-label="Game against {game.opponent}">
  <h2>{game.outcome ?? `Playing ${game.opponent}`}</h2>
  {#if game.isPlaying}
    <p class="muted" aria-live="polite">
      {#if game.isThinking}The bot is thinking…{:else if game.isYourTurn}Your move{:else}Go to the
        last move to play on{/if}
    </p>
    <div>
      {#if settings.values.takebacks}
        <button type="button" onclick={() => game.takeBack()}>Take back</button>
      {/if}
      <button type="button" onclick={game.resign}>Resign</button>
    </div>
  {:else}
    <div>
      <button type="button" class="primary" onclick={onanalyse}>Analyse this game</button>
      <button type="button" onclick={onnew}>Play again</button>
    </div>
  {/if}
</section>

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 14px 16px;
  }

  div {
    display: flex;
    gap: 8px;
  }
</style>
