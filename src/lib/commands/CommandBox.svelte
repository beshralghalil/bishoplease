<script lang="ts">
  import * as api from '../api';
  import type { SavedGame } from '../api';
  import { getDesk } from '../desk.svelte';
  import { DEFINITIONS, matches } from '../settings/definitions';
  import { settings } from '../settings/settings.svelte';
  import { showKey, SHORTCUTS, type Command } from '../settings/shortcuts';
  import { isPhone } from '../ui/device';
  import Dialog from '../ui/Dialog.svelte';
  import { notices } from '../ui/notices.svelte';
  import type { Commands } from './commands';

  interface Props {
    commands: Commands;
    isAvailable: (command: Command) => boolean;
    onclose: () => void;
  }

  let { commands, isAvailable, onclose }: Props = $props();

  interface Item {
    id: string;
    label: string;
    hint: string;
    run: () => unknown;
  }

  const desk = getDesk();
  const list = $props.id();
  const MOST = 40;

  let query = $state('');
  /** Goes back to the first result whenever the search changes. */
  let chosen = $derived.by(() => {
    void query;
    return 0;
  });
  let games = $state.raw<SavedGame[]>([]);
  void notices.attempt(api.listGames).then((found) => (games = found ?? []));

  const items = $derived.by((): Item[] => {
    const actions = SHORTCUTS.filter(
      ({ key, label }) => key !== 'keySearch' && isAvailable(key) && matches(query, label),
    ).map(({ key, label }) => ({
      id: key,
      label,
      hint: isPhone ? '' : showKey(settings.values[key]),
      run: commands[key],
    }));
    if (!query.trim()) return actions;
    const saved = games
      .filter(({ name, white, black }) => matches(query, name, white, black))
      .map(({ name }) => ({
        id: `game ${name}`,
        label: name,
        hint: 'Saved game',
        run: () => desk.openSaved(name),
      }));
    const options = DEFINITIONS.filter(
      ({ kind, area, label }) => kind !== 'shortcut' && matches(query, area, label),
    ).map(({ key, area, label }) => ({
      id: key,
      label,
      hint: `${area} setting`,
      run: () => (area === 'Engines' ? desk.go('engines') : desk.openSettings(label)),
    }));
    return [...actions, ...saved, ...options].slice(0, MOST);
  });

  function run(item: Item | undefined) {
    if (!item) return;
    onclose();
    void item.run();
  }

  function onkeydown(event: KeyboardEvent) {
    const step = { ArrowDown: 1, ArrowUp: -1 }[event.key];
    if (event.key === 'Enter') run(items[chosen]);
    else if (step && items.length) chosen = (chosen + step + items.length) % items.length;
    else return;
    event.preventDefault();
  }

  const reveal = (index: number) => (element: HTMLElement) => {
    if (index === chosen) element.scrollIntoView({ block: 'nearest' });
  };
</script>

<Dialog title="Search" width="560px" {onclose}>
  <!-- svelte-ignore a11y_autofocus -->
  <input
    type="search"
    role="combobox"
    aria-label="Search commands, games and settings"
    placeholder="Commands, saved games and settings"
    aria-expanded="true"
    aria-controls={list}
    aria-activedescendant={items.length ? `${list}-${chosen}` : undefined}
    autocomplete="off"
    autofocus
    bind:value={query}
    {onkeydown}
  />
  <ul id={list} role="listbox" aria-label="Results">
    {#each items as item, index (item.id)}
      <!-- The search field handles the keys. -->
      <!-- svelte-ignore a11y_click_events_have_key_events -->
      <li
        id="{list}-{index}"
        role="option"
        aria-selected={index === chosen}
        onclick={() => run(item)}
        {@attach reveal(index)}
      >
        <span class="label">{item.label}</span>
        <span class="muted">{item.hint}</span>
      </li>
    {/each}
  </ul>
  {#if !items.length}<p class="muted">Nothing found.</p>{/if}
</Dialog>

<style>
  input {
    width: 100%;
    padding: 10px 14px;
    font-size: 1.0625rem;
  }

  ul {
    max-height: min(420px, 55dvh);
    overflow-y: auto;
  }

  li {
    display: flex;
    gap: 16px;
    justify-content: space-between;
    padding: 8px 12px;
    cursor: pointer;
    border-radius: 6px;
  }

  li:hover,
  li[aria-selected='true'] {
    background: var(--accent-soft);
  }

  .label {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .muted {
    flex: none;
    font-size: 0.875rem;
  }
</style>
