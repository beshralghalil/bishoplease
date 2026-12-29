<script lang="ts">
  import * as api from '../api';
  import NoAccount from '../accounts/NoAccount.svelte';
  import { getDesk } from '../desk.svelte';
  import { collection } from '../games/collection.svelte';
  import { t } from '../language/language.svelte';
  import { people } from '../people/people.svelte';
  import PeopleModel from '../people/PeopleModel.svelte';
  import { reviewer } from '../train/reviewer.svelte';
  import Today from '../train/Today.svelte';
  import { Lookup } from '../ui/lookup.svelte';
  import Progress from './Progress.svelte';
  import PuzzlePicks from './PuzzlePicks.svelte';
  import { weakSpots } from './spots';

  const desk = getDesk();

  const hasAccount = $derived(collection.own.length > 0);
  const patterns = new Lookup(
    () => (hasAccount ? { games: collection.version, reviews: reviewer.version } : undefined),
    api.mistakePatterns,
  );
  const repertoires = new Lookup(() => true, api.listRepertoires);
  const spots = $derived(patterns.answer ? weakSpots(patterns.answer) : []);
  const moves = $derived(
    repertoires.answer?.reduce((sum, repertoire) => sum + repertoire.moves, 0) ?? 0,
  );
</script>

<div class="dashboard">
  <div class="main">
    <div class="panel card"><Today /></div>
    <div class="panel card"><PuzzlePicks /></div>
  </div>
  <div class="side">
    <div class="panel card"><Progress /></div>
    <section class="panel card" aria-labelledby="work">
      <h2 id="work">{t('Work on this')}</h2>
      {#if !hasAccount}
        {#if collection.isLoaded}
          <p>{t('Link your account to see what costs you most in your games.')}</p>
          <NoAccount />
        {/if}
      {:else if spots.length}
        <ul>
          {#each spots as { title, about, themes } (title)}
            <li>
              <span>
                <b>{title}</b>
                <small class="muted">{about}</small>
              </span>
              {#if themes}
                <button type="button" onclick={() => desk.puzzles(themes)}>{t('Puzzles')}</button>
              {:else}
                <button
                  type="button"
                  onclick={() => desk.findGames({ opening: title, scope: 'accounts' })}
                >
                  {t('Games')}
                </button>
              {/if}
            </li>
          {/each}
        </ul>
      {:else if patterns.answer}
        <p class="muted">
          {reviewer.current
            ? t('The engine is going through your games. This fills up as it goes.')
            : t('A few more of your games have to be reviewed first.')}
        </p>
      {/if}
      {#if hasAccount}
        <button type="button" class="link" onclick={() => desk.learn('mistakes')}>
          {t('All my mistakes')}
        </button>
      {/if}
    </section>
    <section class="panel card" aria-labelledby="openings">
      <h2 id="openings">{t('Openings')}</h2>
      <p>
        {#if moves}
          {t('{moves} moves in {n} repertoires.', { moves, n: repertoires.answer?.length ?? 0 })}
        {:else}
          {t('Save the moves you want to play, and get asked for them before you forget.')}
        {/if}
      </p>
      <button type="button" class="link" onclick={() => desk.learn('openings')}>
        {moves ? t('Practise and edit') : t('Build a repertoire')}
      </button>
    </section>
    {#if !people.isInstalled}
      <section class="panel card">
        <h2>{t('Know what people would play')}</h2>
        <PeopleModel />
      </section>
    {/if}
  </div>
</div>

<style>
  .dashboard {
    display: grid;
    grid-template-columns: minmax(0, 1.8fr) minmax(280px, 1fr);
    gap: 18px;
    max-width: 1180px;
  }

  .main,
  .side {
    display: flex;
    flex-direction: column;
    gap: 18px;
    min-width: 0;
  }

  .card {
    padding: 18px 20px 20px;
  }

  .card > :global(section + section) {
    margin-top: 24px;
  }

  li {
    display: flex;
    gap: 12px;
    align-items: center;
    padding-block: 8px;
    border-bottom: 1px solid var(--border);
  }

  li span {
    flex: 1;
  }

  small {
    display: block;
  }

  .link {
    align-self: start;
  }

  @media (max-width: 900px) {
    .dashboard {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
