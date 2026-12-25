<script lang="ts">
  import * as api from '../api';
  import MiniBoard from '../board/MiniBoard.svelte';
  import { getDesk } from '../desk.svelte';
  import { collection } from '../games/collection.svelte';
  import GameList from '../games/GameList.svelte';
  import LinkAccount from '../games/LinkAccount.svelte';
  import { lineThrough } from '../map/lines';
  import { settings } from '../settings/settings.svelte';
  import Today from '../train/Today.svelte';
  import { Lookup } from '../ui/lookup.svelte';

  const desk = getDesk();
  const { study, game } = desk;
  const SHOWN = 6;

  const ACTIONS = [
    { piece: 'wN', title: 'Play', about: 'A bot at your level', go: () => desk.play() },
    { piece: 'bQ', title: 'Analyse', about: 'Try ideas with an engine', go: () => desk.openNew() },
    {
      piece: 'wB',
      title: 'Learn',
      about: 'Openings, puzzles, mistakes',
      go: () => desk.go('learn'),
    },
    { piece: 'bR', title: 'Games', about: 'Open, search and sort', go: () => desk.go('games') },
  ];

  const recent = new Lookup(
    () => (collection.accounts.length ? collection.version : undefined),
    () => api.searchGames({ scope: 'accounts', player: '', event: '', opening: '', skip: 0 }),
  );
  const games = $derived(recent.answer?.games.slice(0, SHOWN) ?? []);
  const hasLast = $derived(study.nodes.size > 1);
  const last = $derived(lineThrough(study.nodes, 0).at(-1));

  async function review(id: number) {
    if (await desk.openFound(id)) await desk.report();
  }
</script>

<main class="page">
  <h1>{game.isPlaying ? 'Your game is waiting' : 'Your move'}</h1>

  <ul class="rank">
    {#each ACTIONS as { piece, title, about, go }, index (title)}
      <li>
        <button type="button" onclick={go}>
          <span class={['square', { dark: index % 2 }]}>
            <i style:background-image="var(--piece-{piece})"></i>
          </span>
          <b>{title}</b>
          <span class="muted">{about}</span>
        </button>
      </li>
    {/each}
  </ul>

  <div class="below">
    {#if hasLast && last}
      <section aria-label="Last game">
        <h2>Go on where you stopped</h2>
        <button type="button" class="last" onclick={() => desk.go('board')}>
          <MiniBoard fen={last.fen} orientation={desk.yourSide ?? settings.values.bottom} />
          <b>
            {study.name?.split('/').at(-1) ?? `${desk.nameOf('white')} – ${desk.nameOf('black')}`}
          </b>
        </button>
      </section>
    {/if}
    <div class="games">
      <Today />
      <section aria-label="Your games">
        <h2>Your latest games</h2>
        {#if collection.accounts.length}
          {#if games.length}
            <GameList {games} onopen={({ id }) => desk.openFound(id)}>
              {#snippet actions({ id })}
                <button type="button" onclick={() => review(id)}>Report</button>
              {/snippet}
            </GameList>
          {:else}
            <p class="muted">
              {collection.syncing === undefined ? 'No games yet.' : 'Getting your games…'}
            </p>
          {/if}
        {:else if collection.isLoaded}
          <p>
            Link your account to see your games here. Only your username is needed, because games
            are public.
          </p>
          <LinkAccount />
        {/if}
      </section>
    </div>
  </div>
</main>

<style>
  .rank {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 210px));
  }

  .rank button {
    display: grid;
    gap: 2px;
    width: 100%;
    padding: 0 0 8px;
    text-align: left;
    background: none;
    border: 0;
  }

  .square {
    display: grid;
    place-items: center;
    aspect-ratio: 1.25;
    margin-bottom: 8px;
    background: var(--board-light);
  }

  li:first-child .square {
    border-radius: 8px 0 0 8px;
  }

  li:last-child .square {
    border-radius: 0 8px 8px 0;
  }

  .dark {
    background: var(--board-dark);
  }

  .square i {
    height: 72%;
    aspect-ratio: 1;
    background-size: contain;
    transition: translate 0.15s;
  }

  .rank button:hover i,
  .rank button:focus-visible i {
    translate: 0 -5%;
  }

  .rank b {
    font-size: 1.125rem;
  }

  .rank b,
  .rank .muted {
    padding-inline: 4px;
  }

  .rank button:hover b {
    color: var(--accent);
  }

  .below {
    display: grid;
    grid-template-columns: auto minmax(0, 620px);
    gap: 36px;
    align-items: start;
    justify-content: start;
  }

  section {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .games {
    display: grid;
    gap: 32px;
  }

  .last {
    display: grid;
    gap: 8px;
    width: 230px;
    padding: 0;
    text-align: left;
    background: none;
    border: 0;
  }

  .last:hover b {
    color: var(--accent);
  }

  @media (max-width: 820px) {
    .rank {
      grid-template-columns: repeat(2, 1fr);
      gap: 12px 0;
    }

    /* Two rows of a board, so the colours swap. */
    li:nth-child(3) .square {
      background: var(--board-dark);
    }

    li:nth-child(4) .square {
      background: var(--board-light);
    }

    li .square,
    li:first-child .square,
    li:last-child .square {
      border-radius: 0;
    }

    .below {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
