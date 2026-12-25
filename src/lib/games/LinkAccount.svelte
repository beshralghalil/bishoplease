<script lang="ts">
  import { collection, SITES } from './collection.svelte';

  let site = $state<keyof typeof SITES>('lichess');
  let name = $state('');
  let isBusy = $state(false);

  async function link(event: SubmitEvent) {
    event.preventDefault();
    isBusy = true;
    if (await collection.link(site, name.trim())) name = '';
    isBusy = false;
  }
</script>

<form onsubmit={link}>
  <select aria-label="Site" bind:value={site}>
    {#each Object.entries(SITES) as [id, title] (id)}<option value={id}>{title}</option>{/each}
  </select>
  <input
    type="text"
    aria-label="Username"
    placeholder="Your username"
    autocomplete="off"
    spellcheck="false"
    maxlength="40"
    bind:value={name}
  />
  <button type="submit" class="primary" disabled={isBusy || !name.trim()}>
    {isBusy ? 'Linking…' : 'Link'}
  </button>
</form>

<style>
  form {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  input {
    flex: 1 1 9rem;
    min-width: 0;
  }
</style>
