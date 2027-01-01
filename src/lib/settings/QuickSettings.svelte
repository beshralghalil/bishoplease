<script lang="ts" module>
  /** For `popovertarget`. There is one board, so there is one of these. */
  export const QUICK_SETTINGS = 'quick-settings';
</script>

<script lang="ts">
  import * as api from '../api';
  import { getDesk } from '../desk.svelte';
  import { CLOUDS } from '../engine/clouds';
  import EngineSettings from '../engine/EngineSettings.svelte';
  import { t } from '../language/language.svelte';
  import IconButton from '../ui/IconButton.svelte';
  import { notices } from '../ui/notices.svelte';
  import { DEFINITIONS, type Definition, type Key } from './definitions';
  import Field from './Field.svelte';
  import SettingField from './SettingField.svelte';
  import { settings } from './settings.svelte';

  /** What to change while you look at a board. The rest is in the settings. */
  const BOARD: Key[] = ['coordinates', 'legalDots', 'lastMove'];
  const ANALYSIS: Key[] = [
    'moveTimes',
    'evalBar',
    'engineArrows',
    'feedback',
    'boardLabels',
    'lineLook',
  ];
  const GAME: Key[] = ['premoves', 'autoQueen', 'takebacks', 'botEvalBar', 'sounds'];

  const desk = getDesk();
  const { analysis, game } = desk;
  const id = $props.id();
  let isOpen = $state(false);
  const engines = $derived(analysis.list?.engines ?? []);

  const find = (keys: Key[]): (Definition & { key: Key })[] =>
    keys.flatMap((key) => DEFINITIONS.find((definition) => definition.key === key) ?? []);
  const labels = DEFINITIONS.filter(({ area }) => area === 'Move labels');

  async function use(engine: string) {
    await notices.attempt(() => api.useEngine(engine));
    await analysis.start();
  }

  function leave(open: () => void) {
    document.getElementById(QUICK_SETTINGS)?.hidePopover();
    open();
  }
</script>

{#snippet fields(definitions: (Definition & { key: Key })[])}
  {#each definitions as definition (definition.key)}<SettingField {definition} />{/each}
{/snippet}

<div
  id={QUICK_SETTINGS}
  class="sheet"
  popover
  role="dialog"
  aria-label={t('Settings of this board')}
  ontoggle={(event) => (isOpen = event.newState === 'open')}
>
  {#if isOpen}
    <header>
      <h2>{t('Settings')}</h2>
      <IconButton
        icon="close"
        label={t('Close')}
        popovertarget={QUICK_SETTINGS}
        popovertargetaction="hide"
      />
    </header>
    {@render fields(find([...BOARD, ...(game.isOpen ? GAME : ANALYSIS)]))}
    {#if !game.isOpen}
      <details>
        <summary>{t('Move labels')}</summary>
        {@render fields(labels)}
      </details>
      <h3>{t('Engine')}</h3>
      {#if engines.length > 1}
        <Field id="{id}-engine" label={t('Engine')}>
          <select
            id="{id}-engine"
            bind:value={() => analysis.active?.id, (engine) => engine && void use(engine)}
          >
            {#each engines as { id, name } (id)}<option value={id}>{name}</option>{/each}
          </select>
        </Field>
      {/if}
      {#if analysis.active}
        <EngineSettings {analysis} engine={analysis.active} isBrief />
      {/if}
      {#each CLOUDS as { setting, name, about } (setting)}
        <Field id="{id}-{setting}" label={name} help={t(about)}>
          <input
            id="{id}-{setting}"
            type="checkbox"
            role="switch"
            aria-describedby="{id}-{setting}-help"
            checked={settings.values[setting]}
            onchange={({ currentTarget }) => settings.set(setting, currentTarget.checked)}
          />
        </Field>
      {/each}
    {/if}
    <footer>
      <button
        type="button"
        onclick={() => leave(() => desk.openSettings(game.isOpen ? 'Bot games' : 'Analysis'))}
      >
        {t('All settings')}
      </button>
      {#if !game.isOpen}
        <button type="button" onclick={() => leave(() => desk.go('engines'))}>
          {t('Engines')}
        </button>
      {/if}
    </footer>
  {/if}
</div>

<style>
  /* Over the panels, so the board shows every change. A small screen has it at the bottom. */
  @media (min-width: 720.1px) and (min-height: 500.1px) {
    .sheet {
      position: fixed;
      inset: 52px 16px auto auto;
      width: 380px;
      max-height: calc(100dvh - 68px);
      padding: 14px 18px 16px;
      margin: 0;
      overflow-y: auto;
      color: var(--text);
      background: var(--raised);
      border: 1px solid var(--border);
      border-radius: 10px;
      box-shadow: var(--shadow);
    }
  }

  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  h2 {
    font-size: 1.125rem;
  }

  h3 {
    margin-top: 14px;
  }

  details {
    border-top: 1px solid var(--border);
  }

  summary {
    padding: 11px 0;
    cursor: pointer;
  }

  footer {
    display: flex;
    gap: 8px;
    margin-top: 14px;
  }
</style>
