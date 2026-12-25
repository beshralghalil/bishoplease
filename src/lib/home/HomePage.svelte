<script lang="ts">
  import * as api from '../api';
  import NoAccount from '../accounts/NoAccount.svelte';
  import MiniBoard from '../board/MiniBoard.svelte';
  import { getDesk } from '../desk.svelte';
  import { collection } from '../games/collection.svelte';
  import GameList from '../games/GameList.svelte';
  import { outcomeOf } from '../games/found';
  import { lineThrough } from '../map/lines';
  import { settings } from '../settings/settings.svelte';
  import Today from '../train/Today.svelte';
  import { Lookup } from '../ui/lookup.svelte';
  import TaskBar from '../ui/TaskBar.svelte';
  import Ratings from './Ratings.svelte';

  const desk = getDesk();
  const { study, game } = desk;
  const SHOWN = 7;
  const FORM = 12;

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
    () => (collection.own.length ? collection.version : undefined),
    () => api.searchGames({ scope: 'accounts' }),
  );
  const games = $derived(recent.answer?.games ?? []);
  const form = $derived(
    games
      .slice(0, FORM)
      .map(({ id, result, you }) => ({ id, outcome: outcomeOf(result, you) }))
      .reverse(),
  );
  const hasLast = $derived(study.nodes.size > 1);
  const last = $derived(lineThrough(study.nodes, 0).at(-1));
</script>

<main class="page home">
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
    <section class="panel latest" aria-labelledby="latest">
      <header>
        <h2 id="latest">Your latest games</h2>
        {#if form.length}
          <ol class="form" aria-label="Your last {form.length} results, the newest last">
            {#each form as { id, outcome } (id)}
              <li class={outcome.toLowerCase()} title={outcome}>
                <span aria-hidden="true">{outcome.charAt(0)}</span>
                <span class="visually-hidden">{outcome}</span>
              </li>
            {/each}
          </ol>
        {/if}
      </header>
      {#if collection.own.length}
        {#if collection.syncing}<TaskBar task={collection.syncing} />{/if}
        {#if games.length}
          <GameList games={games.slice(0, SHOWN)} onopen={({ id }) => desk.openFound(id)}>
            {#snippet actions({ id })}
              <button type="button" onclick={() => desk.openFound(id)}>Review</button>
            {/snippet}
          </GameList>
          <button type="button" class="link" onclick={() => desk.findGames({ scope: 'accounts' })}>
            All your games
          </button>
        {:else if !collection.syncing}
          <p class="muted">No games yet.</p>
        {/if}
      {:else if collection.isLoaded}
        <p>
          Link your account to see your games here. Only your username is needed, because games are
          public.
        </p>
        <NoAccount />
      {/if}
    </section>

    <div class="side">
      <div class="panel"><Today /></div>
      {#if hasLast && last}
        <section class="panel" aria-label="Last game">
          <button type="button" class="last" onclick={() => desk.go('board')}>
            <MiniBoard fen={last.fen} orientation={desk.yourSide ?? settings.values.bottom} />
            <span>
              <b>Go on where you stopped</b>
              <span class="muted">
                {study.name?.split('/').at(-1) ??
                  `${desk.nameOf('white')} – ${desk.nameOf('black')}`}
              </span>
            </span>
          </button>
        </section>
      {/if}
      <Ratings {games} />
    </div>
  </div>
</main>

<style>
  .home > :global(*) {
    width: 100%;
    max-width: 1240px;
  }

  .rank {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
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
    height: clamp(96px, 17dvh, 160px);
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
    height: 78%;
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
    grid-template-columns: minmax(0, 1.65fr) minmax(340px, 1fr);
    gap: 18px;
    align-items: start;
  }

  .side {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 18px;
  }

  .below :global(.panel) {
    padding: 16px 18px;
  }

  .latest {
    display: grid;
    gap: 10px;
  }

  .latest > .link {
    justify-self: start;
  }

  header {
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
    align-items: center;
    justify-content: space-between;
  }

  .form {
    display: flex;
    gap: 3px;
  }

  .form li {
    position: relative;
    display: grid;
    place-items: center;
    width: 22px;
    height: 22px;
    font-size: 0.75rem;
    font-weight: 700;
    color: var(--on-quality);
    background: var(--muted);
    border-radius: 4px;
  }

  .form .won {
    background: var(--best);
  }

  .form .lost {
    background: var(--blunder);
  }

  .last {
    display: grid;
    grid-template-columns: 104px 1fr;
    gap: 16px;
    align-items: center;
    width: 100%;
    padding: 0;
    text-align: left;
    background: none;
    border: 0;
  }

  .last > span {
    display: grid;
    gap: 2px;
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
