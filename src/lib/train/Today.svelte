<script lang="ts">
  import * as api from '../api';
  import { getDesk } from '../desk.svelte';
  import { collection } from '../games/collection.svelte';
  import { settings } from '../settings/settings.svelte';
  import { Lookup } from '../ui/lookup.svelte';
  import { describe, planFor } from './plan';
  import { reviewer } from './reviewer.svelte';

  const desk = getDesk();

  const today = new Lookup(
    () => {
      // These bring new things to do.
      void [reviewer.version, collection.version];
      return planFor(settings.values, new Date());
    },
    (plan) => api.trainingSession(plan),
  );
  const { exercises, done } = $derived(today.answer ?? { exercises: [], done: 0 });
</script>

<section aria-labelledby="today">
  <h2 id="today">Today’s training</h2>
  {#if today.problem}
    <p role="alert">{today.problem}</p>
  {:else if exercises.length}
    <p>
      {describe(exercises)}{done ? ` left. You have done ${done}.` : '.'}
    </p>
    <div>
      <button type="button" class="primary" onclick={() => desk.train()}>
        {done ? 'Go on' : 'Start'}
      </button>
      <button type="button" onclick={() => desk.openSettings('Training')}>Change the plan</button>
    </div>
  {:else if done}
    <p>Done for today. You solved {done} {done === 1 ? 'thing' : 'things'}.</p>
  {:else if today.answer}
    <p>It is built from your openings, your mistakes and puzzles. Add at least one of them.</p>
    <div>
      <button type="button" onclick={() => desk.learn('puzzles')}>Get puzzles</button>
      <button type="button" onclick={() => desk.learn('openings')}>Build a repertoire</button>
      <button type="button" onclick={() => desk.learn('mistakes')}>Find my mistakes</button>
    </div>
  {/if}
</section>

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: 12px;
    max-width: 62ch;
  }

  div {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
</style>
