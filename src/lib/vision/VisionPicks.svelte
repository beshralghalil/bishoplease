<script lang="ts">
  import * as api from '../api';
  import { getDesk } from '../desk.svelte';
  import { SPRINTS } from '../train/sprint.svelte';
  import { Lookup } from '../ui/lookup.svelte';

  const desk = getDesk();
  const MODES = ['coordinates', 'vision'] as const;
  const bests = new Lookup(() => true, api.sprintBests);
</script>

<section aria-labelledby="vision">
  <h2 id="vision">See the board</h2>
  <div class="row">
    {#each MODES as mode (mode)}
      {const best = $derived(bests.answer?.find((best) => best.mode === mode)?.score)}
      <button type="button" onclick={() => desk.see(mode)}>
        <b>{SPRINTS[mode].name}</b>
        <small class="muted">{SPRINTS[mode].about}</small>
        <small class="numbers">{best ? `Best: ${best}` : 'No score yet'}</small>
      </button>
    {/each}
  </div>
</section>

<style>
  button {
    display: grid;
    flex: 1;
    gap: 2px;
    max-width: 260px;
    padding: 10px 14px;
    text-align: left;
  }
</style>
