<script lang="ts">
  import * as api from '../api';
  import MiniBoard from '../board/MiniBoard.svelte';
  import { getDesk } from '../desk.svelte';
  import Icon from '../ui/Icon.svelte';
  import { Lookup } from '../ui/lookup.svelte';
  import { DRILLS, sideOf } from './drills';

  const desk = getDesk();
  const solved = new Lookup(() => true, api.solvedEndgames);
</script>

{#each DRILLS as { group, drills } (group)}
  <section>
    <h2>{group}</h2>
    <ul>
      {#each drills as drill (drill.id)}
        {const isDone = $derived(solved.answer?.includes(drill.id))}
        <li>
          <button type="button" onclick={() => desk.startDrill(drill)}>
            <MiniBoard fen={drill.fen} orientation={sideOf(drill)} />
            <b>{drill.name}</b>
            <small class="muted">
              {drill.goal === 'win' ? 'Win' : 'Hold the draw'}{#if isDone}<span class="done">
                  <Icon name="done" />Solved
                </span>{/if}
            </small>
          </button>
        </li>
      {/each}
    </ul>
  </section>
{/each}

<style>
  ul {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(140px, 1fr));
    gap: 16px;
  }

  button {
    display: grid;
    gap: 2px;
    width: 100%;
    padding: 0;
    text-align: left;
    background: none;
    border: 0;
  }

  button :global(.board) {
    margin-bottom: 6px;
  }

  button:hover b {
    color: var(--accent);
  }

  small,
  .done {
    display: flex;
    gap: 4px 10px;
    align-items: center;
  }

  .done {
    gap: 4px;
    font-weight: 650;
    color: var(--accent);
  }
</style>
