<script lang="ts">
  import * as api from '../api';
  import { getDesk } from '../desk.svelte';
  import { collection } from '../games/collection.svelte';
  import GameList from '../games/GameList.svelte';
  import LinkAccount from '../games/LinkAccount.svelte';
  import { Lookup } from '../ui/lookup.svelte';

  const desk = getDesk();
  const { study } = desk;
  const SHOWN = 12;

  const lost = new Lookup(
    () => (collection.accounts.length ? collection.version : undefined),
    () =>
      api.searchGames({
        scope: 'accounts',
        player: '',
        event: '',
        opening: '',
        outcome: 'lost',
        skip: 0,
      }),
  );
  const games = $derived(lost.answer?.games.slice(0, SHOWN) ?? []);

  async function learnFromOpen() {
    desk.go('board');
    const side = desk.yourSide ?? 'white';
    if (desk.game.isOpen) desk.game.leave();
    if (await desk.report()) desk.replayMistakes(side);
  }
</script>

<main class="page">
  <h1>Learn from your own games</h1>
  <p class="intro">
    Pick a game you lost. The engine finds your mistakes, then you go back to each one and look for
    a better move.
  </p>

  {#if desk.yourSide && study.nodes.size > 1 && !desk.game.isPlaying}
    <section>
      <h2>Your last game</h2>
      <p>
        <button type="button" class="primary" onclick={learnFromOpen}>
          Replay mistakes from {study.name?.split('/').at(-1) ?? 'the open game'}
        </button>
      </p>
    </section>
  {/if}

  <section>
    <h2>Games you lost</h2>
    {#if games.length}
      <GameList {games} onopen={({ id }) => desk.openFound(id)}>
        {#snippet actions({ id, you })}
          <button type="button" onclick={() => desk.learnFrom(id, you ?? 'white')}>
            Replay mistakes
          </button>
        {/snippet}
      </GameList>
    {:else if collection.accounts.length}
      <p class="muted">
        {collection.syncing === undefined ? 'No lost games. Well played.' : 'Getting your games…'}
      </p>
    {:else}
      <p>Link your account to find them. Games against bots work without one.</p>
      <LinkAccount />
    {/if}
  </section>
</main>

<style>
  .intro {
    max-width: 62ch;
  }

  section {
    display: flex;
    flex-direction: column;
    gap: 10px;
    max-width: 760px;
  }
</style>
