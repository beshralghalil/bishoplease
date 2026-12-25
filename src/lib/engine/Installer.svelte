<script lang="ts">
  import * as api from '../api';
  import type { EngineOffer } from '../api';
  import { notices } from '../ui/notices.svelte';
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

  let installing = $state<{ id: string; done: number }>();

  const isInstalled = (id: string) => analysis.list?.engines.some((engine) => engine.id === id);
  const offers = $derived(
    (analysis.list?.offers ?? [])
      .filter(({ id }) => !isInstalledHidden || !isInstalled(id))
      .slice(0, onlyBest ? 1 : undefined),
  );

  async function install({ id, name }: EngineOffer) {
    installing = { id, done: 0 };
    const installed = await notices.attempt(async () => {
      await api.installEngine(id, (done) => (installing = { id, done }));
      return true;
    });
    installing = undefined;
    if (installed) await finish(`${name} is ready.`);
  }

  async function add() {
    if (await notices.attempt(api.addEngine)) await finish('The engine is ready.');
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
    {const isBusy = $derived(installing?.id === offer.id)}
    <li>
      <div>
        <strong>{offer.name}</strong>
        <p class="muted">{offer.about} Licence: {offer.license}.</p>
      </div>
      {#if isBusy}
        <progress value={installing?.done} aria-label="Installing {offer.name}"></progress>
      {:else if isInstalled(offer.id)}
        <span class="muted">Installed</span>
      {:else}
        <button
          type="button"
          class={{ primary: onlyBest }}
          {@attach onlyBest && focus}
          disabled={installing !== undefined}
          onclick={() => install(offer)}
        >
          Install<span class="visually-hidden"> {offer.name}</span>
        </button>
      {/if}
    </li>
  {:else}
    <li class="muted">No other engine to download for this computer.</li>
  {/each}
  <li>
    <div>
      <strong>Your own engine</strong>
      <p class="muted">Any program that speaks UCI. Only add programs you trust.</p>
    </div>
    <button type="button" disabled={installing !== undefined} onclick={add}>Choose a file</button>
  </li>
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

  button,
  progress {
    flex: none;
  }

  progress {
    width: 120px;
  }

  p {
    font-size: 0.875rem;
  }
</style>
