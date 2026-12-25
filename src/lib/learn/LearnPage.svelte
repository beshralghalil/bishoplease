<script lang="ts">
  import { getDesk, type LearnTab } from '../desk.svelte';
  import { people } from '../people/people.svelte';
  import PeopleModel from '../people/PeopleModel.svelte';
  import Today from '../train/Today.svelte';
  import Tabs from '../ui/Tabs.svelte';
  import Mistakes from './Mistakes.svelte';
  import Openings from './Openings.svelte';
  import Puzzles from './Puzzles.svelte';

  const desk = getDesk();
  const TABS: { id: LearnTab; label: string }[] = [
    { id: 'today', label: 'Today' },
    { id: 'openings', label: 'Openings' },
    { id: 'puzzles', label: 'Puzzles' },
    { id: 'mistakes', label: 'My mistakes' },
  ];
</script>

<main class="page">
  <h1>Learn</h1>
  <div class="tabs">
    <Tabs label="What to learn" tabs={TABS} controls="learn" bind:value={desk.learnTab} />
  </div>
  <div class="content" id="learn" role="tabpanel" aria-labelledby="tab-{desk.learnTab}">
    {#if desk.learnTab === 'today'}
      <Today />
    {:else if desk.learnTab === 'openings'}
      <Openings />
    {:else if desk.learnTab === 'puzzles'}
      <Puzzles />
    {:else}
      <Mistakes />
    {/if}
    {#if !people.isInstalled && (desk.learnTab === 'today' || desk.learnTab === 'openings')}
      <section>
        <h2>Know what people would play</h2>
        <PeopleModel />
      </section>
    {/if}
  </div>
</main>

<style>
  .tabs {
    max-width: 560px;
  }

  .content {
    display: flex;
    flex-direction: column;
    gap: 32px;
    max-width: 860px;
  }

  .content :global(section) {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .content :global(section > p) {
    max-width: 62ch;
  }

  .content :global(.row) {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    align-items: center;
  }

  .content :global(.list > li) {
    display: flex;
    gap: 8px;
    align-items: center;
    padding: 8px 0;
    border-bottom: 1px solid var(--border);
  }

  .content :global(.list > li > :first-child) {
    flex: 1;
  }
</style>
