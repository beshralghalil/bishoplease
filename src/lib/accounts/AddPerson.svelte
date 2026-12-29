<script lang="ts">
  import type { Source } from '../api';
  import { collection } from '../games/collection.svelte';
  import { t } from '../language/language.svelte';

  interface Props {
    /** Somebody to prepare against. The statistics stay about you. */
    isRival?: boolean;
    ondone?: () => void;
  }

  let { isRival = false, ondone }: Props = $props();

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
    if (await collection.add(name.trim() || accounts[0]![1], accounts, isRival)) {
      name = lichess = chessCom = '';
      ondone?.();
    }
    isBusy = false;
  }
</script>

<form onsubmit={add}>
  <label for="{id}-name">{t('Name')}</label>
  <input id="{id}-name" type="text" maxlength="60" autocomplete="off" bind:value={name} />
  <label for="{id}-lichess">{t('Lichess username')}</label>
  <input
    id="{id}-lichess"
    type="text"
    maxlength="40"
    autocomplete="off"
    spellcheck="false"
    bind:value={lichess}
  />
  <label for="{id}-chesscom">{t('Chess.com username')}</label>
  <input
    id="{id}-chesscom"
    type="text"
    maxlength="40"
    autocomplete="off"
    spellcheck="false"
    bind:value={chessCom}
  />

  <div>
    <button type="submit" class="primary" disabled={isBusy || !accounts.length}>
      {isBusy ? t('Linking…') : t('Link accounts')}
    </button>
    {#if ondone && collection.people.length > (isRival ? 1 : 0)}
      <button type="button" onclick={ondone}>{t('Cancel')}</button>
    {/if}
  </div>
</form>

<style>
  form {
    display: grid;
    max-width: 22rem;
  }

  input {
    margin: 2px 0 10px;
  }

  div {
    display: flex;
    gap: 8px;
  }
</style>
