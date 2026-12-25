<script lang="ts" generics="Id extends string">
  interface Props {
    label: string;
    tabs: { id: Id; label: string }[];
    /** The id of the element that shows the chosen tab. */
    controls: string;
    value: Id;
  }

  let { label, tabs, controls, value = $bindable() }: Props = $props();

  function change(event: KeyboardEvent) {
    const step = { ArrowLeft: -1, ArrowRight: 1 }[event.key];
    if (!step) return;
    event.preventDefault();
    event.stopPropagation();
    const index = tabs.findIndex(({ id }) => id === value);
    const next = tabs[(index + step + tabs.length) % tabs.length]!.id;
    value = next;
    document.getElementById(`tab-${next}`)?.focus();
  }
</script>

<!-- The arrow keys belong to the whole row of tabs. -->
<div role="tablist" tabindex="-1" aria-label={label} onkeydown={change}>
  {#each tabs as { id, label } (id)}
    <button
      type="button"
      role="tab"
      id="tab-{id}"
      aria-selected={value === id}
      aria-controls={controls}
      tabindex={value === id ? 0 : -1}
      onclick={() => (value = id)}
    >
      {label}
    </button>
  {/each}
</div>

<style>
  [role='tablist'] {
    display: flex;
    flex: none;
    padding: 0 8px;
    border-bottom: 1px solid var(--border);
  }

  [role='tab'] {
    flex: 1;
    padding: 9px 4px 7px;
    color: var(--muted);
    background: none;
    border: 0;
    border-bottom: 3px solid transparent;
    border-radius: 0;
  }

  [role='tab'][aria-selected='true'] {
    font-weight: 650;
    color: var(--text);
    border-bottom-color: var(--accent);
  }
</style>
