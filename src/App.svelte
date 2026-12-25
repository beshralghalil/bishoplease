<script lang="ts">
  import { onMount } from 'svelte';
  import { runBench } from './bench/bench';
  import * as api from './lib/api';
  import BoardPage from './lib/BoardPage.svelte';
  import CommandBox from './lib/commands/CommandBox.svelte';
  import { commandsFor, isAvailable, runKeys } from './lib/commands/commands';
  import { Desk, setDesk } from './lib/desk.svelte';
  import { collection } from './lib/games/collection.svelte';
  import DatabaseDialog from './lib/games/DatabaseDialog.svelte';
  import GamesPage from './lib/games/GamesPage.svelte';
  import HomePage from './lib/home/HomePage.svelte';
  import LearnPage from './lib/learn/LearnPage.svelte';
  import PlayDialog from './lib/play/PlayDialog.svelte';
  import ProfilePage from './lib/profile/ProfilePage.svelte';
  import Rail from './lib/Rail.svelte';
  import { settings } from './lib/settings/settings.svelte';
  import SettingsDialog from './lib/settings/SettingsDialog.svelte';
  import { applyTheme } from './lib/settings/theme';
  import Setup from './lib/setup/Setup.svelte';
  import NoticeBar from './lib/ui/NoticeBar.svelte';

  const desk = setDesk(new Desk());
  const { study, analysis } = desk;
  const commands = commandsFor(desk);

  let isReady = $state(false);

  $effect(() => applyTheme(settings.values));

  // Accounts are read when the app opens, and again as often as you like.
  $effect(() => {
    const minutes = Number(settings.values.syncEvery);
    if (!isReady || !minutes) return;
    const timer = setInterval(() => void collection.sync(true), minutes * 60_000);
    return () => clearInterval(timer);
  });

  onMount(async () => {
    await settings.load();
    if (await api.benchEnabled()) {
      desk.go('board');
      return runBench(study, analysis);
    }
    if (settings.values.startPage === 'board') desk.go('board');
    isReady = true;
    await Promise.all([study.open(api.resumeGame), analysis.start(), collection.refresh()]);
    if (analysis.list?.engines.length === 0) desk.dialog = 'setup';
    if (settings.values.syncEvery !== 'never') await collection.sync(true);
  });

  const close = () => (desk.dialog = undefined);
</script>

<svelte:window onkeydown={(event) => runKeys(event, desk, commands)} />

<div class="app">
  <Rail />
  {#if desk.page === 'board'}
    <BoardPage />
  {:else if isReady}
    {#if desk.page === 'home'}
      <HomePage />
    {:else if desk.page === 'learn'}
      <LearnPage />
    {:else if desk.page === 'games'}
      <GamesPage />
    {:else}
      <ProfilePage />
    {/if}
  {/if}
</div>

{#if desk.dialog === 'play'}
  <PlayDialog {analysis} onstart={(engine) => desk.startGame(engine)} onclose={close} />
{:else if desk.dialog === 'settings'}
  <SettingsDialog {analysis} {study} query={desk.settingsQuery} onclose={close} />
{:else if desk.dialog === 'setup'}
  <Setup {analysis} onclose={close} />
{:else if desk.dialog === 'databases'}
  <DatabaseDialog onclose={close} />
{:else if desk.dialog === 'search'}
  <CommandBox {commands} isAvailable={(command) => isAvailable(command, desk)} onclose={close} />
{/if}
{#if !desk.dialog}<NoticeBar />{/if}

<style>
  .app {
    display: flex;
    height: 100%;
  }

  @media (max-width: 720px) {
    .app {
      flex-direction: column;
    }
  }
</style>
