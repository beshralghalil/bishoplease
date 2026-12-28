<script lang="ts">
  import * as api from '../api';
  import { getDesk } from '../desk.svelte';
  import Icon from '../ui/Icon.svelte';
  import { Lookup } from '../ui/lookup.svelte';
  import { collection } from './collection.svelte';
  import GameList from './GameList.svelte';
  import { matchesGame } from './found';

  const desk = getDesk();
  const menu = $props.id();
  const TYPING_PAUSE = 150;
  const SHOWN = 30;

  let isOpen = $state(false);
  let text = $state('');
  let place = $state({ left: 0, top: 0 });
  let button: HTMLButtonElement;
  let popover: HTMLElement;

  const own = new Lookup(
    () => {
      void collection.version;
      return isOpen && collection.own.length ? text : undefined;
    },
    (text) => api.searchGames({ scope: 'accounts', text }),
    TYPING_PAUSE,
  );
  const saved = new Lookup(() => isOpen || undefined, api.listGames);
  const games = $derived(own.answer?.games.slice(0, SHOWN) ?? []);
  const files = $derived(
    (saved.answer ?? []).filter((game) => matchesGame(game, text)).slice(0, SHOWN),
  );
  const total = $derived(own.answer?.total ?? 0);

  function ontoggle({ newState }: ToggleEvent) {
    isOpen = newState === 'open';
    if (!isOpen) return;
    text = '';
    const { left, bottom } = button.getBoundingClientRect();
    place = { left, top: bottom + 6 };
  }

  function choose(open: () => unknown) {
    popover.hidePopover();
    void open();
  }

  function onkeydown(event: KeyboardEvent) {
    // They would step through the game behind it.
    event.stopPropagation();
    const step = { ArrowDown: 1, ArrowUp: -1 }[event.key];
    if (!step) return;
    event.preventDefault();
    const stops = [...popover.querySelectorAll<HTMLElement>('input, li > button')];
    const at = stops.indexOf(document.activeElement as HTMLElement);
    stops[Math.min(stops.length - 1, Math.max(0, at + step))]?.focus();
  }

  const focus = (input: HTMLInputElement) => input.focus();
</script>

<button type="button" class="open" popovertarget={menu} bind:this={button}>
  <span class="on-phone"><Icon name="open" /></span><span class="words">Choose a game</span><Icon
    name="down"
  />
</button>
<div
  id={menu}
  class="sheet"
  popover
  role="dialog"
  aria-label="Choose a game"
  tabindex="-1"
  style:left="{place.left}px"
  style:top="{place.top}px"
  bind:this={popover}
  {ontoggle}
  {onkeydown}
>
  {#if isOpen}
    <input
      type="search"
      aria-label="Search your games"
      placeholder="Player, opening, event or date"
      bind:value={text}
      {@attach focus}
    />
    <div class="results" aria-busy={own.isBusy}>
      {#if own.problem}<p role="alert">{own.problem}</p>{/if}
      {#if games.length}
        <h3>Your games</h3>
        <GameList {games} onopen={({ id }) => choose(() => desk.openFound(id))} />
        {#if total > SHOWN}
          <p class="muted">
            The newest {SHOWN} of {total.toLocaleString()}. Type to find older ones.
          </p>
        {/if}
      {/if}
      {#if files.length}
        <h3>Saved games</h3>
        <ul>
          {#each files as { name, result } (name)}
            <li>
              <button type="button" onclick={() => choose(() => desk.openSaved(name))}>
                <span>{name}</span><span class="muted">{result === '*' ? '' : result}</span>
              </button>
            </li>
          {/each}
        </ul>
      {/if}
      {#if !games.length && !files.length && !own.isBusy && saved.answer}
        <p class="muted">{text ? 'No game matches.' : 'No games yet.'}</p>
      {/if}
    </div>
    <footer>
      <button type="button" class="link" onclick={() => choose(() => desk.go('games'))}>
        All games and databases
      </button>
      {#if !collection.own.length}
        <button type="button" class="link" onclick={() => choose(() => desk.go('accounts'))}>
          Link an account
        </button>
      {/if}
    </footer>
  {/if}
</div>

<style>
  .open {
    display: flex;
    gap: 6px;
    align-items: center;
    white-space: nowrap;
  }

  [popover] {
    flex-direction: column;
    width: min(600px, calc(100vw - 32px));
    max-height: min(560px, calc(100dvh - 90px));
    margin: 0;
    padding: 0;
    overflow: hidden;
    color: var(--text);
    background: var(--raised);
    border: 1px solid var(--border);
    border-radius: 10px;
    box-shadow: var(--shadow);
  }

  [popover]:popover-open {
    display: flex;
  }

  input {
    margin: 10px;
  }

  .results {
    flex: 1;
    min-height: 0;
    padding: 0 10px;
    overflow-y: auto;
  }

  h3 {
    padding: 8px 10px 4px;
    font-size: 0.875rem;
    color: var(--muted);
  }

  p {
    padding: 8px 10px;
    font-size: 0.875rem;
  }

  li button {
    display: flex;
    gap: 12px;
    justify-content: space-between;
    width: 100%;
    padding: 7px 10px;
    text-align: left;
    background: none;
    border-color: transparent;
  }

  li button:hover {
    background: var(--accent-soft);
  }

  footer {
    display: flex;
    gap: 20px;
    padding: 10px 20px;
    border-top: 1px solid var(--border);
  }
</style>
