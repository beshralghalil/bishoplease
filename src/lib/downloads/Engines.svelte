<script lang="ts">
  import * as api from '../api';
  import { getDesk } from '../desk.svelte';
  import Installer from '../engine/Installer.svelte';
  import { notices } from '../ui/notices.svelte';
  import Row from './Row.svelte';

  const { analysis, openSettings } = getDesk();

  const engines = $derived(analysis.list?.engines ?? []);
  const aboutOf = (id: string) => analysis.list?.offers.find((offer) => offer.id === id)?.about;

  async function run(action: () => Promise<unknown>) {
    await notices.attempt(action);
    await analysis.start();
  }
</script>

{#if engines.length}
  <section>
    <h2>Installed</h2>
    <ul>
      {#each engines as { id, name, program } (id)}
        <Row title={name} about={aboutOf(id) ?? program}>
          {#if id === analysis.active?.id}
            <b class="on">In use</b>
          {:else}
            <button type="button" onclick={() => run(() => api.useEngine(id))}>
              Use<span class="visually-hidden"> {name}</span>
            </button>
          {/if}
          <button type="button" onclick={() => openSettings('Engines')}>Settings</button>
          <button type="button" onclick={() => run(() => api.removeEngine(id))}>
            Remove<span class="visually-hidden"> {name}</span>
          </button>
        </Row>
      {/each}
    </ul>
  </section>
{/if}
<section>
  <h2>Available</h2>
  <Installer {analysis} isInstalledHidden />
</section>
