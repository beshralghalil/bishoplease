<script lang="ts">
  import * as api from '../api';
  import type { EngineOffer } from '../api';
  import { t } from '../language/language.svelte';
  import { isPhone } from '../ui/device';
  import { notices } from '../ui/notices.svelte';
  import TaskBar from '../ui/TaskBar.svelte';
  import { tasks } from '../ui/tasks.svelte';
  import type { Analysis } from './analysis.svelte';

  interface Props {
    analysis: Analysis;
    /** Shows only the first engine, for the setup screen. */
    onlyBest?: boolean;
    /** Leaves out the engines that are installed. */
    isInstalledHidden?: boolean;
    ondone?: () => void;
  }

  let { analysis, onlyBest = false, isInstalledHidden = false, ondone }: Props = $props();

  const installing = $derived(tasks.of('engine'));

  const isInstalled = (id: string) => analysis.list?.engines.some((engine) => engine.id === id);
  const offers = $derived(
    (analysis.list?.offers ?? [])
      .filter(({ id }) => !isInstalledHidden || !isInstalled(id))
      .slice(0, onlyBest ? 1 : undefined),
  );

  async function install({ id, name }: EngineOffer) {
    const installed = await notices.attempt(() =>
      tasks.run('engine', name, async (report) => {
        await api.installEngine(id, report);
        return true;
      }),
    );
    if (installed) await finish(t('{name} is ready.', { name }));
  }

  async function add() {
    if (await notices.attempt(api.addEngine)) await finish(t('The engine is ready.'));
  }

  let address = $state('');
  let program = $state('stockfish');
  let isConnecting = $state(false);

  async function connect(event: SubmitEvent) {
    event.preventDefault();
    isConnecting = true;
    const isAdded = await notices.attempt(async () => {
      await api.addRemoteEngine(address.trim(), program.trim());
      return true;
    });
    isConnecting = false;
    if (isAdded) await finish(t('The engine is ready.'));
  }

  const focus = (button: HTMLButtonElement) => button.focus();

  async function finish(text: string) {
    await analysis.start();
    notices.tell(text);
    ondone?.();
  }
</script>

<ul>
  {#each offers as offer (offer.id)}
    {const isBusy = $derived(installing?.title === offer.name)}
    <li>
      <div>
        <strong>{offer.name}</strong>
        <p class="muted">
          {`${t(offer.about)} ${t('Licence: {license}.', { license: offer.license })}`}
        </p>
      </div>
      {#if isBusy}
        <div class="bar">
          {#if installing}<TaskBar task={installing} />{/if}
        </div>
      {:else if isInstalled(offer.id)}
        <span class="muted">{t('Installed')}</span>
      {:else}
        <button
          type="button"
          class={{ primary: onlyBest }}
          {@attach onlyBest && focus}
          disabled={installing !== undefined}
          onclick={() => install(offer)}
        >
          {t('Install')} <span class="visually-hidden">{offer.name}</span>
        </button>
      {/if}
    </li>
  {:else}
    <li class="muted">
      {isPhone
        ? t(
            'Phones run only the engine that comes with the app. To use the one of your computer, open Settings, then Computer.',
          )
        : t('No other engine to download for this computer.')}
    </li>
  {/each}
  {#if !isPhone}
    <li>
      <div>
        <strong>{t('Your own engine')}</strong>
        <p class="muted">{t('Any program that speaks UCI. Only add programs you trust.')}</p>
      </div>
      <button type="button" disabled={installing !== undefined} onclick={add}>
        {t('Choose a file')}
      </button>
    </li>
  {/if}
  {#if !isPhone && !onlyBest}
    <li>
      <form onsubmit={connect}>
        <strong>{t('An engine on another computer')}</strong>
        <p class="muted">
          {t(
            'Your own or a rented one. You need to be able to log in there with ssh, without typing a password.',
          )}
        </p>
        <div class="fields">
          <label>
            {t('Address')}
            <input
              type="text"
              required
              placeholder="name@computer"
              autocapitalize="off"
              spellcheck="false"
              bind:value={address}
            />
          </label>
          <label>
            {t('Program there')}
            <input type="text" required spellcheck="false" bind:value={program} />
          </label>
          <button disabled={isConnecting}>{isConnecting ? t('Connecting…') : t('Connect')}</button>
        </div>
      </form>
    </li>
  {/if}
</ul>

<style>
  li {
    display: flex;
    gap: 16px;
    align-items: center;
    justify-content: space-between;
    padding-block: 10px;
  }

  li + li {
    border-top: 1px solid var(--border);
  }

  button {
    flex: none;
  }

  .fields {
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
    align-items: end;
    margin-top: 8px;
  }

  label {
    display: grid;
    gap: 2px;
    font-size: 0.875rem;
  }

  .bar {
    flex: 0 0 170px;
  }

  p {
    font-size: 0.875rem;
  }
</style>
