<script lang="ts">
  import type { Snippet } from 'svelte';
  import IconButton from '../ui/IconButton.svelte';

  interface Props {
    id: string;
    label: string;
    help?: string;
    /** Offers a way back to the default. */
    onreset?: () => void;
    children: Snippet;
  }

  let { id, label, help, onreset, children }: Props = $props();
</script>

<div class="field">
  <div>
    <label for={id}>{label}</label>
    {#if help}<p class="muted" id="{id}-help">{help}</p>{/if}
  </div>
  <div class="control">
    {#if onreset}
      <IconButton icon="undo" label="Reset {label}" onclick={onreset} />
    {/if}
    {@render children()}
  </div>
</div>

<style>
  .field {
    display: flex;
    gap: 16px;
    align-items: center;
    justify-content: space-between;
    min-height: 44px;
    padding-block: 4px;
  }

  .field + :global(.field) {
    border-top: 1px solid var(--border);
  }

  p {
    font-size: 0.8125rem;
  }

  .control {
    display: flex;
    flex: none;
    gap: 6px;
    align-items: center;
  }
</style>
