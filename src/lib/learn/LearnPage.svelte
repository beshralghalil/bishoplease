<script lang="ts">
  import { getDesk, type LearnTab } from '../desk.svelte';
  import { t } from '../language/language.svelte';
  import Tabs from '../ui/Tabs.svelte';
  import Dashboard from './Dashboard.svelte';
  import Drills from './Drills.svelte';
  import Mistakes from './Mistakes.svelte';
  import Openings from './Openings.svelte';
  import Puzzles from './Puzzles.svelte';

  const desk = getDesk();
  const TABS: { id: LearnTab; label: string }[] = [
    { id: 'today', label: t('Overview') },
    { id: 'openings', label: t('Openings') },
    { id: 'puzzles', label: t('Puzzles') },
    { id: 'endgames', label: t('Endgames') },
    { id: 'mistakes', label: t('My mistakes') },
  ];
</script>

<main class="page">
  <h1>{t('Learn')}</h1>
  <div class="tabs">
    <Tabs label={t('What to learn')} tabs={TABS} controls="learn" bind:value={desk.learnTab} />
  </div>
  <div class="content" id="learn" role="tabpanel" aria-labelledby="tab-{desk.learnTab}">
    {#if desk.learnTab === 'today'}
      <Dashboard />
    {:else if desk.learnTab === 'openings'}
      <Openings />
    {:else if desk.learnTab === 'puzzles'}
      <Puzzles />
    {:else if desk.learnTab === 'endgames'}
      <Drills />
    {:else}
      <Mistakes />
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
  }

  .content > :global(section) {
    max-width: 860px;
  }

  .content :global(section:not([aria-labelledby='today'])) {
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
