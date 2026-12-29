<script lang="ts">
  import * as api from '../api';
  import type { Analysis } from '../engine/analysis.svelte';
  import ComputerSettings from '../link/ComputerSettings.svelte';
  import PhoneSettings from '../link/PhoneSettings.svelte';
  import type { Study } from '../study.svelte';
  import { isPhone, small } from '../ui/device';
  import Dialog from '../ui/Dialog.svelte';
  import Icon from '../ui/Icon.svelte';
  import { notices } from '../ui/notices.svelte';
  import { updates } from '../updates/updates.svelte';
  import About from './About.svelte';
  import { DEFINITIONS, matches, relevant } from './definitions';
  import ClearData from './ClearData.svelte';
  import Field from './Field.svelte';
  import SettingField from './SettingField.svelte';
  import { settings } from './settings.svelte';

  interface Props {
    analysis: Analysis;
    study: Study;
    /** An area to open, or what to look for. */
    query?: string;
    /** Opens the page of the engines, which have their settings there. */
    onengines: () => void;
    onclose: () => void;
  }

  let { analysis, study, query: first = '', onengines, onclose }: Props = $props();

  const ABOUT = 'About';
  const LINK = isPhone ? 'Computer' : 'Phone';
  const AREAS = [
    'General',
    'Board',
    'Pieces',
    'Analysis',
    'Move labels',
    'Analysis map',
    'Bot games',
    'Chess clock',
    'Training',
    'Your games',
    LINK,
    ...(isPhone ? [] : ['Shortcuts']),
    ABOUT,
  ];

  const isArea = $derived(AREAS.includes(first));
  let shown = $derived(isArea ? first : 'General');
  let query = $derived(isArea ? '' : first);
  /** A small screen shows the list of areas or one area, not both. */
  let isInside = $derived(isArea);
  const showsAreas = $derived(!small.current || (!isInside && !query));
  const showsFields = $derived(!small.current || !showsAreas);
  let folder = $state<string>();
  void notices.attempt(api.gamesFolder).then((path) => (folder = path));

  let folders = $state.raw<string[]>([]);
  void notices.attempt(api.dataFolders).then((paths) => (folders = paths ?? []));
  let isClearing = $state(false);
  let version = $state('');
  void notices.attempt(api.version).then((text) => (version = text ?? ''));

  const areas = $derived(query ? AREAS : [shown]);
  const inArea = (area: string) =>
    relevant(settings.values).filter(
      (setting) =>
        setting.area === area &&
        matches(query, area, setting.label, 'help' in setting ? setting.help : undefined),
    );
  let cached = $state<number>();
  const measure = () => notices.attempt(api.cacheSize).then((size) => (cached = size));
  void measure();
  const isCacheShown = $derived(matches(query, 'your games', 'space used by reviews cache'));
  const isLinkShown = $derived(matches(query, LINK, 'sync connect phone computer port qr code'));
  const isFolderShown = $derived(matches(query, 'general', 'where games are saved folder'));
  const isVersionShown = $derived(matches(query, 'general', 'version update new download'));
  const isDataShown = $derived(matches(query, 'general', 'app data folder storage clear delete'));

  const megabytes = (bytes = 0) =>
    `${(bytes / 1e6).toLocaleString(undefined, { maximumFractionDigits: 1 })} MB`;

  async function resetAll() {
    settings.reset(DEFINITIONS.map(({ key }) => key));
    await notices.attempt(async () => {
      for (const { id } of analysis.list?.engines ?? []) {
        await api.configureEngine(id, {}, { kind: 'never' });
      }
    });
    await analysis.start();
  }

  async function chooseFolder() {
    folder = (await notices.attempt(api.chooseGamesFolder)) ?? folder;
    // The open game may have a new name in the new folder.
    await study.open(api.resumeGame);
  }
</script>

<Dialog
  title={small.current && isInside ? shown : 'Settings'}
  width="760px"
  onback={small.current && isInside ? () => (isInside = false) : undefined}
  {onclose}
>
  <div class="layout">
    <nav aria-label="Settings areas" class={{ inside: small.current && isInside }}>
      <input type="search" placeholder="Search" aria-label="Search settings" bind:value={query} />
      {#if showsAreas}{#each AREAS as name (name)}
          <button
            type="button"
            class="quiet"
            aria-pressed={small.current ? undefined : !query && shown === name}
            onclick={() => ((shown = name), (query = ''), (isInside = true))}
          >
            {name}<span class="on-phone"><Icon name="right" /></span>
          </button>
        {/each}
        <button type="button" class="reset" onclick={resetAll}>Reset everything</button>{/if}
    </nav>
    {#if showsFields}<div class="fields">
        {#each areas as name (name)}
          {const definitions = $derived(inArea(name))}
          {#if name === LINK && isLinkShown}
            {#if query}<h3>{name}</h3>{/if}
            {#if isPhone}<ComputerSettings {analysis} {study} />{:else}<PhoneSettings />{/if}
            {#each definitions as definition (definition.key)}
              <SettingField {definition} />
            {/each}
          {:else if name === ABOUT && matches(query, ABOUT, 'licence license source code')}
            {#if query}<h3>{name}</h3>{/if}
            <About />
          {:else if definitions.length || (name === 'General' && (isFolderShown || isDataShown || isVersionShown)) || (name === 'Your games' && isCacheShown)}
            {#if query}<h3>{name}</h3>{/if}
            {#each definitions as definition (definition.key)}
              <SettingField {definition} />
            {/each}
            {#if name === 'Your games' && isCacheShown}
              <Field
                id="clear-reviews"
                label="Space used by reviews"
                help="{megabytes(cached)}. Your games and mistakes stay when you clear it."
              >
                <button
                  type="button"
                  id="clear-reviews"
                  disabled={!cached}
                  onclick={() => notices.attempt(api.clearCache).then(measure)}
                >
                  Clear
                </button>
              </Field>
            {/if}
            {#if name === 'General' && isVersionShown}
              <Field
                id="version"
                label="Version {version}"
                help={updates.newer && `${updates.newer} is out.`}
              >
                {#if updates.newer}
                  <button type="button" id="version" onclick={updates.download}>Download</button>
                {:else}
                  <button
                    type="button"
                    id="version"
                    disabled={updates.isLooking}
                    onclick={updates.look}
                  >
                    Look now
                  </button>
                {/if}
              </Field>
            {/if}
            {#if name === 'General' && isFolderShown}
              <Field
                id="games-folder"
                label="Where games are saved"
                help="{folder ?? ''}. Games already saved stay where they are."
              >
                <button type="button" id="games-folder" onclick={chooseFolder}>Change</button>
              </Field>
            {/if}
            {#if name === 'General' && isDataShown}
              <Field
                id="clear-data"
                label="App data"
                help={isPhone ? undefined : folders.join(' and ')}
              >
                <button type="button" id="clear-data" onclick={() => (isClearing = true)}>
                  Clear…
                </button>
              </Field>
            {/if}
            {#if !query}
              <button
                type="button"
                class="reset"
                disabled={!definitions.some(({ key }) => settings.isChanged(key))}
                onclick={() => settings.reset(definitions.map(({ key }) => key))}
              >
                Reset {name.toLowerCase()} settings
              </button>
            {/if}
          {/if}
        {/each}
        {#if query && matches(query, 'engines threads memory hash lines depth cloud')}
          <button type="button" class="reset" onclick={onengines}>
            Open the settings of engines
          </button>
        {/if}
      </div>{/if}
  </div>
</Dialog>
{#if isClearing}
  <ClearData folder={folder ?? ''} onclose={() => (isClearing = false)} />
{/if}

<style>
  .layout {
    display: grid;
    grid-template-columns: 170px 1fr;
    gap: 24px;
    height: min(560px, 70dvh);
  }

  nav {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  nav input {
    width: 100%;
    margin-bottom: 8px;
  }

  nav .quiet {
    padding: 4px 12px;
    text-align: left;
  }

  nav .reset {
    margin-top: auto;
  }

  .fields {
    padding-right: 12px;
    overflow-y: auto;
  }

  .fields > .reset {
    margin-top: 16px;
  }

  h3 {
    margin-block: 16px 4px;
    font-size: 1rem;
  }

  @media (max-width: 720px) {
    .layout {
      display: flex;
      flex-direction: column;
      gap: 8px;
      height: 80dvh;
    }

    nav {
      gap: 0;
      overflow-y: auto;
    }

    nav:has(+ .fields) {
      flex: none;
    }

    .inside {
      display: none;
    }

    nav input {
      flex: none;
      min-height: 44px;
    }

    nav .quiet {
      display: flex;
      flex: none;
      align-items: center;
      justify-content: space-between;
      min-height: 48px;
      padding: 4px;
      border-bottom: 1px solid var(--border);
      border-radius: 0;
    }

    nav .reset {
      flex: none;
      min-height: 44px;
      margin-top: 16px;
    }

    .fields {
      flex: 1;
      min-height: 0;
      padding: 0;
    }
  }
</style>
