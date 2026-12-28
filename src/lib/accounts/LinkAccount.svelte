<script lang="ts">
  import { collection, SITES } from '../games/collection.svelte';
  import { t } from '../language/language.svelte';

  let { person, ondone }: { person: number; ondone: () => void } = $props();

  let site = $state<keyof typeof SITES>('lichess');
  let name = $state('');
  let isBusy = $state(false);

  async function link(event: SubmitEvent) {
    event.preventDefault();
    isBusy = true;
    if (await collection.link(person, site, name.trim())) ondone();
    isBusy = false;
  }

  const focus = (input: HTMLInputElement) => input.focus();
</script>

<form onsubmit={link}>
  <select aria-label={t('Site')} bind:value={site}>
    {#each Object.entries(SITES) as [id, title] (id)}<option value={id}>{title}</option>{/each}
  </select>
  <input
    type="text"
    aria-label={t('Username')}
    placeholder={t('Username')}
    autocomplete="off"
    spellcheck="false"
    maxlength="40"
    bind:value={name}
    onkeydown={(event) => event.key === 'Escape' && ondone()}
    {@attach focus}
  />
  <button type="submit" class="primary" disabled={isBusy || !name.trim()}>
    {isBusy ? t('Linking…') : t('Link')}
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
