<script lang="ts">
  import * as api from '../api';
  import type { SprintMode } from '../api';
  import { getDesk } from '../desk.svelte';
  import { t } from '../language/language.svelte';
  import { Lookup } from '../ui/lookup.svelte';
  import { PUZZLE_SPRINTS, SPRINTS } from './sprint.svelte';

  const desk = getDesk();
  const bests = new Lookup(() => true, api.sprintBests);
  const bestOf = (mode: SprintMode) => bests.answer?.find((best) => best.mode === mode)?.score;
</script>

<section aria-labelledby="sprint">
  <h2 id="sprint">{t('Puzzle sprint')}</h2>
  <p>{t('Solve as many as you can. They start easy and get harder.')}</p>
  <ul>
    {#each PUZZLE_SPRINTS as mode (mode)}
      <li>
        <button type="button" onclick={() => desk.sprint(mode)}>
          <b>{t(SPRINTS[mode].name)}</b>
          <small class="muted">{t(SPRINTS[mode].about)}</small>
          <small class="numbers">
            {const best = $derived(bestOf(mode))}
            {best ? t('Best: {best}', { best }) : t('No score yet')}
          </small>
        </button>
      </li>
    {/each}
  </ul>
</section>

<style>
  ul {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(150px, 1fr));
    gap: 10px;
    max-width: 760px;
  }

  button {
    display: grid;
    gap: 2px;
    width: 100%;
    padding: 10px 14px;
    text-align: start;
  }
</style>
