<script lang="ts">
  import * as api from '../api';
  import NoAccount from '../accounts/NoAccount.svelte';
  import { SPEEDS } from '../accounts/rules';
  import type { Rate, Speed } from '../api';
  import MiniBoard from '../board/MiniBoard.svelte';
  import { getDesk } from '../desk.svelte';
  import { LEFT, PHASES, REASONS, SPENT } from './spots';
  import { collection } from '../games/collection.svelte';
  import GameList from '../games/GameList.svelte';
  import { showSan, turnOf } from '../moves/notation';
  import { settings } from '../settings/settings.svelte';
  import GameTitle from '../train/GameTitle.svelte';
  import { reviewer } from '../train/reviewer.svelte';
  import { Lookup } from '../ui/lookup.svelte';

  const desk = getDesk();
  const LOST = 5;
  const hasAccount = $derived(collection.own.length > 0);
  const version = () =>
    hasAccount ? { games: collection.version, reviews: reviewer.version } : undefined;
  const found = new Lookup(version, api.mistakePatterns);
  const totals = new Lookup(version, api.trainingTotals);
  const lost = new Lookup(
    () => (hasAccount ? collection.version : undefined),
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

  let speed = $state<Speed>();
  const pace = $derived(
    found.answer?.paces.find((pace) => pace.speed === speed) ?? found.answer?.paces[0],
  );

  const san = (text: string) => showSan(text, settings.values.notation === 'symbols');
</script>

{#snippet rates(
  title: string,
  rows: Rate[],
  nameOf: (rate: Rate) => string,
  per: number,
  unit: string,
)}
  {const values = $derived(rows.map(({ slips, of }) => (of ? (slips / of) * per : 0)))}
  {const most = $derived(Math.max(...values, 0))}
  <table class="panel numbers">
    <thead>
      <tr><th scope="col">{title}</th><th scope="col" colspan="2">{unit}</th></tr>
    </thead>
    <tbody>
      {#each rows as rate, index (`${rate.name} ${rate.you}`)}
        {const value = $derived(values[index] ?? 0)}
        <tr>
          <th scope="row">{nameOf(rate)}</th>
          <td class="bar"><i style:width="{most ? (value / most) * 100 : 0}%"></i></td>
          <td>{per === 100 ? Math.round(value) : value.toFixed(1)}</td>
        </tr>
      {/each}
    </tbody>
  </table>
{/snippet}

{#if !hasAccount}
  {#if collection.isLoaded}
    <section>
      <p>Link your account, and the engine looks for the mistakes in your games.</p>
      <NoAccount />
    </section>
  {/if}
{:else if found.problem}
  <p role="alert">{found.problem}</p>
{:else if found.answer}
  {const { games, waiting, accuracy, phases, reasons, openings, repeated } = $derived(found.answer)}
  <section>
    <h2>Find them in all your games</h2>
    {#if reviewer.current}
      {const { title, left, done } = $derived(reviewer.current)}
      <p>
        Looking at <GameTitle {title} />. {left.toLocaleString()} to go. You can do something else.
      </p>
      <progress value={done} aria-label="This game"></progress>
    {:else if waiting}
      <p>
        {games ? `${games.toLocaleString()} reviewed, ` : ''}{waiting.toLocaleString()}
        {waiting === 1 ? 'game waits' : 'games wait'}. The engine goes through them while you do
        something else, the newest first.
      </p>
    {:else}
      <p>
        {games ? `All ${games.toLocaleString()} games are reviewed.` : 'No games to review yet.'}
      </p>
    {/if}
    <div class="row">
      {#if reviewer.isOn}
        <button type="button" onclick={() => reviewer.stop()}>Pause</button>
      {:else if waiting}
        <button type="button" class="primary" onclick={() => reviewer.start()}>
          {games ? 'Go on' : 'Start'}
        </button>
      {/if}
      {#if totals.answer?.mistakes}
        <button type="button" onclick={() => desk.practise('mistake')}>
          Practise {totals.answer.mistakes === 1
            ? 'the mistake'
            : `the ${totals.answer.mistakes.toLocaleString()} mistakes`}
        </button>
      {/if}
    </div>
  </section>

  {#if games}
    <section>
      <h2>What they have in common</h2>
      {#if accuracy !== null}
        <p>Your average accuracy is {Math.round(accuracy)}%.</p>
      {/if}
      <div class="tables">
        {@render rates(
          'Part of the game',
          phases.filter(({ of }) => of),
          ({ name }) => PHASES[name] ?? name,
          100,
          'Mistakes in 100 moves',
        )}
        {#if reasons.length}
          {@render rates(
            'What went wrong',
            reasons,
            ({ name }) => REASONS[name] ?? name,
            100,
            '% of mistakes',
          )}
        {/if}
        {#if openings.length}
          {@render rates(
            'Opening',
            openings,
            ({ name, you }) => `${name} as ${you === 'white' ? 'White' : 'Black'}`,
            1,
            'Mistakes per game',
          )}
        {/if}
      </div>
    </section>
    {#if pace}
      <section>
        <header>
          <h2>Mistakes and your clock</h2>
          <select aria-label="Speed" bind:value={() => pace.speed, (value) => (speed = value)}>
            {#each found.answer.paces as { speed } (speed)}
              <option value={speed}>{SPEEDS[speed]}</option>
            {/each}
          </select>
        </header>
        <p class="muted">
          Without the first ten moves, which are often known by heart. Hard positions take longer
          and also bring more mistakes.
        </p>
        <div class="tables">
          {@render rates(
            'Time for the move',
            pace.spent,
            ({ name }) => SPENT[name] ?? name,
            100,
            'Mistakes in 100 moves',
          )}
          {@render rates(
            'Time left',
            pace.left,
            ({ name }) => LEFT[name] ?? name,
            100,
            'Mistakes in 100 moves',
          )}
        </div>
      </section>
    {/if}
    {#if repeated.length}
      <section>
        <h2>Mistakes you made more than once</h2>
        <ul class="repeated">
          {#each repeated as { fen, san: played, best, times, game } (`${fen} ${played}`)}
            <li>
              <MiniBoard {fen} orientation={turnOf(fen)} />
              <span>
                <b>{san(played)}</b>
                {times} times. {san(best)} is better.
              </span>
              <button type="button" onclick={() => desk.openFound(game)}>Show a game</button>
            </li>
          {/each}
        </ul>
      </section>
    {/if}
  {/if}

  <section>
    <h2>Go through a game you lost</h2>
    {#if lost.answer?.games.length}
      <GameList games={lost.answer.games.slice(0, LOST)} onopen={({ id }) => desk.openFound(id)}>
        {#snippet actions({ id, you })}
          <button type="button" onclick={() => desk.learnFrom(id, you ?? 'white')}>
            Replay mistakes
          </button>
        {/snippet}
      </GameList>
    {:else}
      <p class="muted">
        {collection.syncing ? 'Getting your games…' : 'No lost games. Well played.'}
      </p>
    {/if}
  </section>
{/if}

<style>
  header {
    display: flex;
    flex-wrap: wrap;
    gap: 12px;
    align-items: center;
  }

  progress {
    width: min(100%, 420px);
    accent-color: var(--accent);
  }

  .tables {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 380px), 1fr));
    gap: 16px;
    align-items: start;
  }

  table {
    width: 100%;
    padding: 8px 14px 12px;
    border-spacing: 0;
  }

  th,
  td {
    padding: 5px 0 5px 12px;
    text-align: right;
  }

  th:first-child {
    padding-left: 0;
    text-align: left;
  }

  thead th {
    font-size: 0.875rem;
    font-weight: 400;
    color: var(--muted);
  }

  thead th:first-child {
    font-size: 0.9375rem;
    font-weight: 650;
    color: var(--text);
  }

  tbody th {
    font-weight: 400;
  }

  .bar {
    width: 34%;
  }

  .bar i {
    display: block;
    height: 10px;
    background: var(--accent);
    border-radius: 0 3px 3px 0;
  }

  .repeated {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(190px, 1fr));
    gap: 20px;
  }

  .repeated li {
    display: grid;
    gap: 8px;
    justify-items: start;
  }
</style>
