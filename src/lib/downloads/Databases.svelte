<script lang="ts">
  import * as api from '../api';
  import type { DatabaseOffer } from '../api';
  import { getDesk } from '../desk.svelte';
  import { collection } from '../games/collection.svelte';
  import { showDay } from '../games/found';
  import { locale, t } from '../language/language.svelte';
  import { Lookup } from '../ui/lookup.svelte';
  import { notices } from '../ui/notices.svelte';
  import { tasks } from '../ui/tasks.svelte';
  import Row from '../ui/Row.svelte';

  const desk = getDesk();
  const COLLECTIONS = [
    {
      id: 'broadcasts',
      title: t('Tournaments'),
      about: t(
        'Games of masters from tournaments all over the world, collected by Lichess (CC BY-SA 4.0). About 25 MB and 100 MB on your disk for each month.',
      ),
    },
    {
      id: 'twic',
      title: t('The Week in Chess'),
      about: t(
        'Tournament games of each week with ratings and titles, collected by Mark Crowther. Free for personal use. About 3 MB and 40 MB on your disk for each week.',
      ),
    },
    {
      id: 'elite',
      title: t('Lichess Elite'),
      about: t(
        'Online games between players rated 2300 and higher, without bullet, picked by Nikonoel (CC0). About 100 MB for each month, and 800 MB on your disk.',
      ),
    },
  ] as const;
  const MONTH = new Intl.DateTimeFormat(locale(), { month: 'long' });
  const found = new Lookup(() => true, api.databaseOffers);

  let removing = $state<number>();
  let duplicates = $state<number>();
  let isCleaning = $state(false);

  async function clean() {
    isCleaning = true;
    duplicates = duplicates
      ? await collection.removeDuplicates()
      : await notices.attempt(api.countDuplicates);
    isCleaning = false;
  }

  const isInstalled = ({ title }: DatabaseOffer) =>
    collection.databases.some(({ name }) => name === title);
  /** A month, or the day a week came out. */
  const nameOf = ({ date }: DatabaseOffer) =>
    date.length > 7 ? showDay(date) : MONTH.format(new Date(`${date}-15`));
  const isBusy = $derived(collection.adding !== undefined);

  function years(id: DatabaseOffer['collection']) {
    const offers = (found.answer ?? []).filter((offer) => offer.collection === id);
    return Object.entries(Object.groupBy(offers, ({ date }) => date.slice(0, 4))).reverse();
  }
</script>

<section>
  <h2>{t('Installed')}</h2>
  <ul>
    {#each collection.databases as { id, name, games } (id)}
      <Row title={name} about={t('{n} games', { n: games })}>
        <button type="button" onclick={() => desk.findGames({ scope: 'databases', source: id })}>
          {t('Search')} <span class="visually-hidden">{name}</span>
        </button>
        {#if removing === id}
          <button type="button" class="danger" onclick={() => collection.remove(id)}>
            {t('Remove {n} games', { n: games })}
          </button>
        {:else}
          <button type="button" onclick={() => (removing = id)}>
            {t('Remove')} <span class="visually-hidden">{name}</span>
          </button>
        {/if}
      </Row>
    {:else}
      <li class="muted">
        {t('No database yet. They power the openings and the search, and work offline.')}
      </li>
    {/each}
  </ul>
  <div class="row">
    <button type="button" disabled={isBusy} onclick={() => collection.importFile()}>
      {t('Add your own PGN file')}
    </button>
    {#if collection.databases.length}
      <button type="button" disabled={isBusy || isCleaning} onclick={clean}>
        {#if isCleaning}
          {t('Looking through the games…')}
        {:else if duplicates}
          {t('Remove {n} duplicates', { n: duplicates })}
        {:else}
          {t('Find duplicates')}
        {/if}
      </button>
      {#if duplicates === 0}<span class="muted" role="status">{t('No duplicates.')}</span>{/if}
    {/if}
  </div>
  <p class="muted">{t('Any PGN file works. A million games need about 3 GB.')}</p>
</section>

{#if found.problem}
  <p role="alert">{found.problem}</p>
{:else if !found.answer}
  <p class="muted">{t('Looking for databases…')}</p>
{:else}
  {#each COLLECTIONS as { id, title, about } (id)}
    <section>
      <h2>{title}</h2>
      <p>{about}</p>
      {#each years(id) as [year, offers = []], index (year)}
        <details open={index === 0}>
          <summary>
            <b>{year}</b>
            <span class="muted">
              {t(id === 'twic' ? '{n} weeks' : '{n} months', { n: offers.length })}
            </span>
          </summary>
          <ul class="months">
            {#each offers as offer (offer.id)}
              {const name = $derived(nameOf(offer))}
              <li>
                <span>{name}</span>
                <small class="muted numbers">
                  {offer.games ? t('{n} games', { n: offer.games }) : ''}
                </small>
                {#if collection.adding?.title === offer.title}
                  <button
                    type="button"
                    aria-label={t('Cancel: {title}', { title: offer.title })}
                    disabled={collection.adding.isStopping}
                    onclick={() => tasks.stop('database')}
                  >
                    {t('Cancel')}
                  </button>
                {:else if isInstalled(offer)}
                  <b class="on">{t('Added')}</b>
                {:else}
                  <button
                    type="button"
                    aria-label={t('Add {title}, {name}', {
                      title,
                      name: id === 'twic' ? name : `${name} ${year}`,
                    })}
                    disabled={isBusy}
                    onclick={() => collection.install(offer.id, offer.title)}
                  >
                    {t('Add')}
                  </button>
                {/if}
              </li>
            {/each}
          </ul>
        </details>
      {:else}
        <p class="muted">{t('Not available right now.')}</p>
      {/each}
    </section>
  {/each}
{/if}

<style>
  details {
    border-bottom: 1px solid var(--border);
  }

  summary {
    padding: 8px 0;
    cursor: pointer;
  }

  .months {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(230px, 1fr));
    gap: 8px 24px;
    padding-bottom: 14px;
  }

  .months li {
    display: grid;
    grid-template-columns: 1fr auto;
    align-items: center;
  }

  small {
    grid-row: 2;
  }

  .months button,
  .months .on {
    grid-row: 1 / 3;
    grid-column: 2;
    padding: 3px 12px;
  }

  .danger {
    color: var(--danger);
  }
</style>
