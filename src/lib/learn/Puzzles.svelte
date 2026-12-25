<script lang="ts">
  import { SvelteSet } from 'svelte/reactivity';
  import * as api from '../api';
  import { getDesk } from '../desk.svelte';
  import { DEFINITIONS } from '../settings/definitions';
  import SettingField from '../settings/SettingField.svelte';
  import { settings } from '../settings/settings.svelte';
  import { puzzleRating } from '../train/plan';
  import { puzzles } from '../train/puzzles.svelte';
  import { THEMES } from '../train/themes';
  import { Lookup } from '../ui/lookup.svelte';
  import { notices } from '../ui/notices.svelte';

  const desk = getDesk();
  /** Puzzles to fetch at a time. */
  const BATCH = 20;

  const chosen = new SvelteSet<string>();
  const totals = new Lookup(() => puzzles.version, api.trainingTotals);
  const definitions = DEFINITIONS.filter(({ key }) => ['yourRating', 'puzzleLevel'].includes(key));

  async function start() {
    const themes = [...chosen];
    const more = () => api.themePuzzles(themes, puzzleRating(settings.values), BATCH);
    const exercises = await notices.attempt(more);
    if (exercises) desk.solve({ title: 'Puzzles', exercises, more });
  }

  async function again() {
    const exercises = await notices.attempt(() => api.practise('puzzle', BATCH));
    if (exercises) desk.solve({ title: 'Failed puzzles', exercises });
  }
</script>

{#if totals.problem}
  <p role="alert">{totals.problem}</p>
{:else if totals.answer && !totals.answer.puzzles}
  <section>
    <h2>Get puzzles</h2>
    <p>
      300,000 puzzles from real games, made by Lichess and free for everyone (CC0). They work
      offline.
    </p>
    <div class="row">
      <button
        type="button"
        class="primary"
        disabled={puzzles.progress !== undefined}
        onclick={() => puzzles.install()}
      >
        {puzzles.progress === undefined
          ? 'Get the puzzles (30 MB)'
          : `Downloading ${puzzles.progress}%`}
      </button>
    </div>
  </section>
{:else if totals.answer}
  <section>
    <h2>Puzzles by theme</h2>
    <p>Pick any number of themes, or none for a mix.</p>
    {#each THEMES as { group, themes } (group)}
      <div class="group" role="group" aria-label={group}>
        <span class="muted">{group}</span>
        <div class="row">
          {#each Object.entries(themes) as [theme, name] (theme)}
            <button
              type="button"
              class="theme"
              aria-pressed={chosen.has(theme)}
              onclick={() => (chosen.has(theme) ? chosen.delete(theme) : chosen.add(theme))}
            >
              {name}
            </button>
          {/each}
        </div>
      </div>
    {/each}
    <div class="settings">
      {#each definitions as definition (definition.key)}<SettingField {definition} />{/each}
    </div>
    <div class="row">
      <button type="button" class="primary" onclick={start}>Start</button>
      {#if chosen.size}
        <button type="button" onclick={() => chosen.clear()}>Clear the themes</button>
      {/if}
    </div>
  </section>
  <section>
    <h2>Failed puzzles</h2>
    {#if totals.answer.failed}
      <p>
        {totals.answer.failed === 1 ? '1 puzzle comes' : `${totals.answer.failed} puzzles come`}
        back in the daily training. You can also try the shakiest now.
      </p>
      <div class="row"><button type="button" onclick={again}>Try them again</button></div>
    {:else}
      <p class="muted">Puzzles you get wrong are kept here and come back.</p>
    {/if}
  </section>
{/if}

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
