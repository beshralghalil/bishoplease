<script lang="ts">
  import type { Snippet } from 'svelte';
  import { getDesk } from '../desk.svelte';
  import { t } from '../language/language.svelte';
  import { showName } from '../games/found';
  import { writeLink } from '../link/qr';
  import QrCode from '../link/QrCode.svelte';
  import Scanner from '../link/Scanner.svelte';
  import { isPhone } from '../ui/device';

  /** `children`: what the host can choose. */
  let { onstart, children }: { onstart: () => void; children: Snippet } = $props();

  const { nearby, game } = getDesk();
  const id = $props.id();
  let code = $state('');
  let address = $state('');
  let isScanning = $state(false);

  $effect(() => {
    if (!nearby.role) return nearby.look();
  });

  // Android ignores what is said to the whole network, unless an app asks for it.
  $effect(() => {
    window.PhoneScreen?.hearNetwork(true);
    return () => window.PhoneScreen?.hearNetwork(false);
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

{#if nearby.isConnected && nearby.role === 'guest'}
  <p>{t('The other player starts the game.')}</p>
{:else if nearby.isConnected}
  <p role="status">
    {t('{opponent} is here.', { opponent: showName(nearby.guest || 'Your opponent') })}
  </p>
  {@render children()}
  <div class="row">
    <button type="button" class="primary" onclick={onstart}>{t('Start game')}</button>
    <button type="button" onclick={() => nearby.leave()}>{t('Cancel')}</button>
  </div>
{:else if nearby.invitation}
  {const { code, addresses } = $derived(nearby.invitation)}
  <p>
    {t(
      'On the other device, open Play, then Nearby, and choose this game. You can also scan the QR code or type the code.',
    )}
  </p>
  {#if addresses[0]}
    <QrCode
      text={writeLink(code, addresses.join(','), 'game')}
      label={t('QR code for the other device')}
    />
  {/if}
  <p class="code"><b dir="ltr">{code}</b></p>
  {#if addresses.length}
    <p class="muted numbers">{t('Address: {address}', { address: addresses.join(', ') })}</p>
  {:else}
    <p role="alert">
      {t('This device is in no network. Use the same Wi-Fi, or the hotspot of a phone.')}
    </p>
  {/if}
  <div class="row">
    <button type="button" onclick={() => nearby.leave()}>{t('Cancel')}</button>
    <span role="status">{t('Waiting for the other player…')}</span>
  </div>
{:else}
  {@render children()}
  <button type="button" class="primary" disabled={nearby.role === 'host'} onclick={nearby.invite}>
    {t('Invite a player')}
  </button>
  <h3>{t('Join a game')}</h3>
  {#if nearby.games.length}
    <ul>
      {#each nearby.games as game (game.code)}
        <li>
          <button
            type="button"
            disabled={nearby.isJoining}
            onclick={() => nearby.join(game.code, game.address)}
          >
            {t('Join')}
            {#if game.name}<bdi>{game.name}</bdi>{/if}
            <span class="muted" dir="ltr">{game.code}</span>
          </button>
        </li>
      {/each}
    </ul>
  {:else}
    <p class="muted" role="status">{t('Looking for games nearby…')}</p>
  {/if}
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
  <form
    onsubmit={(event) => {
      event.preventDefault();
      const typed = code.replace(/[\s-]/g, '').toUpperCase();
      const found = nearby.games.find((game) => game.code.replace('-', '') === typed);
      void nearby.join(code, address.trim() || found?.address || '');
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
{/if}

<style>
  h3 {
    margin-top: 8px;
    font-size: 1rem;
  }

  button {
    justify-self: start;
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

  ul {
    display: grid;
    gap: 8px;
    padding: 0;
    margin: 0;
    list-style: none;
  }

  .code {
    font-size: 2rem;
    letter-spacing: 0.06em;
    user-select: all;
  }

  .row {
    display: flex;
    gap: 10px;
    align-items: center;
  }
</style>
