<script lang="ts">
  import { getDesk } from '../desk.svelte';
  import { collection } from '../games/collection.svelte';
  import { t } from '../language/language.svelte';

  const desk = getDesk();
</script>

<section aria-labelledby="master">
  <h2 id="master">{t('Guess the master’s move')}</h2>
  <p>{t('Find the winner’s moves in a real game.')}</p>
  <div class="row">
    {#if collection.databases.length}
      <button type="button" onclick={() => desk.guessMaster()}>{t('Start a random game')}</button>
    {:else}
      <button type="button" onclick={() => desk.download('databases')}>
        {t('Get a database of master games')}
      </button>
    {/if}
  </div>
</section>
