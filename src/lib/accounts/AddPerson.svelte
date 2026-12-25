<script lang="ts">
  import type { Source } from '../api';
  import { collection } from '../games/collection.svelte';

  let { ondone }: { ondone?: () => void } = $props();

  const id = $props.id();
  let name = $state('');
  let lichess = $state('');
  let chessCom = $state('');
  let isBusy = $state(false);

  const accounts = $derived(
    Object.entries({ lichess, chessCom })
      .map(([kind, name]) => [kind as Source['kind'], name.trim()] satisfies [string, string])
      .filter(([, name]) => name),
  );

  async function add(event: SubmitEvent) {
    event.preventDefault();
    isBusy = true;
    if (await collection.add(name.trim() || accounts[0]![1], accounts)) {
      name = lichess = chessCom = '';
      ondone?.();
    }
    isBusy = false;
  }
</script>

<form onsubmit={add}>
  <label for="{id}-name">Name</label>
  <input id="{id}-name" type="text" maxlength="60" autocomplete="off" bind:value={name} />
  <label for="{id}-lichess">Lichess username</label>
  <input
    id="{id}-lichess"
    type="text"
    maxlength="40"
    autocomplete="off"
    spellcheck="false"
    bind:value={lichess}
  />
  <label for="{id}-chesscom">Chess.com username</label>
  <input
    id="{id}-chesscom"
    type="text"
    maxlength="40"
    autocomplete="off"
    spellcheck="false"
    bind:value={chessCom}
  />
  <p class="muted">One of the two is enough. No password, because games are public.</p>
  <div>
    <button type="submit" class="primary" disabled={isBusy || !accounts.length}>
      {isBusy ? 'Linking…' : 'Link accounts'}
    </button>
    {#if ondone && collection.people.length}
      <button type="button" onclick={ondone}>Cancel</button>
    {/if}
  </div>
</form>

<style>
  form {
    display: grid;
    grid-template-columns: auto minmax(0, 18rem);
    gap: 10px 16px;
    align-items: center;
    justify-content: start;
  }

  p,
  div {
    grid-column: 2;
  }

  p {
    font-size: 0.875rem;
  }

  div {
    display: flex;
    gap: 8px;
  }

  @media (max-width: 480px) {
    form {
      grid-template-columns: 1fr;
    }

    p,
    div {
      grid-column: 1;
    }
  }
</style>
