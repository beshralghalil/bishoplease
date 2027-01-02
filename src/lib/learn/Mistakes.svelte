<script lang="ts">
  import Say from '../language/Say.svelte';
  import * as api from '../api';
  import NoAccount from '../accounts/NoAccount.svelte';
  import { SPEEDS } from '../accounts/rules';
  import type { MissedWin, Rate, Speed } from '../api';
  import MiniBoard from '../board/MiniBoard.svelte';
  import { getDesk } from '../desk.svelte';
  import { t } from '../language/language.svelte';
  import { missedDrill } from './drills';
  import { LEFT, PHASES, REASONS, SPENT } from './spots';
  import { collection } from '../games/collection.svelte';
  import GameList from '../games/GameList.svelte';
  import { formatScore } from '../engine/score';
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
  const missed = new Lookup(version, api.missedWins);
  const drills = $derived(missed.answer?.map(missedDrill) ?? []);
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

  const scoreOf = ({ fen, score }: MissedWin) =>
    formatScore(turnOf(fen) === 'white' ? score : { ...score, value: -score.value });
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
      <p>{t('Link your account, and the engine looks for the mistakes in your games.')}</p>
      <NoAccount />
    </section>
  {/if}
{:else if found.problem}
  <p role="alert">{found.problem}</p>
{:else if found.answer}
  {const { games, waiting, accuracy, phases, reasons, openings, repeated } = $derived(found.answer)}
  <section>
    <h2>{t('Find them in all your games')}</h2>
    {#if reviewer.current}
      {const { title, left, done } = $derived(reviewer.current)}
      <p>
        <Say text={'Looking at {game}. {n} to go. You can do something else.'} n={left}>
          {#snippet game()}<GameTitle {title} />{/snippet}
        </Say>
      </p>
      <progress value={done} aria-label={t('This game')}></progress>
    {:else if waiting}
      <p>
        {games
          ? t('{games} reviewed, {waiting} to go. Runs in the background.', { games, waiting })
          : t('{waiting} to go. Runs in the background.', { waiting })}
      </p>
    {:else}
      <p>
        {games ? t('All {n} games are reviewed.', { n: games }) : t('No games to review yet.')}
      </p>
    {/if}
    <div class="row">
      {#if reviewer.isOn}
        <button type="button" onclick={() => reviewer.stop()}>{t('Pause')}</button>
      {:else if waiting}
        <button type="button" class="primary" onclick={() => reviewer.start()}>
          {games ? t('Go on') : t('Start (button)')}
        </button>
      {/if}
      {#if totals.answer?.mistakes}
        <button type="button" onclick={() => desk.practise('mistake')}>
          {t('Practise the {n} mistakes', { n: totals.answer.mistakes })}
        </button>
      {/if}
    </div>
  </section>

  {#if missed.answer?.length}
    <section>
      <h2>{t('Win your won games')}</h2>
      <p>{t('You were winning here. Play on, and this time win.')}</p>
      <ul class="boards">
        {#each missed.answer as win, index (win.game)}
          <li>
            <MiniBoard fen={win.fen} orientation={turnOf(win.fen)} />
            <span>
              <GameTitle title={win.title} />
              <small class="muted">
                {win.drawn
                  ? t('You had {score} and drew.', { score: scoreOf(win) })
                  : t('You had {score} and lost.', { score: scoreOf(win) })}
              </small>
            </span>
            <span class="row">
              <button type="button" onclick={() => desk.startDrill(drills[index]!, drills)}>
                {t('Play on')}
              </button>
              <button type="button" onclick={() => desk.openFound(win.game, win.at)}>
                {t('Show the game')}
              </button>
            </span>
          </li>
        {/each}
      </ul>
    </section>
  {/if}

  {#if games}
    <section>
      <h2>{t('What they have in common')}</h2>
      {#if accuracy !== null}
        <p>{t('Your average accuracy is {accuracy}.', { accuracy: `${Math.round(accuracy)}%` })}</p>
      {/if}
      <div class="tables">
        {@render rates(
          t('Part of the game'),
          phases.filter(({ of }) => of),
          ({ name }) => t(PHASES[name] ?? name),
          100,
          t('Mistakes in 100 moves'),
        )}
        {#if reasons.length}
          {@render rates(
            t('What went wrong'),
            reasons,
            ({ name }) => t(REASONS[name] ?? name),
            100,
            t('% of mistakes'),
          )}
        {/if}
        {#if openings.length}
          {@render rates(
            t('Opening'),
            openings,
            ({ name, you }) =>
              t(you === 'white' ? '{opening} as White' : '{opening} as Black', { opening: name }),
            1,
            t('Mistakes per game'),
          )}
        {/if}
      </div>
    </section>
    {#if pace}
      <section>
        <header>
          <h2>{t('Mistakes and your clock')}</h2>
          <select aria-label={t('Speed')} bind:value={() => pace.speed, (value) => (speed = value)}>
            {#each found.answer.paces as { speed } (speed)}
              <option value={speed}>{t(SPEEDS[speed])}</option>
            {/each}
          </select>
        </header>
        <p class="muted">{t('Without the first ten moves.')}</p>
        <div class="tables">
          {@render rates(
            t('Time for the move'),
            pace.spent,
            ({ name }) => t(SPENT[name] ?? name),
            100,
            t('Mistakes in 100 moves'),
          )}
          {@render rates(
            t('Time left'),
            pace.left,
            ({ name }) => t(LEFT[name] ?? name),
            100,
            t('Mistakes in 100 moves'),
          )}
        </div>
      </section>
    {/if}
    {#if repeated.length}
      <section>
        <h2>{t('Mistakes you made more than once')}</h2>
        <ul class="boards">
          {#each repeated as { fen, san: played, best, times, game } (`${fen} ${played}`)}
            <li>
              <MiniBoard {fen} orientation={turnOf(fen)} />
              <span>
                <b>{san(played)}</b>
                {t('{n} times. {move} is better.', { n: times, move: san(best) })}
              </span>
              <button type="button" onclick={() => desk.openFound(game)}>{t('Show a game')}</button>
            </li>
          {/each}
        </ul>
      </section>
    {/if}
  {/if}

  <section>
    <h2>{t('Go through a game you lost')}</h2>
    {#if lost.answer?.games.length}
      <GameList games={lost.answer.games.slice(0, LOST)} onopen={({ id }) => desk.openFound(id)}>
        {#snippet actions({ id, you })}
          <button type="button" onclick={() => desk.learnFrom(id, you ?? 'white')}>
            {t('Replay mistakes')}
          </button>
        {/snippet}
      </GameList>
    {:else}
      <p class="muted">
        {collection.syncing ? t('Getting your games…') : t('No lost games. Well played.')}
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
    padding-block: 5px;
    padding-inline: 12px 0;
    text-align: end;
  }

  th:first-child {
    padding-inline-start: 0;
    text-align: start;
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
    border-start-end-radius: 3px;
    border-end-end-radius: 3px;
  }

  .boards {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(190px, 50% - 10px), 1fr));
    gap: 20px;
  }

  .boards li {
    display: grid;
    gap: 8px;
    align-content: start;
    justify-items: start;
  }

  .boards small {
    display: block;
  }
</style>
