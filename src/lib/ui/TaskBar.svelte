<script lang="ts">
  import { t } from '../language/language.svelte';
  import { tasks, type Task } from './tasks.svelte';

  /** `isTitled`: nothing next to it says what it is. */
  let { task, isTitled = false }: { task: Task; isTitled?: boolean } = $props();
</script>

<div class="task">
  {#if isTitled}<b>{task.title}</b>{/if}
  <progress value={task.done} aria-label={task.title}></progress>
  <span class="muted numbers">
    {#if task.isStopping}
      {t('Stopping…')}
    {:else}
      {[task.done === undefined ? '' : `${Math.floor(task.done * 100)}%`, task.detail]
        .filter(Boolean)
        .join(', ') || t('Starting…')}
    {/if}
  </span>
  <button
    type="button"
    aria-label={t('Cancel: {title}', { title: task.title })}
    disabled={task.isStopping}
    onclick={() => tasks.stop(task.id)}
  >
    {t('Cancel')}
  </button>
</div>

<style>
  .task {
    display: grid;
    grid-template-columns: 1fr auto auto;
    gap: 4px 10px;
    align-items: center;
    width: 100%;
  }

  b {
    grid-column: 1 / -1;
  }

  span {
    min-width: 3rem;
    font-size: 0.875rem;
    text-align: end;
    white-space: nowrap;
  }

  button {
    padding: 2px 10px;
    font-size: 0.875rem;
  }

  progress {
    width: 100%;
    min-width: 60px;
  }
</style>
