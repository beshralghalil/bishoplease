<script lang="ts">
  import { getDesk } from '../desk.svelte';
  import { collection } from '../games/collection.svelte';
  import { t } from '../language/language.svelte';
  import AddPerson from './AddPerson.svelte';
  import PersonCard from './PersonCard.svelte';
  import Statistics from './Statistics.svelte';

  const desk = getDesk();
  let isAdding = $state(false);
  const isEmpty = $derived(collection.isLoaded && !collection.people.length);
</script>

<main class="page">
  <header>
    <h1>{t('Accounts')}</h1>
    {#if collection.accounts.length}
      <button
        type="button"
        disabled={collection.syncing !== undefined}
        onclick={() => collection.sync()}
      >
        {collection.syncing ? t('Getting games…') : t('Get new games')}
      </button>
    {/if}
  </header>
  {#each collection.problems as problem (problem)}<p class="problem">{problem}</p>{/each}

  <div class={{ columns: !isEmpty }}>
    <div class="people">
      {#each collection.people as person (person.id)}<PersonCard {person} />{/each}
      {#if isAdding || isEmpty}
        <section class="panel" aria-label={t('Add a person')}>
          <AddPerson ondone={() => (isAdding = false)} />
        </section>
      {:else if collection.isLoaded}
        <div class="row">
          <button type="button" onclick={() => (isAdding = true)}>{t('Add a person')}</button>
          <button type="button" onclick={() => desk.prepare()}>
            {t('Prepare against an opponent')}
          </button>
        </div>
      {/if}
    </div>
    {#if collection.own.length}<Statistics />{/if}
  </div>
</main>

<style>
  header {
    display: flex;
    gap: 20px;
    align-items: center;
  }

  .columns {
    display: grid;
    grid-template-columns: minmax(300px, 380px) minmax(0, 1fr);
    gap: 32px;
    align-items: start;
  }

  .people {
    display: grid;
    gap: 14px;
    justify-items: stretch;
    max-width: 560px;
  }

  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  section {
    padding: 16px;
  }

  .problem {
    color: var(--danger);
  }

  @media (max-width: 1000px) {
    .columns {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
