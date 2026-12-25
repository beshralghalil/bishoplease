<script lang="ts">
  import logo from '../assets/logo.svg';
  import * as api from './api';
  import type { Study } from './study.svelte';
  import Icon from './ui/Icon.svelte';
  import IconButton from './ui/IconButton.svelte';
  import { notices } from './ui/notices.svelte';

  interface Props {
    study: Study;
    /** During a bot game the moves cannot be edited. */
    isLocked: boolean;
    onnew: () => void;
    onopen: () => void;
    onplay: () => void;
    onsettings: () => void;
  }

  let { study, isLocked, onnew, onopen, onplay, onsettings }: Props = $props();

  const menu = $props.id();

  async function rename(event: Event & { currentTarget: HTMLInputElement }) {
    const input = event.currentTarget;
    const { name } = study;
    if (!name) return;
    study.name = (await notices.attempt(() => api.renameGame(name, input.value))) ?? name;
    input.value = study.name;
  }

  function copy(what: string, action: () => Promise<unknown>) {
    document.getElementById(menu)?.hidePopover();
    void notices.attempt(async () => {
      if ((await action()) !== false) notices.tell(what);
    });
  }
</script>

<header>
  <img src={logo} alt="Bishop, Please" width="34" height="34" />
  {#if study.name}
    <input
      type="text"
      class="name"
      aria-label="Name of this game"
      title="Rename"
      value={study.name}
      onchange={rename}
      onkeydown={(event) => event.key === 'Enter' && event.currentTarget.blur()}
    />
  {:else}
    <span class="name muted">New analysis</span>
  {/if}
  <IconButton
    icon="undo"
    label="Undo"
    shortcut="Ctrl+Z"
    disabled={!study.canUndo || isLocked}
    onclick={() => study.undo()}
  />
  <IconButton
    icon="redo"
    label="Redo"
    shortcut="Ctrl+Shift+Z"
    disabled={!study.canRedo || isLocked}
    onclick={() => study.redo()}
  />
  <nav aria-label="Main">
    <button type="button" onclick={onnew} title="Ctrl+N"><Icon name="add" />New</button>
    <button type="button" onclick={onopen} title="Ctrl+O"><Icon name="open" />Open</button>
    <button type="button" class="share" popovertarget={menu}><Icon name="share" />Export</button>
    <button type="button" class="primary" onclick={onplay}><Icon name="play" />Play a bot</button>
    <IconButton icon="settings" label="Settings" shortcut="Ctrl+," onclick={onsettings} />
  </nav>
</header>
<div id={menu} class="menu" popover>
  <button type="button" onclick={() => copy('Saved a copy.', api.exportPgn)}>
    Save as PGN file
  </button>
  <button type="button" onclick={() => copy('Copied the game.', api.copyPgn)}>Copy PGN</button>
  <button
    type="button"
    onclick={() => copy('Copied the position.', () => api.copyFen(study.currentId))}
  >
    Copy this position (FEN)
  </button>
</div>

<style>
  header,
  nav {
    display: flex;
    gap: 8px;
    align-items: center;
  }

  header {
    flex-wrap: wrap;
    padding: 10px 16px;
  }

  nav {
    margin-left: auto;
  }

  nav button {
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

  .share {
    anchor-name: --share;
  }

  .menu {
    position-anchor: --share;
    top: 52px;
    right: 16px;
    left: auto;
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
    text-align: left;
    border-color: transparent;
  }
</style>
