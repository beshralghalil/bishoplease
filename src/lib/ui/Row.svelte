<script lang="ts">
  import type { Snippet } from 'svelte';
  import TaskBar from './TaskBar.svelte';
  import type { Task } from './tasks.svelte';

  interface Props {
    title: string;
    about?: string;
    /** The download, while it is running. */
    task?: Task;
    /** Buttons, or what state it is in. */
    children: Snippet;
  }

  let { title, about, task, children }: Props = $props();
</script>

<li>
  <div>
    <b>{title}</b>
    {#if about}<p class="muted">{about}</p>{/if}
  </div>
  {#if task}
    <div class="bar"><TaskBar {task} /></div>
  {:else}
    {@render children()}
  {/if}
</li>

<style>
  li {
    display: flex;
    flex-wrap: wrap;
    gap: 8px 12px;
    align-items: center;
    padding: 10px 0;
    border-bottom: 1px solid var(--border);
  }

  div {
    flex: 1 1 18rem;
    min-width: 0;
  }

  p {
    font-size: 0.875rem;
  }

  /* It is installed, or in use. */
  li :global(.on) {
    color: var(--accent);
  }

  .bar {
    flex: 0 1 260px;
  }
</style>
