<script lang="ts">
  import * as api from '../api';
  import type { Color, Departure, Repertoire } from '../api';
  import { getDesk } from '../desk.svelte';
  import { collection } from '../games/collection.svelte';
  import { showLine, showNext, showSan } from '../moves/notation';
  import { settings } from '../settings/settings.svelte';
  import { Lookup } from '../ui/lookup.svelte';
  import { notices } from '../ui/notices.svelte';
  import OpeningList from './OpeningList.svelte';

  const desk = getDesk();
  const SHOWN = 8;

  let fromGames = $state(true);

  const found = new Lookup(() => true, api.listRepertoires);
  const check = new Lookup(
    () => (found.answer?.length && collection.own.length ? collection.version : undefined),
    api.checkOpenings,
  );
  const yours = $derived(check.answer?.filter(({ yours }) => yours).slice(0, SHOWN) ?? []);
  const theirs = $derived(check.answer?.filter(({ yours }) => !yours).slice(0, SHOWN) ?? []);

  const titleOf = (name: string) => name.split('/').at(-1);
  const sideOf = (side: Color) => (side === 'white' ? 'White' : 'Black');
  const isSymbols = $derived(settings.values.notation === 'symbols');
  const san = (text: string) => showSan(text, isSymbols);
  const games = (count: number) => (count === 1 ? '1 game' : `${count} games`);
  const score = ({ points, games }: Departure) => `${Math.round((points / games) * 100)}%`;

  const create = (side: Color) =>
    desk.open(() => api.newRepertoire(side, fromGames && collection.own.length > 0));

  async function answer({ repertoire, fen, san }: Departure) {
    if (await desk.openSaved(repertoire)) await desk.answer(fen, san);
  }

  async function practise({ name }: Repertoire) {
    const exercises = await notices.attempt(() => api.repertoireLines(name));
    if (exercises) desk.solve({ title: titleOf(name) ?? name, exercises });
  }
</script>

{#snippet before({ fen, line }: Departure)}
  {#if line.length}
    <small class="muted">after {showLine(fen, line, isSymbols)}</small>
  {/if}
{/snippet}

<OpeningList />

<section>
  <h2>Your repertoires</h2>
  {#if found.answer?.length}
    <ul class="list">
      {#each found.answer as repertoire (repertoire.name)}
        <li>
          <span>
            {titleOf(repertoire.name)}
            <span class="muted">
              for {sideOf(repertoire.side)}, {repertoire.moves}
              {repertoire.moves === 1 ? 'move' : 'moves'}
            </span>
          </span>
          <button type="button" onclick={() => desk.openSaved(repertoire.name)}>Edit</button>
          <button type="button" onclick={() => practise(repertoire)}>Practise every line</button>
        </li>
      {/each}
    </ul>
  {:else if found.answer}
    <p>
      A repertoire is the moves you want to play. Build it on the board, and the daily training asks
      you for each one just before you forget it.
    </p>
  {/if}
  <div class="row">
    <button type="button" onclick={() => create('white')}>New for White</button>
    <button type="button" onclick={() => create('black')}>New for Black</button>
    {#if collection.own.length}
      <label>
        <input type="checkbox" bind:checked={fromGames} />
        Start with the moves I play most
      </label>
    {/if}
  </div>
</section>

{#if check.problem}
  <p role="alert">{check.problem}</p>
{:else if check.answer}
  <section>
    <h2>Where you left your repertoire</h2>
    {#if yours.length}
      <ul class="list">
        {#each yours as departure (`${departure.fen} ${departure.san}`)}
          <li>
            <span>
              You played <b>{showNext(departure.fen, departure.san, isSymbols)}</b> instead of
              {departure.expected.map(san).join(' or ')}
              <span class="muted">
                in {games(departure.games)}, scoring {score(departure)}
              </span>
              {@render before(departure)}
            </span>
            <button type="button" onclick={() => desk.openFound(departure.game)}>
              Show a game
            </button>
          </li>
        {/each}
      </ul>
    {:else}
      <p class="muted">You never did.</p>
    {/if}
  </section>
  <section>
    <h2>Moves your opponents played that you have no answer to</h2>
    {#if theirs.length}
      <ul class="list">
        {#each theirs as departure (`${departure.fen} ${departure.san}`)}
          <li>
            <span>
              <b>{showNext(departure.fen, departure.san, isSymbols)}</b>
              <span class="muted">
                in {games(departure.games)} as {sideOf(departure.side)}, scoring
                {score(departure)}
              </span>
              {@render before(departure)}
            </span>
            <button type="button" onclick={() => answer(departure)}> Add an answer </button>
          </li>
        {/each}
      </ul>
    {:else}
      <p class="muted">None.</p>
    {/if}
  </section>
{/if}

<style>
  small {
    display: block;
  }

  label {
    display: flex;
    gap: 6px;
    align-items: center;
    margin-left: 6px;
  }
</style>
