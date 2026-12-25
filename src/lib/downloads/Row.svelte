<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    title: string;
    about?: string;
    /** Percent of a download that is running. */
    progress?: number;
    /** Buttons, or what state it is in. */
    children: Snippet;
  }

  let { title, about, progress, children }: Props = $props();
</script>

<li>
  <div>
    <b>{title}</b>
    {#if about}<p class="muted">{about}</p>{/if}
  </div>
  {#if progress !== undefined}
    <progress max="100" value={progress} aria-label="Downloading {title}"></progress>
    <span class="numbers">{progress}%</span>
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

  progress {
    width: 140px;
    accent-color: var(--accent);
  }
</style>
