<script lang="ts">
  import * as api from '../api';
  import Field from '../settings/Field.svelte';
  import IconButton from '../ui/IconButton.svelte';
  import { notices } from '../ui/notices.svelte';
  import { link } from './link.svelte';
  import { drawQr, writeLink } from './qr';

  const code = $derived(link.state?.code);
  const addresses = $derived(link.state?.addresses ?? []);
  const qr = $derived(
    link.isQrShown && code && addresses[0] ? drawQr(writeLink(code, addresses[0])) : undefined,
  );

  const copy = (text: string) =>
    notices.attempt(async () => {
      await api.copyText(text);
      notices.tell('Copied.');
    });

  void link.refresh();
  // Whoever sees it can connect.
  $effect(() => () => void (link.isQrShown = false));
</script>

<p>The same games, accounts, reviews and training on both. Encrypted, and only in your network.</p>
{#if link.state}
  <div class="row">
    {#if link.state.isListening}
      <button type="button" onclick={() => link.change(api.stopPhones)}>Stop</button>
      <span role="status">Your phone can connect until you stop or close the app.</span>
    {:else}
      <button type="button" class="primary" onclick={() => link.change(api.startPhones)}>
        Start
      </button>
      <span role="status" class="muted">Off. No phone can connect.</span>
    {/if}
  </div>
{/if}
{#if link.state?.isListening && code}
  <p>On your phone, open Settings, then Computer. Scan the QR code there, or type this code.</p>
  {#if qr}
    <svg viewBox="0 0 {qr.size} {qr.size}" role="img" aria-label="QR code for your phone">
      <path d={qr.path} />
    </svg>
  {/if}
  {#if addresses.length}
    <button type="button" onclick={() => (link.isQrShown = !link.isQrShown)}>
      {qr ? 'Hide QR code' : 'Show QR code'}
    </button>
  {/if}
  <p class="code"><b>{code}</b></p>
  {#if addresses.length}
    <ul
      aria-label={addresses.length > 1 ? 'Addresses of this computer' : 'Address of this computer'}
    >
      {#each addresses as address (address)}
        <li>
          <span class="numbers">{address}</span>
          <IconButton icon="copy" label="Copy {address}" onclick={() => copy(address)} />
        </li>
      {/each}
    </ul>
  {:else}
    <p>This computer is in no network.</p>
  {/if}
  <p class="muted">
    If your phone finds nothing, the firewall of this computer has to let port {link.state.port} in. Whoever
    knows the code can read and change your games, so keep it to yourself.
  </p>
{/if}
{#if link.state}
  <Field id="phone-port" label="Port" help="Change it if another program has it.">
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
    Disconnect all phones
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

  /* Cameras want dark on light, whatever the colours of the app. */
  svg {
    display: block;
    width: 220px;
    margin-bottom: 8px;
    background: #fff;
    border-radius: 8px;
    fill: #000;
    shape-rendering: crispEdges;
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
