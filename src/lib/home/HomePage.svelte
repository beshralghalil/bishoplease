<script lang="ts">
  import * as api from '../api';
  import type { FoundGame } from '../api';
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
  import { small } from '../ui/device';
  import Icon from '../ui/Icon.svelte';
  import IconButton from '../ui/IconButton.svelte';
  import TaskBar from '../ui/TaskBar.svelte';
  import { tasks } from '../ui/tasks.svelte';
  import Ratings from './Ratings.svelte';

  const desk = getDesk();
  const { study, game } = desk;
  const SHOWN = 7;
  const FORM = 12;

  const LEARN = [
    { piece: 'wN', title: 'Play', go: () => desk.play() },
    { piece: 'bQ', title: 'Puzzles', go: () => desk.learn('puzzles') },
    { piece: 'wB', title: 'Openings', go: () => desk.learn('openings') },
    { piece: 'bR', title: 'Mistakes', go: () => desk.learn('mistakes') },
  ];
  const ACTIONS = [
    { piece: 'wN', title: 'Play', about: 'A bot, or a friend', go: () => desk.play() },
    { piece: 'bQ', title: 'Analyse', about: 'Try ideas with an engine', go: () => desk.openNew() },
    {
      piece: 'wB',
      title: 'Learn',
      about: 'Openings, puzzles, mistakes',
      go: () => desk.go('learn'),
    },
    { piece: 'bR', title: 'Games', about: 'Open, search and sort', go: () => desk.go('games') },
  ];

  /** The menu of a phone already has the pages. */
  const actions = $derived<{ piece: string; title: string; about?: string; go: () => unknown }[]>(
    small.current ? LEARN : ACTIONS,
  );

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

{#snippet review({ id }: FoundGame)}
  <button type="button" onclick={() => desk.openFound(id)}>Review</button>
{/snippet}

<main class="page home">
  <div class="top">
    <h1>{game.isPlaying ? 'Your game is waiting' : 'Your move'}</h1>
    {#if small.current}
      <IconButton icon="search" label="Search" onclick={() => (desk.dialog = 'search')} />
      <IconButton icon="person" label="Accounts" onclick={() => desk.go('accounts')} />
      <IconButton icon="engine" label="Engines" onclick={() => desk.go('engines')} />
      <IconButton icon="download" label="Downloads" onclick={() => desk.go('downloads')} />
      <IconButton icon="settings" label="Settings" onclick={() => desk.openSettings()} />
    {/if}
  </div>
  {#if small.current && tasks.downloads[0]}<TaskBar task={tasks.downloads[0]} isTitled />{/if}

  <ul class="rank">
    {#each actions as { piece, title, about, go }, index (title)}
      <li>
        <button type="button" onclick={go}>
          <span class={['square', { dark: index % 2 }]}>
            <i style:background-image="var(--piece-{piece})"></i>
          </span>
          <b>{title}</b>
          {#if about}<span class="muted">{about}</span>{/if}
        </button>
      </li>
    {/each}
  </ul>
  {#if small.current}
    <button type="button" class="clock" onclick={() => desk.go('clock')}>
      <Icon name="clock" />Chess clock <span class="muted">For a real board</span>
    </button>
  {/if}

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
          <GameList
            games={games.slice(0, SHOWN)}
            onopen={({ id }) => desk.openFound(id)}
            actions={small.current ? undefined : review}
          />
          <button type="button" class="link" onclick={() => desk.findGames({ scope: 'accounts' })}>
            All your games
          </button>
        {:else if !collection.syncing}
          <p class="muted">No games yet.</p>
        {/if}
      {:else if collection.isLoaded}
        <NoAccount />
      {/if}
    </section>

    <div class="side">
      <div class="panel"><Today /></div>
      {#if hasLast && last}
        <section class="panel resume" aria-label="Last game">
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

  .top {
    display: flex;
    align-items: center;
  }

  h1 {
    flex: 1;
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

  .clock {
    display: flex;
    gap: 10px;
    align-items: center;
  }

  .clock .muted {
    margin-left: auto;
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
    .below {
      grid-template-columns: minmax(0, 1fr);
    }
  }

  @media (max-width: 720px) {
    .square {
      height: auto;
      aspect-ratio: 1;
      margin-bottom: 4px;
    }

    .rank button {
      padding-bottom: 4px;
      text-align: center;
    }

    .rank b {
      padding: 0;
      font-size: 0.9375rem;
    }

    /* What you can go on with comes first. */
    .below {
      display: flex;
      flex-direction: column;
      gap: 12px;
      align-items: stretch;
    }

    .side {
      display: contents;
    }

    .below > :global(*),
    .side > :global(*) {
      order: 1;
    }

    .side > .resume,
    .side > :first-child {
      order: 0;
    }

    .below :global(.panel) {
      padding: 14px;
    }

    .last {
      grid-template-columns: 72px 1fr;
    }
  }
</style>
