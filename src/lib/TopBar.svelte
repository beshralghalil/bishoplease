<script lang="ts">
  import * as api from './api';
  import { getDesk } from './desk.svelte';
  import GamePicker from './games/GamePicker.svelte';
  import { t } from './language/language.svelte';
  import { copyLink, saveAnimation, savePicture } from './share/share';
  import { QUICK_SETTINGS } from './settings/QuickSettings.svelte';
  import { settings } from './settings/settings.svelte';
  import { showKey } from './settings/shortcuts';
  import { small } from './ui/device';
  import Icon from './ui/Icon.svelte';
  import IconButton from './ui/IconButton.svelte';
  import { notices } from './ui/notices.svelte';

  const desk = getDesk();
  const { study } = desk;
  const { values } = $derived(settings);
  const isFree = $derived(!desk.replay.isOn);
  const isSimple = $derived(values.view === 'simple');
  /** Without the folder. */
  const title = $derived(study.name?.split('/').at(-1) ?? '');

  const menu = $props.id();

  async function rename(event: Event & { currentTarget: HTMLInputElement }) {
    const input = event.currentTarget;
    const { name } = study;
    if (!name) return;
    study.name = (await notices.attempt(() => api.renameGame(name, input.value))) ?? name;
    input.value = title;
  }

  function choose(run: () => unknown) {
    document.getElementById(menu)?.hidePopover();
    void run();
  }

  function copy(what: string, action: () => Promise<unknown>) {
    document.getElementById(menu)?.hidePopover();
    void notices.attempt(async () => {
      if ((await action()) !== false) notices.tell(what);
    });
  }
</script>

<header>
  {#if small.current}<IconButton icon="back" label={t('Go back')} onclick={desk.leave} />{/if}
  {#if study.name}
    <input
      type="text"
      class="name"
      aria-label={t('Name of this game')}
      title={t('Rename')}
      value={title}
      onchange={rename}
      onkeydown={(event) => event.key === 'Enter' && event.currentTarget.blur()}
    />
  {:else}
    <span class="name muted">
      {desk.isCollected ? `${desk.nameOf('white')} – ${desk.nameOf('black')}` : t('New analysis')}
    </span>
  {/if}
  <GamePicker />
  {#if small.current}
    <IconButton icon="more" label={t('More')} popovertarget={menu} />
  {:else}
    <IconButton
      icon="undo"
      label={t('Undo')}
      shortcut={showKey(values.keyUndo)}
      disabled={!study.canUndo || !isFree}
      onclick={() => study.undo()}
    />
    <IconButton
      icon="redo"
      label={t('Redo')}
      shortcut={showKey(values.keyRedo)}
      disabled={!study.canRedo || !isFree}
      onclick={() => study.redo()}
    />
    <div class="actions">
      <button
        type="button"
        class="view"
        title={showKey(values.keyView)}
        onclick={() => settings.set('view', isSimple ? 'pro' : 'simple')}
      >
        {isSimple ? t('Pro view') : t('Simple view')}
      </button>
      <button type="button" class="share" popovertarget={menu}>
        <Icon name="share" /><span class="words">{t('Export')}</span>
      </button>
      <button type="button" title={showKey(values.keyNew)} onclick={() => desk.openNew()}>
        <Icon name="add" /><span class="words">{t('New')}</span>
      </button>
      <IconButton icon="edit" label={t('Set up a position')} onclick={desk.setUp} />
      <IconButton icon="settings" label={t('Settings')} popovertarget={QUICK_SETTINGS} />
    </div>
  {/if}
</header>
<div id={menu} class={['menu', 'sheet', { below: !small.current }]} popover>
  {#if small.current}
    <button type="button" onclick={() => choose(desk.openNew)}>
      <Icon name="add" />{t('New analysis')}
    </button>
    <button type="button" onclick={() => choose(desk.setUp)}>
      <Icon name="edit" />{t('Set up a position')}
    </button>
    <button
      type="button"
      disabled={!study.canUndo || !isFree}
      onclick={() => choose(() => study.undo())}
    >
      <Icon name="undo" />{t('Undo')}
    </button>
    <button
      type="button"
      disabled={!study.canRedo || !isFree}
      onclick={() => choose(() => study.redo())}
    >
      <Icon name="redo" />{t('Redo')}
    </button>
    <button type="button" onclick={() => choose(() => (desk.isFlipped = !desk.isFlipped))}>
      <Icon name="flip" />{t('Turn the board')}
    </button>
    <button
      type="button"
      onclick={() => choose(() => document.getElementById(QUICK_SETTINGS)?.showPopover())}
    >
      <Icon name="settings" />{t('Settings')}
    </button>
    <hr />
  {/if}
  <button type="button" onclick={() => copy(t('Saved a copy.'), api.exportPgn)}>
    {t('Save as PGN file')}
  </button>
  <button type="button" onclick={() => copy(t('Copied the game.'), api.copyPgn)}>
    {t('Copy PGN')}
  </button>
  <button
    type="button"
    onclick={() => copy(t('Copied the position.'), () => api.copyText(study.current?.fen ?? ''))}
  >
    {t('Copy this position (FEN)')}
  </button>
  <button type="button" onclick={() => copy(t('Copied the link.'), () => copyLink(desk))}>
    {t('Copy a link to Lichess')}
  </button>
  <button type="button" onclick={() => copy(t('Saved the picture.'), () => savePicture(desk))}>
    {t('Save a picture of the position')}
  </button>
  <button type="button" onclick={() => copy(t('Saved the animation.'), () => saveAnimation(desk))}>
    {t('Save an animation of the game')}
  </button>
</div>

<style>
  header,
  .actions {
    display: flex;
    gap: 8px;
    align-items: center;
  }

  header {
    flex-wrap: wrap;
    padding: 10px 16px 6px;
  }

  .actions {
    margin-inline-start: auto;
  }

  .actions button {
    display: flex;
    gap: 6px;
    align-items: center;
  }

  .name {
    width: min(26rem, 32vw);
    padding: 6px 10px;
    overflow: hidden;
    font-size: 1.0625rem;
    font-weight: 650;
    text-overflow: ellipsis;
    white-space: nowrap;
    background: none;
    border-color: transparent;
  }

  input.name:hover,
  input.name:focus {
    background: var(--raised);
    border-color: var(--border);
  }

  @media (max-width: 720px) {
    header {
      flex-wrap: nowrap;
      gap: 4px;
      padding: 4px;
    }

    .name {
      flex: 1;
      min-width: 0;
      padding-inline: 4px;
    }
  }

  .share {
    anchor-name: --share;
  }

  hr {
    width: 100%;
    margin: 6px 0;
    border: 0;
    border-top: 1px solid var(--border);
  }

  .below {
    position-anchor: --share;
    top: 52px;
    inset-inline: auto 16px;
  }

  .menu {
    flex-direction: column;
    margin: 0;
    padding: 6px;
    color: var(--text);
    background: var(--raised);
    border: 1px solid var(--border);
    border-radius: 10px;
    box-shadow: var(--shadow);
  }

  .menu:popover-open {
    display: flex;
  }

  .menu button {
    text-align: start;
    border-color: transparent;
  }
</style>
