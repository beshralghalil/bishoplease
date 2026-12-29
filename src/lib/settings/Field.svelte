<script lang="ts">
  import { t } from '../language/language.svelte';
  import type { Snippet } from 'svelte';
  import Badge from '../review/Badge.svelte';
  import type { Label } from '../review/judge';
  import IconButton from '../ui/IconButton.svelte';

  interface Props {
    id: string;
    label: string;
    help?: string;
    /** Drawn before the name. */
    badge?: Label;
    /** Offers a way back to the default. */
    onreset?: () => void;
    /** The control goes below, and names itself after `{id}-label`. */
    stacked?: boolean;
    children: Snippet;
  }

  let { id, label, help, badge, onreset, stacked = false, children }: Props = $props();
</script>

<div class={['field', { stacked }]}>
  <div>
    {#if stacked}
      <span id="{id}-label">{label}</span>
    {:else}
      <label for={id}>
        {#if badge}<Badge label={badge} isSilent />{/if}{label}
      </label>
    {/if}
    {#if help}<p class="muted" id="{id}-help">{help}</p>{/if}
  </div>
  <div class="control">
    {#if onreset}
      <IconButton icon="undo" label={t('Reset {label}', { label })} onclick={onreset} />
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

  .stacked {
    flex-wrap: wrap;
    row-gap: 8px;
    padding-block: 10px;
  }

  label:has(:global(svg)) {
    display: flex;
    gap: 8px;
    align-items: center;
  }

  .field + :global(.field) {
    border-top: 1px solid var(--border);
  }

  p {
    overflow-wrap: anywhere;
    font-size: 0.8125rem;
  }

  .control {
    display: flex;
    flex: none;
    gap: 6px;
    align-items: center;
  }
  .stacked .control {
    display: contents;
  }
</style>
