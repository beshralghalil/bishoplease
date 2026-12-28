<script lang="ts">
  import * as api from '../api';
  import { t } from '../language/language.svelte';
  import { notices } from '../ui/notices.svelte';
  import { link } from './link.svelte';

  const code = $derived(link.state?.code);
  const address = $derived(link.state?.address);

  async function allow(isOn: boolean) {
    await notices.attempt(() => api.allowPhones(isOn));
    await link.refresh();
  }

  void link.refresh();
</script>

<p>
  {t(
    'The same games, accounts, reviews and training on both. Encrypted, and only in your network.',
  )}
</p>
{#if code}
  <p>{t('On your phone, open Settings, then Computer, and type this code.')}</p>
  <p dir="ltr" class="code"><b>{code}</b></p>
  {#if address}<p class="muted">
      {t('The address of this computer is {address}.', { address })}
    </p>{/if}
  <p class="muted">
    {t(
      'If your phone finds nothing, the firewall of this computer has to let port 17877 in. Whoever knows the code can read and change your games, so keep it to yourself.',
    )}
  </p>
  <button type="button" onclick={() => allow(false)}>{t('Disconnect all phones')}</button>
{:else if link.state}
  <button type="button" class="primary" onclick={() => allow(true)}>{t('Connect a phone')}</button>
{/if}

<style>
  p {
    max-width: 60ch;
    margin-bottom: 12px;
  }

  .code {
    font-size: 1.5rem;
    letter-spacing: 0.04em;
    user-select: all;
  }
</style>
