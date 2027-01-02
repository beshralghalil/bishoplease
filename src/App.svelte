<script lang="ts">
  import { locale, speak } from './lib/language/language.svelte';
  import { onMount, untrack } from 'svelte';
  import { runBench } from './bench/bench';
  import * as api from './lib/api';
  import AccountsPage from './lib/accounts/AccountsPage.svelte';
  import BoardPage from './lib/BoardPage.svelte';
  import { prepareSounds } from './lib/board/sound';
  import ClockPage from './lib/clock/ClockPage.svelte';
  import CommandBox from './lib/commands/CommandBox.svelte';
  import { commandsFor, isAvailable, runKeys, runMouse } from './lib/commands/commands';
  import { Desk, setDesk } from './lib/desk.svelte';
  import { collection } from './lib/games/collection.svelte';
  import DownloadsPage from './lib/downloads/DownloadsPage.svelte';
  import EditorPage from './lib/editor/EditorPage.svelte';
  import { photos, sheets } from './lib/picture/models.svelte';
  import PicturePage from './lib/picture/PicturePage.svelte';
  import EnginesPage from './lib/engine/EnginesPage.svelte';
  import GamesPage from './lib/games/GamesPage.svelte';
  import HomePage from './lib/home/HomePage.svelte';
  import { book } from './lib/learn/book.svelte';
  import CoursePage from './lib/learn/CoursePage.svelte';
  import LearnPage from './lib/learn/LearnPage.svelte';
  import { people } from './lib/people/people.svelte';
  import PreparePage from './lib/prepare/PreparePage.svelte';
  import PlayDialog from './lib/play/PlayDialog.svelte';
  import Rail from './lib/Rail.svelte';
  import { settings } from './lib/settings/settings.svelte';
  import SettingsDialog from './lib/settings/SettingsDialog.svelte';
  import { applyTheme } from './lib/settings/theme';
  import Setup from './lib/setup/Setup.svelte';
  import { link } from './lib/link/link.svelte';
  import { goBack } from './lib/ui/back';
  import { isPhone, small } from './lib/ui/device';
  import { reviewer } from './lib/train/reviewer.svelte';
  import TrainPage from './lib/train/TrainPage.svelte';
  import { updates } from './lib/updates/updates.svelte';
  import VisionPage from './lib/vision/VisionPage.svelte';
  import NoticeBar from './lib/ui/NoticeBar.svelte';
  import { notices } from './lib/ui/notices.svelte';

  const desk = setDesk(new Desk());
  const { study, analysis } = desk;
  const commands = commandsFor(desk);

  /** Games to review by itself. All of them could take days. */
  const RECENT = 30;
  /** So sliding through the sizes does not delete anything on the way. */
  const LIMIT_DELAY = 1000;

  let isReady = $state(false);

  $effect(() => applyTheme(settings.values));
  // Before anything is drawn, so lists made once are in the right language.
  $effect.pre(() => speak(settings.values.language));

  // Also when the app opens, to drop what got too old.
  $effect(() => {
    const { keepReviews, keepReviewsSize } = settings.values;
    if (!isReady) return;
    const timer = setTimeout(
      () => notices.attempt(() => api.limitCache(Number(keepReviews), keepReviewsSize)),
      LIMIT_DELAY,
    );
    return () => clearTimeout(timer);
  });

  // Accounts and the search for updates say themselves how often.
  $effect(() => {
    if (!isReady) return;
    const timer = setInterval(() => {
      void collection.syncDue();
      void updates.lookIfDue();
    }, 60_000);
    return () => clearInterval(timer);
  });

  // New games are reviewed as soon as they are here.
  $effect(() => {
    const { own, syncing } = collection;
    if (settings.values.reviewAuto === 'off' || !own.length || syncing) return;
    const newest = settings.values.reviewAuto === 'recent' ? RECENT : undefined;
    if (analysis.active) void untrack(() => reviewer.start(newest, true));
  });

  onMount(async () => {
    if (isPhone) void notices.attempt(() => api.onBack(() => goBack(desk)));
    else void notices.attempt(() => api.onSynced((round) => link.settle(round, study)));
    void notices.attempt(() => api.onNearby(desk.nearby.hear, () => void desk.nearby.lose()));
    await settings.load();
    if (await api.benchEnabled()) {
      desk.go('board');
      return runBench(study, analysis);
    }
    if (settings.values.startPage === 'board') desk.go('board');
    void updates.lookIfDue(true);
    isReady = true;
    prepareSounds();
    await Promise.all([
      study.open(api.resumeGame),
      analysis.start(),
      collection.refresh(),
      people.refresh(),
      book.refresh(),
      photos.refresh(),
      sheets.refresh(),
      link.refresh(),
    ]);
    if (await api.isFirstStart()) desk.dialog = 'welcome';
    else if (analysis.list?.engines.length === 0) desk.dialog = 'setup';
    if (settings.values.linkStart) {
      if (!isPhone) await link.change(api.startPhones);
      else if (link.state?.computer) await link.sync(study, undefined, true);
    }
    await collection.syncDue(true);
  });

  /** A board on a phone gets the room of the menu. Each has its own way back. */
  const isBusy = $derived(
    (isPhone || small.current) &&
      (['course', 'editor', 'picture', 'vision', 'clock'].includes(desk.page) ||
        (desk.page === 'board' && (small.current || desk.game.isOpen || desk.replay.isOn)) ||
        (desk.page === 'train' && desk.trainer.state !== 'done')),
  );

  const close = () => (desk.dialog = undefined);
</script>

<svelte:window
  onkeydown={(event) => runKeys(event, desk, commands)}
  onmouseup={(event) => runMouse(event, desk, commands)}
/>

{#key locale()}
  <div class={['app', { busy: isBusy }]}>
    {#if !isBusy}<Rail />{/if}
    {#if desk.page === 'board'}
      <BoardPage />
    {:else if isReady}
      {#if desk.page === 'home'}
        <HomePage />
      {:else if desk.page === 'editor'}
        <EditorPage />
      {:else if desk.page === 'picture'}
        <PicturePage />
      {:else if desk.page === 'learn'}
        <LearnPage />
      {:else if desk.page === 'course' && desk.course}
        <CoursePage course={desk.course} />
      {:else if desk.page === 'train'}
        <TrainPage />
      {:else if desk.page === 'vision'}
        <VisionPage mode={desk.vision} />
      {:else if desk.page === 'clock'}
        <ClockPage />
      {:else if desk.page === 'games'}
        <GamesPage />
      {:else if desk.page === 'accounts'}
        <AccountsPage />
      {:else if desk.page === 'prepare'}
        <PreparePage />
      {:else if desk.page === 'engines'}
        <EnginesPage />
      {:else}
        <DownloadsPage />
      {/if}
    {/if}
  </div>
{/key}

{#if desk.dialog === 'play'}
  <PlayDialog onstart={desk.startGame} onclose={close} />
{:else if desk.dialog === 'settings'}
  <SettingsDialog
    {analysis}
    {study}
    query={desk.settingsQuery}
    onengines={() => {
      close();
      desk.go('engines');
    }}
    onclose={close}
  />
{:else if desk.dialog === 'setup' || desk.dialog === 'welcome'}
  <Setup {analysis} isWelcome={desk.dialog === 'welcome'} onclose={close} />
{:else if desk.dialog === 'search'}
  <CommandBox {commands} isAvailable={(command) => isAvailable(command, desk)} onclose={close} />
{/if}
{#if !desk.dialog}<NoticeBar />{/if}

<style>
  .app {
    --rail: 82px;
    display: flex;
    height: 100%;
    /* Phones draw under the clock and the camera. */
    padding: env(safe-area-inset-top) env(safe-area-inset-right) 0 env(safe-area-inset-left);
  }

  /* The menu keeps clear of the bottom edge by itself. */
  .busy {
    --rail: 0px;
    padding-bottom: env(safe-area-inset-bottom);
  }

  @media (max-width: 720px) {
    .app {
      flex-direction: column;
      /* The menu is at the bottom, also while there is no page yet. */
      justify-content: end;
    }
  }
</style>
