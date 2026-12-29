<script lang="ts" generics="Id extends string">
  import { isRightToLeft } from '../language/language.svelte';
  import Icon, { type IconName } from './Icon.svelte';

  interface Props {
    label: string;
    /** An icon only shows on a phone, above the name. */
    tabs: { id: Id; label: string; icon?: IconName }[];
    /** The id of the element that shows the chosen tab. */
    controls: string;
    value: Id;
    /** Smaller, and only as wide as the names. */
    isCompact?: boolean;
    /** The tooltip of every tab. */
    hint?: string;
    ongrab?: (event: PointerEvent, id: Id) => void;
    /** Comes first. Prevent the default to keep the event from the tabs. */
    onkey?: (event: KeyboardEvent, id: Id) => void;
  }

  let {
    label,
    tabs,
    controls,
    value = $bindable(),
    isCompact,
    hint,
    ongrab,
    onkey,
  }: Props = $props();

  /** A long row scrolls sideways on a phone. */
  $effect(() => {
    document
      .getElementById(`tab-${value}`)
      ?.scrollIntoView({ block: 'nearest', inline: 'nearest' });
  });

  function change(event: KeyboardEvent) {
    onkey?.(event, value);
    if (event.defaultPrevented) return;
    const right = isRightToLeft() ? -1 : 1;
    const step = { ArrowLeft: -right, ArrowRight: right }[event.key];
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
<div
  class={{ compact: isCompact }}
  role="tablist"
  tabindex="-1"
  aria-label={label}
  onkeydown={change}
>
  {#each tabs as { id, label, icon } (id)}
    <button
      type="button"
      role="tab"
      id="tab-{id}"
      aria-selected={value === id}
      aria-controls={controls}
      tabindex={value === id ? 0 : -1}
      title={hint}
      onpointerdown={ongrab && ((event) => ongrab(event, id))}
      onclick={(event) => {
        value = id;
        // After a click, the arrow keys go back to what they do elsewhere.
        if (event.detail) event.currentTarget.blur();
      }}
    >
      {#if icon}<span class="on-phone"><Icon name={icon} /></span>{/if}{label}
    </button>
  {/each}
</div>

<style>
  [role='tablist'] {
    display: flex;
    flex: none;
    padding: 0 8px;
    overflow-x: auto;
    scrollbar-width: none;
    border-bottom: 1px solid var(--border);
  }

  [role='tab'] {
    flex: 1 0 auto;
    padding: 9px 10px 7px;
    white-space: nowrap;
    color: var(--muted);
    background: none;
    border: 0;
    border-bottom: 3px solid transparent;
    border-radius: 0;
  }

  .compact [role='tab'] {
    flex: none;
    padding: 5px 10px 3px;
    font-size: 0.875rem;
    border-bottom-width: 2px;
  }

  [role='tab'][aria-selected='true'] {
    font-weight: 650;
    color: var(--text);
    border-bottom-color: var(--accent);
  }

  .compact [role='tab']:only-child {
    border-bottom-color: transparent;
  }

  @media (max-width: 720px) {
    .compact {
      padding: 0 2px;
    }

    .compact [role='tab'] {
      display: flex;
      flex: 1 0 auto;
      flex-direction: column;
      gap: 2px;
      align-items: center;
      padding: 6px 2px 4px;
      font-size: 0.6875rem;
      line-height: 1.2;
    }

    .compact [aria-selected='true'] {
      color: var(--accent);
    }
  }
</style>
