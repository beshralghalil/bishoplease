<script lang="ts">
  import { collection } from '../games/collection.svelte';
  import AddPerson from './AddPerson.svelte';
  import PersonCard from './PersonCard.svelte';
  import Statistics from './Statistics.svelte';

  let isAdding = $state(false);
  const isEmpty = $derived(collection.isLoaded && !collection.people.length);
</script>

<main class="page">
  <header>
    <h1>Accounts</h1>
    {#if collection.accounts.length}
      <button
        type="button"
        disabled={collection.syncing !== undefined}
        onclick={() => collection.sync()}
      >
        {collection.syncing === undefined
          ? 'Get new games'
          : `Getting games${collection.syncing ? `: ${collection.syncing.toLocaleString()}` : ''}…`}
      </button>
    {/if}
  </header>
  {#each collection.problems as problem (problem)}<p class="problem">{problem}</p>{/each}

  <div class={{ columns: !isEmpty }}>
    <div class="people">
      {#if isEmpty}
        <p>
          Link your accounts to see your games, statistics and mistakes. You can add other people
          too, such as a friend or a student.
        </p>
      {/if}
      {#each collection.people as person (person.id)}<PersonCard {person} />{/each}
      {#if isAdding || isEmpty}
        <section class="panel" aria-label="Add a person">
          <AddPerson ondone={() => (isAdding = false)} />
        </section>
      {:else if collection.isLoaded}
        <button type="button" onclick={() => (isAdding = true)}>Add a person</button>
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

  .people > button {
    justify-self: start;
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
