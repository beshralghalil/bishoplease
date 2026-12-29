<script lang="ts">
  import { t } from '../language/language.svelte';
  import { SvelteSet } from 'svelte/reactivity';
  import * as api from '../api';
  import { getDesk } from '../desk.svelte';
  import { DEFINITIONS } from '../settings/definitions';
  import SettingField from '../settings/SettingField.svelte';
  import MasterPick from './MasterPick.svelte';
  import { puzzles } from '../train/puzzles.svelte';
  import SprintPicks from '../train/SprintPicks.svelte';
  import { THEMES } from '../train/themes';
  import { Lookup } from '../ui/lookup.svelte';
  import VisionPicks from '../vision/VisionPicks.svelte';
  import TaskBar from '../ui/TaskBar.svelte';

  const desk = getDesk();

  const chosen = new SvelteSet<string>();
  const totals = new Lookup(() => puzzles.version, api.trainingTotals);
  const definitions = DEFINITIONS.filter(({ key }) => ['yourRating', 'puzzleLevel'].includes(key));
</script>

{#if totals.problem}
  <p role="alert">{totals.problem}</p>
{:else if totals.answer && !totals.answer.puzzles}
  <section>
    <h2>{t('Get puzzles')}</h2>
    <p>{t('300,000 puzzles from Lichess (CC0), for offline use.')}</p>
    <div class="row">
      {#if puzzles.task}
        <TaskBar task={puzzles.task} />
      {:else}
        <button type="button" class="primary" onclick={() => puzzles.install()}>
          {t('Get the puzzles (30 MB)')}
        </button>
      {/if}
    </div>
  </section>
{:else if totals.answer}
  <SprintPicks />
  <section>
    <h2>{t('Puzzles by theme')}</h2>
    <p>{t('Pick any number of themes, or none for a mix.')}</p>
    {#each THEMES as { group, themes } (group)}
      <div class="group" role="group" aria-label={t(group)}>
        <span class="muted">{t(group)}</span>
        <div class="row">
          {#each Object.entries(themes) as [theme, name] (theme)}
            <button
              type="button"
              class="theme"
              aria-pressed={chosen.has(theme)}
              onclick={() => (chosen.has(theme) ? chosen.delete(theme) : chosen.add(theme))}
            >
              {t(name)}
            </button>
          {/each}
        </div>
      </div>
    {/each}
    <div class="settings">
      {#each definitions as definition (definition.key)}<SettingField {definition} />{/each}
    </div>
    <div class="row">
      <button type="button" class="primary" onclick={() => desk.puzzles([...chosen])}>
        {t('Start (button)')}
      </button>
      {#if chosen.size}
        <button type="button" onclick={() => chosen.clear()}>{t('Clear the themes')}</button>
      {/if}
    </div>
  </section>
  <section>
    <h2>{t('Failed puzzles')}</h2>
    {#if totals.answer.failed}
      <p>
        {t('{n} puzzles come back in the daily training.', { n: totals.answer.failed })}
      </p>
      <div class="row">
        <button type="button" onclick={() => desk.practise('puzzle')}>{t('Try them again')}</button>
      </div>
    {:else}
      <p class="muted">{t('Puzzles you get wrong are kept here and come back.')}</p>
    {/if}
  </section>
{/if}
<MasterPick />
<VisionPicks />

<style>
  .group {
    display: grid;
    grid-template-columns: 11rem 1fr;
    align-items: baseline;
  }

  @media (max-width: 720px) {
    .group {
      grid-template-columns: 1fr;
    }
  }

  .theme {
    padding: 4px 10px;
    font-size: 0.875rem;
  }

  .theme[aria-pressed='true'] {
    color: var(--on-accent);
    background: var(--accent);
    border-color: var(--accent);
  }

  .settings {
    max-width: 560px;
  }
</style>
