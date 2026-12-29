<script lang="ts">
  import * as api from '../api';
  import type { Analysis } from '../engine/analysis.svelte';
  import { locale, t } from '../language/language.svelte';
  import type { Study } from '../study.svelte';
  import { notices } from '../ui/notices.svelte';
  import { tasks } from '../ui/tasks.svelte';
  import { link } from './link.svelte';
  import Scanner from './Scanner.svelte';

  let { analysis, study }: { analysis: Analysis; study: Study } = $props();

  const id = $props.id();
  const WHEN = new Intl.DateTimeFormat(locale(), { dateStyle: 'medium', timeStyle: 'short' });
  let code = $state('');
  let address = $state('');
  let isBorrowing = $state(false);
  let isScanning = $state(false);
  const isBusy = $derived(tasks.of('sync') !== undefined);
  const isBorrowed = $derived(analysis.active?.id === 'computer');

  void link.refresh();

  async function connect() {
    if (await link.sync(study, () => api.connectComputer(code, address.trim()))) {
      notices.tell(t('Your computer is connected.'));
    }
  }

  async function sync() {
    if (await link.sync(study)) notices.tell(t('Your phone and your computer are the same now.'));
  }

  /** Errors are shown. Afterwards the engine starts again, whichever it is now. */
  async function change(action: () => Promise<void>) {
    isBorrowing = true;
    await notices.attempt(action);
    await analysis.start();
    await link.refresh();
    isBorrowing = false;
  }
</script>

{#if link.state?.computer}
  <p>
    {t(
      'Your phone syncs with your computer when both are in the same network and phones can connect there.',
    )}
    {#if link.state.synced}
      {t('Last time: {time}.', { time: WHEN.format(link.state.synced * 1000) })}
    {/if}
  </p>
  <div class="row">
    <button type="button" class="primary" disabled={isBusy} onclick={sync}>
      {isBusy ? t('Syncing…') : t('Sync now')}
    </button>
    {#if isBorrowed}
      <span class="muted">{t('You are using the engine of your computer.')}</span>
    {:else}
      <button type="button" disabled={isBorrowing} onclick={() => change(api.useComputerEngine)}>
        {isBorrowing ? t('Connecting…') : t('Use the engine of your computer')}
      </button>
    {/if}
  </div>
  <button type="button" disabled={isBusy} onclick={() => change(api.forgetComputer)}>
    {t('Disconnect this computer')}
  </button>
{:else if link.state}
  <p>
    {t(
      'The same games, accounts, reviews and training on both. Encrypted, and only in your network. On your computer, open Settings, then Phone, and press Start.',
    )}
  </p>
  {#if isScanning}
    <Scanner
      onfound={(foundCode, foundAddress) => {
        isScanning = false;
        code = foundCode;
        address = foundAddress;
        void connect();
      }}
      onclose={() => (isScanning = false)}
    />
  {:else}
    <button type="button" class="primary" disabled={isBusy} onclick={() => (isScanning = true)}>
      {isBusy ? t('Connecting…') : t('Scan QR code')}
    </button>
  {/if}
  <form
    onsubmit={(event) => {
      event.preventDefault();
      void connect();
    }}
  >
    <label for="{id}-code">{t('Code')}</label>
    <input
      id="{id}-code"
      type="text"
      required
      autocapitalize="characters"
      autocomplete="off"
      spellcheck="false"
      placeholder="ABCD-EFGH-JKLM-NPQR"
      bind:value={code}
    />
    <label for="{id}-address">{t('Address, only if your computer is not found')}</label>
    <input
      id="{id}-address"
      type="text"
      autocapitalize="off"
      autocomplete="off"
      spellcheck="false"
      placeholder="192.168.1.20:17877"
      bind:value={address}
    />
    <button disabled={isBusy}>{isBusy ? t('Connecting…') : t('Connect')}</button>
  </form>
{/if}

<style>
  p {
    max-width: 60ch;
    margin-bottom: 12px;
  }

  form {
    display: grid;
    justify-items: start;
    max-width: 22rem;
    margin-block: 16px;
  }

  input {
    width: 100%;
    margin: 2px 0 12px;
  }

  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
    align-items: center;
    margin-bottom: 24px;
  }
</style>
