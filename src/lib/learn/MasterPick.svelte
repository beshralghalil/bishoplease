<script lang="ts">
  import { getDesk } from '../desk.svelte';
  import { collection } from '../games/collection.svelte';

  const desk = getDesk();
</script>

<section aria-labelledby="master">
  <h2 id="master">Guess the master’s move</h2>
  <p>
    Play the winner’s side of a real game and find each move. The engine tells you when another move
    was just as good.
  </p>
  <div class="row">
    {#if collection.databases.length}
      <button type="button" onclick={() => desk.guessMaster()}>Start a random game</button>
    {:else}
      <button type="button" onclick={() => desk.download('databases')}>
        Get a database of master games
      </button>
    {/if}
  </div>
</section>
