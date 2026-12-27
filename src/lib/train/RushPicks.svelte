<script lang="ts">
  import * as api from '../api';
  import type { RushMode } from '../api';
  import { getDesk } from '../desk.svelte';
  import { Lookup } from '../ui/lookup.svelte';
  import { RUSHES } from './rush.svelte';

  const desk = getDesk();
  const MODES = Object.keys(RUSHES) as RushMode[];
  const bests = new Lookup(() => true, api.rushBests);
  const bestOf = (mode: RushMode) => bests.answer?.find((best) => best.mode === mode)?.score;
</script>

<section aria-labelledby="rush">
  <h2 id="rush">Puzzle rush</h2>
  <p>Solve as many as you can. They start easy and get harder.</p>
  <ul>
    {#each MODES as mode (mode)}
      <li>
        <button type="button" onclick={() => desk.rush(mode)}>
          <b>{RUSHES[mode].name}</b>
          <small class="muted">{RUSHES[mode].about}</small>
          <small class="numbers">{bestOf(mode) ? `Best: ${bestOf(mode)}` : 'No score yet'}</small>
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
    text-align: left;
  }
</style>
