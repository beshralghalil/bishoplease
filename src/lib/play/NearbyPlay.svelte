<script lang="ts">
  import type { Snippet } from 'svelte';
  import { getDesk } from '../desk.svelte';
  import { t } from '../language/language.svelte';
  import { showName } from '../games/found';
  import { writeLink } from '../link/qr';
  import QrCode from '../link/QrCode.svelte';
  import Scanner from '../link/Scanner.svelte';
  import { isPhone } from '../ui/device';
  import Icon from '../ui/Icon.svelte';

  /** `children`: what the player who creates the game can choose. */
  let { onstart, children }: { onstart: () => void; children: Snippet } = $props();

  const { nearby, game } = getDesk();
  const id = $props.id();
  let code = $state('');
  let address = $state('');
  let isScanning = $state(false);

  function connect(event: SubmitEvent) {
    event.preventDefault();
    const typed = code.replace(/[\s-]/g, '').toUpperCase();
    const found = nearby.games.find((game) => game.code.replace('-', '') === typed);
    void nearby.join(code, address.trim() || found?.address || '');
  }

  $effect(() => {
    if (!nearby.role) return nearby.look();
  });

  // Nobody can come in while you do something else. While Svelte cleans up, it still shows the
  // values from before, so this looks a moment later.
  $effect(
    () => () =>
      queueMicrotask(() => {
        if (!nearby.isConnected && !game.isCutOff) nearby.leave();
      }),
  );
</script>

{#snippet status(text: string, about?: string)}
  <div class="card" role="status">
    {#if nearby.isConnected}<Icon name="done" />{:else}<i class="signal"></i>{/if}
    <div>
      <b>{text}</b>
      {#if about}<p class="muted">{about}</p>{/if}
    </div>
  </div>
{/snippet}

{#if nearby.role === 'guest'}
  {@render status(t('Connected'), t('The other player starts the game.'))}
  <button type="button" onclick={() => nearby.leave()}>{t('Cancel')}</button>
{:else if nearby.role}
  {const { code, addresses } = $derived(nearby.invitation ?? { code: '', addresses: undefined })}
  {#if nearby.isConnected}
    {@render status(
      t('{opponent} is here.', { opponent: showName(nearby.guest || 'Your opponent') }),
    )}
  {:else}
    {@render status(
      t('Waiting for a player…'),
      t('On the other device, open Play, then Nearby, and choose “{name}”.', {
        name: nearby.name || code,
      }),
    )}
    {#if addresses?.length === 0}
      <p role="alert">
        {t('This device is in no network. Use the same Wi-Fi, or the hotspot of a phone.')}
      </p>
    {/if}
  {/if}
  {@render children()}
  <div class="row">
    <button type="button" class="primary" disabled={!nearby.isConnected} onclick={onstart}>
      {t('Start game')}
    </button>
    <button type="button" onclick={() => nearby.leave()}>{t('Cancel')}</button>
  </div>
  {#if !nearby.isConnected && addresses?.length}
    <details>
      <summary>{t('Connect manually')}</summary>
      <div class="manual">
        <QrCode
          text={writeLink(code, addresses.join(','), 'game')}
          label={t('QR code for the other device')}
        />
        <p class="code"><b dir="ltr">{code}</b></p>
        <p class="muted numbers">{t('Address: {address}', { address: addresses.join(', ') })}</p>
      </div>
    </details>
  {/if}
{:else}
  <h3>{t('Games nearby')}</h3>
  {#each nearby.games as game (game.code)}
    <button
      type="button"
      class="card"
      disabled={nearby.isJoining}
      onclick={() => nearby.join(game.code, game.address)}
    >
      <Icon name="person" />
      <b><bdi>{game.name || game.code}</bdi></b>
      <span class="join">{nearby.isJoining ? t('Joining…') : t('Join')}</span>
    </button>
  {:else}
    {@render status(t('Searching…'), t('Use the same Wi-Fi on both devices.'))}
  {/each}
  <button type="button" class="primary" disabled={nearby.isJoining} onclick={nearby.invite}>
    {t('Create a game')}
  </button>
  <details>
    <summary>{t('Connect manually')}</summary>
    <div class="manual">
      {#if isScanning}
        <Scanner
          what="game"
          onfound={(code, address) => {
            isScanning = false;
            void nearby.join(code, address);
          }}
          onclose={() => (isScanning = false)}
        />
      {:else if isPhone}
        <button type="button" disabled={nearby.isJoining} onclick={() => (isScanning = true)}>
          {t('Scan QR code')}
        </button>
      {/if}
      <form onsubmit={connect}>
        <label for="{id}-code">{t('Code')}</label>
        <input
          id="{id}-code"
          type="text"
          required
          autocapitalize="characters"
          autocomplete="off"
          spellcheck="false"
          placeholder="ABC-DEF"
          bind:value={code}
        />
        <label for="{id}-address">{t('Address, only if the game is not found')}</label>
        <input
          id="{id}-address"
          type="text"
          autocapitalize="off"
          autocomplete="off"
          spellcheck="false"
          placeholder="192.168.1.20"
          bind:value={address}
        />
        <button disabled={nearby.isJoining}>{nearby.isJoining ? t('Joining…') : t('Join')}</button>
      </form>
    </div>
  </details>
{/if}

<style>
  h3 {
    font-size: 1rem;
  }

  button:not(.card) {
    justify-self: start;
  }

  /* A game is as high as the search, so nothing moves when the first one is found. */
  .card {
    display: flex;
    gap: 14px;
    align-items: center;
    width: 100%;
    min-height: 68px;
    padding: 10px 14px;
    text-align: start;
    background: var(--background);
    border: 1px solid var(--border);
    border-radius: 10px;
  }

  .card :global(svg) {
    flex: none;
    color: var(--accent);
  }

  .card > b {
    flex: 1;
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .card p {
    font-size: 0.875rem;
    font-weight: normal;
  }

  .join {
    font-weight: 600;
    color: var(--accent);
  }

  .signal {
    flex: none;
    width: 10px;
    height: 10px;
    margin: 5px;
    background: var(--accent);
    border-radius: 50%;
    animation: signal 1.6s ease-out infinite;
  }

  @keyframes signal {
    from {
      box-shadow: 0 0 0 0 var(--accent);
    }

    to {
      box-shadow: 0 0 0 12px transparent;
    }
  }

  summary {
    width: fit-content;
    padding-block: 6px;
    cursor: pointer;
  }

  .manual {
    display: grid;
    gap: 12px;
    padding-top: 8px;
  }

  form {
    display: grid;
    justify-items: start;
    max-width: 22rem;
  }

  input {
    width: 100%;
    margin: 2px 0 12px;
  }

  .code {
    font-size: 2rem;
    letter-spacing: 0.06em;
    user-select: all;
  }

  .row {
    display: flex;
    gap: 10px;
  }

  @media (max-width: 720px) {
    .primary {
      flex: 1;
      width: 100%;
    }
  }
</style>
