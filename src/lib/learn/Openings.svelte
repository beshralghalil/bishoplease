<script lang="ts">
  import Say from '../language/Say.svelte';
  import * as api from '../api';
  import type { Color, Departure, Repertoire } from '../api';
  import { getDesk } from '../desk.svelte';
  import { collection } from '../games/collection.svelte';
  import { t } from '../language/language.svelte';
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
  const sideOf = (side: Color) => (side === 'white' ? t('White') : t('Black'));
  const isSymbols = $derived(settings.values.notation === 'symbols');
  const san = (text: string) => showSan(text, isSymbols);
  const games = (count: number) => t('{n} games', { n: count });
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
    <small class="muted">{t('after {line}', { line: showLine(fen, line, isSymbols) })}</small>
  {/if}
{/snippet}

<OpeningList />

<section>
  <h2>{t('Your repertoires')}</h2>
  {#if found.answer?.length}
    <ul class="list">
      {#each found.answer as repertoire (repertoire.name)}
        <li>
          <span>
            {titleOf(repertoire.name)}
            <span class="muted">
              {t(repertoire.side === 'white' ? 'for White, {n} moves' : 'for Black, {n} moves', {
                n: repertoire.moves,
              })}
            </span>
          </span>
          <button type="button" onclick={() => desk.openSaved(repertoire.name)}>{t('Edit')}</button>
          <button type="button" onclick={() => practise(repertoire)}>
            {t('Practise every line')}
          </button>
        </li>
      {/each}
    </ul>
  {:else if found.answer}
    <p>{t('The moves you want to play, asked again before you forget them.')}</p>
  {/if}
  <div class="row">
    <button type="button" onclick={() => create('white')}>{t('New for White')}</button>
    <button type="button" onclick={() => create('black')}>{t('New for Black')}</button>
    {#if collection.own.length}
      <label>
        <input type="checkbox" bind:checked={fromGames} />
        {t('Start with the moves I play most')}
      </label>
    {/if}
  </div>
</section>

{#if check.problem}
  <p role="alert">{check.problem}</p>
{:else if check.answer}
  <section>
    <h2>{t('Where you left your repertoire')}</h2>
    {#if yours.length}
      <ul class="list">
        {#each yours as departure (`${departure.fen} ${departure.san}`)}
          <li>
            <span>
              <Say text={'You played {move} instead of {expected}'}>
                {#snippet move()}<b>
                    {showNext(departure.fen, departure.san, isSymbols)}
                  </b>{/snippet}
                {#snippet expected()}{departure.expected.map(san).join(' / ')}{/snippet}
              </Say>
              <span class="muted">
                {t('in {games}, scoring {score}', {
                  games: games(departure.games),
                  score: score(departure),
                })}
              </span>
              {@render before(departure)}
            </span>
            <button type="button" onclick={() => desk.openFound(departure.game)}>
              {t('Show a game')}
            </button>
          </li>
        {/each}
      </ul>
    {:else}
      <p class="muted">{t('You never did.')}</p>
    {/if}
  </section>
  <section>
    <h2>{t('Moves your opponents played that you have no answer to')}</h2>
    {#if theirs.length}
      <ul class="list">
        {#each theirs as departure (`${departure.fen} ${departure.san}`)}
          <li>
            <span>
              <b><bdi>{showNext(departure.fen, departure.san, isSymbols)}</bdi></b>
              <span class="muted">
                {t('in {games} as {side}, scoring {score}', {
                  games: games(departure.games),
                  side: sideOf(departure.side),
                  score: score(departure),
                })}
              </span>
              {@render before(departure)}
            </span>
            <button type="button" onclick={() => answer(departure)}> {t('Add an answer')} </button>
          </li>
        {/each}
      </ul>
    {:else}
      <p class="muted">{t('None.')}</p>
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
    margin-inline-start: 6px;
  }
</style>
