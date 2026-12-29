<script lang="ts">
  import * as api from '../api';
  import { t } from '../language/language.svelte';
  import Field from '../settings/Field.svelte';
  import IconButton from '../ui/IconButton.svelte';
  import { notices } from '../ui/notices.svelte';
  import { link } from './link.svelte';
  import { writeLink } from './qr';
  import QrCode from './QrCode.svelte';

  const code = $derived(link.state?.code);
  const addresses = $derived(link.state?.addresses ?? []);
  const qr = $derived(
    link.isQrShown && code && addresses[0] ? writeLink(code, addresses[0]) : undefined,
  );

  const copy = (text: string) =>
    notices.attempt(async () => {
      await api.copyText(text);
      notices.tell(t('Copied.'));
    });

  void link.refresh();
  // Whoever sees it can connect.
  $effect(() => () => void (link.isQrShown = false));
</script>

<p>
  {t(
    'The same games, accounts, reviews and training on both. Encrypted, and only in your network.',
  )}
</p>
{#if link.state}
  <div class="row">
    {#if link.state.isListening}
      <button type="button" onclick={() => link.change(api.stopPhones)}>{t('Stop')}</button>
      <span role="status">{t('Your phone can connect until you stop or close the app.')}</span>
    {:else}
      <button type="button" class="primary" onclick={() => link.change(api.startPhones)}>
        {t('Start (button)')}
      </button>
      <span role="status" class="muted">{t('Off. No phone can connect.')}</span>
    {/if}
  </div>
{/if}
{#if link.state?.isListening && code}
  <p>
    {t('On your phone, open Settings, then Computer. Scan the QR code there, or type this code.')}
  </p>
  {#if qr}<QrCode text={qr} label={t('QR code for your phone')} />{/if}
  {#if addresses.length}
    <button type="button" onclick={() => (link.isQrShown = !link.isQrShown)}>
      {qr ? t('Hide QR code') : t('Show QR code')}
    </button>
  {/if}
  <p class="code"><b dir="ltr">{code}</b></p>
  {#if addresses.length}
    <ul
      aria-label={addresses.length > 1
        ? t('Addresses of this computer')
        : t('Address of this computer')}
    >
      {#each addresses as address (address)}
        <li>
          <span class="numbers">{address}</span>
          <IconButton
            icon="copy"
            label={t('Copy {address}', { address })}
            onclick={() => copy(address)}
          />
        </li>
      {/each}
    </ul>
  {:else}
    <p>{t('This computer is in no network.')}</p>
  {/if}
  <p class="muted">
    {t(
      'If your phone finds nothing, the firewall of this computer has to let TCP port {port} in. Whoever knows the code can read and change your games, so keep it to yourself.',
      { port: String(link.state.port) },
    )}
  </p>
{/if}
{#if link.state}
  <Field id="phone-port" label={t('Port')} help={t('Change it if another program has it.')}>
    <input
      id="phone-port"
      type="number"
      min="1024"
      max="65535"
      required
      aria-describedby="phone-port-help"
      value={link.state.port}
      onchange={({ currentTarget: input }) => {
        if (input.reportValidity()) void link.change(() => api.setPhonePort(input.valueAsNumber));
      }}
    />
  </Field>
{/if}
{#if code}
  <button type="button" class="forget" onclick={() => link.change(api.forgetPhones)}>
    {t('Disconnect all phones')}
  </button>
{/if}

<style>
  p {
    max-width: 60ch;
    margin-bottom: 12px;
  }

  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
    align-items: center;
    margin-bottom: 16px;
  }

  .code {
    margin-top: 12px;
    font-size: 1.5rem;
    letter-spacing: 0.04em;
    user-select: all;
  }

  ul {
    padding: 0;
    margin: 0 0 12px;
    list-style: none;
  }

  li {
    display: flex;
    gap: 6px;
    align-items: center;
    user-select: text;
  }

  .forget {
    margin-block: 12px;
  }
</style>
