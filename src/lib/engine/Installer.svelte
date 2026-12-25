<script lang="ts">
  import * as api from '../api';
  import type { EngineOffer } from '../api';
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
    {const isBusy = $derived(installing?.title === offer.name)}
    <li>
      <div>
        <strong>{offer.name}</strong>
        <p class="muted">{offer.about} Licence: {offer.license}.</p>
      </div>
      {#if isBusy}
        <div class="bar">
          {#if installing}<TaskBar task={installing} />{/if}
        </div>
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

  button {
    flex: none;
  }

  .bar {
    flex: 0 0 170px;
  }

  p {
    font-size: 0.875rem;
  }
</style>
