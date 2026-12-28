<script lang="ts">
  import * as api from '../api';
  import { getDesk } from '../desk.svelte';
  import { people } from '../people/people.svelte';
  import { settings } from '../settings/settings.svelte';
  import { notices } from '../ui/notices.svelte';
  import Row from '../ui/Row.svelte';
  import { CLOUDS } from './clouds';
  import EngineSettings from './EngineSettings.svelte';
  import Installer from './Installer.svelte';

  const desk = getDesk();
  const { analysis } = desk;

  const MAIA = 'Maia-3';
  const engines = $derived(analysis.list?.engines ?? []);
  const aboutOf = (id: string) => analysis.list?.offers.find((offer) => offer.id === id)?.about;
  /** The engine whose settings are open. */
  let open = $state<string>();

  async function run(action: () => Promise<unknown>) {
    await notices.attempt(action);
    await analysis.start();
  }

  function playMaia() {
    settings.set('botOpponent', 'person');
    desk.play();
  }
</script>

<main class="page">
  <h1>Engines</h1>
  <div class="content">
    {#if engines.length || people.isInstalled}
      <section aria-labelledby="your-engines">
        <h2 id="your-engines">Your engines</h2>
        <ul>
          {#each engines as engine (engine.id)}
            {const { id, name, program } = $derived(engine)}
            <Row title={name} about={aboutOf(id) ?? program}>
              {#if id === analysis.active?.id}
                <b class="on">In use</b>
              {:else}
                {#if id === analysis.second?.active?.id}<b class="on">Second engine</b>{/if}
                <button type="button" onclick={() => run(() => api.useEngine(id))}>
                  Use <span class="visually-hidden">{name}</span>
                </button>
              {/if}
              <button
                type="button"
                aria-expanded={open === id}
                onclick={() => (open = open === id ? undefined : id)}
              >
                Settings <span class="visually-hidden">of {name}</span>
              </button>
              <button type="button" onclick={() => run(() => api.removeEngine(id))}>
                Remove <span class="visually-hidden">{name}</span>
              </button>
            </Row>
            {#if open === id}
              <li class="panel settings"><EngineSettings {analysis} {engine} /></li>
            {/if}
          {/each}
          {#if people.isInstalled}
            <Row
              title={MAIA}
              about="Plays like people of any rating, and knows how many of them find a move. It does not analyse."
            >
              <button type="button" onclick={playMaia}>
                Play <span class="visually-hidden">against {MAIA}</span>
              </button>
            </Row>
          {/if}
        </ul>
      </section>
    {/if}

    <section aria-labelledby="cloud-engines">
      <h2 id="cloud-engines">Cloud engines</h2>
      <p class="muted">Nothing to install. Their lines are shown in the engine panel.</p>
      <ul>
        {#each CLOUDS as { id, setting, name, about } (id)}
          {const isAdded = $derived(settings.values[setting])}
          <Row title={name} {about}>
            {#if isAdded}<b class="on">In use</b>{/if}
            <button type="button" onclick={() => settings.set(setting, !isAdded)}>
              {isAdded ? 'Remove' : 'Add'} <span class="visually-hidden">{name}</span>
            </button>
          </Row>
        {/each}
      </ul>
    </section>

    <section aria-labelledby="more-engines">
      <h2 id="more-engines">Get more engines</h2>
      {#if !people.isInstalled}
        <ul>
          <Row
            title={MAIA}
            about="Learned from millions of games what people of each rating play. For bots that play like people, and to see how many would find a move. By the University of Toronto. Licence: AGPL-3.0. 21 MB."
            task={people.task}
          >
            <button type="button" onclick={() => people.install()}>
              Install <span class="visually-hidden">{MAIA}</span>
            </button>
          </Row>
        </ul>
      {/if}
      <Installer {analysis} isInstalledHidden />
    </section>
  </div>
</main>

<style>
  .content {
    display: grid;
    gap: 32px;
    max-width: 860px;
  }

  .settings {
    padding: 8px 18px 14px;
    margin-block: 10px;
  }
</style>
