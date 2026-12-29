<script lang="ts">
  import { t } from '../language/language.svelte';
  import TaskBar from '../ui/TaskBar.svelte';
  import { people } from './people.svelte';
</script>

{#if !people.isInstalled}
  <div>
    <p>{t('Plays like people of any rating, and knows what they would find.')}</p>
    {#if people.task}
      <TaskBar task={people.task} />
    {:else}
      <button type="button" onclick={() => people.install()}>
        {t('Get the model of people (21 MB)')}
      </button>
    {/if}
    <p class="muted">
      {t('Maia-3 by the University of Toronto, AGPL-3.0. Works offline after that.')}
    </p>
  </div>
{/if}

<style>
  div {
    display: flex;
    flex-direction: column;
    gap: 8px;
    align-items: start;
  }

  .muted {
    font-size: 0.8125rem;
  }
</style>
