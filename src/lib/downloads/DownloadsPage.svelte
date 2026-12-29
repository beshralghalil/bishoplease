<script lang="ts">
  import * as api from '../api';
  import { getDesk, type DownloadsTab } from '../desk.svelte';
  import { book, BOOK_ABOUT } from '../learn/book.svelte';
  import ModelRow from '../picture/ModelRow.svelte';
  import { photos, sheets } from '../picture/models.svelte';
  import { puzzles } from '../train/puzzles.svelte';
  import { Lookup } from '../ui/lookup.svelte';
  import Row from '../ui/Row.svelte';
  import TaskBar from '../ui/TaskBar.svelte';
  import { tasks } from '../ui/tasks.svelte';
  import Tabs from '../ui/Tabs.svelte';
  import Databases from './Databases.svelte';

  const desk = getDesk();
  const TABS: { id: DownloadsTab; label: string }[] = [
    { id: 'databases', label: 'Databases' },
    { id: 'openings', label: 'Openings' },
    { id: 'puzzles', label: 'Puzzles' },
    { id: 'pictures', label: 'Pictures' },
  ];
  const totals = new Lookup(() => puzzles.version, api.trainingTotals);
  const count = $derived(totals.answer?.puzzles ?? 0);
</script>

<main class="page">
  <h1>Downloads</h1>
  {#if tasks.downloads.length}
    <section class="panel running" aria-label="Running now">
      {#each tasks.downloads as task (task.id)}<TaskBar {task} isTitled />{/each}
    </section>
  {/if}
  <div class="tabs">
    <Tabs label="Kind" tabs={TABS} controls="downloads" bind:value={desk.downloadsTab} />
  </div>
  <div class="content" id="downloads" role="tabpanel" aria-labelledby="tab-{desk.downloadsTab}">
    {#if desk.downloadsTab === 'databases'}
      <Databases />
    {:else if desk.downloadsTab === 'openings'}
      <ul>
        <Row title="Opening book" about="{BOOK_ABOUT} About 6 MB." task={book.task}>
          {#if book.isInstalled}
            <b class="on">Installed</b>
            <button type="button" onclick={() => book.install()}>Get the newest</button>
            <button type="button" onclick={() => desk.learn('openings')}>Learn openings</button>
          {:else}
            <button type="button" class="primary" onclick={() => book.install()}>Get</button>
          {/if}
        </Row>
      </ul>
    {:else if desk.downloadsTab === 'pictures'}
      <p>Screenshots need no download.</p>
      <ul>
        <ModelRow model={photos} />
        <ModelRow model={sheets} />
      </ul>
    {:else}
      <ul>
        <Row
          title="Lichess puzzles"
          about={count
            ? `${count.toLocaleString()} puzzles, ready to use offline.`
            : '300,000 puzzles from real games, sorted by theme and rating (CC0). 30 MB.'}
          task={puzzles.task}
        >
          {#if count}
            <b class="on">Installed</b>
            <button type="button" onclick={() => desk.learn('puzzles')}>Solve puzzles</button>
          {:else if totals.answer}
            <button type="button" class="primary" onclick={() => puzzles.install()}>Get</button>
          {/if}
        </Row>
      </ul>
    {/if}
  </div>
</main>

<style>
  .tabs {
    max-width: 720px;
  }

  .running {
    display: grid;
    gap: 14px;
    max-width: 860px;
    padding: 14px 18px;
  }

  .content {
    display: grid;
    gap: 32px;
    max-width: 860px;
  }

  .content :global(section) {
    display: grid;
    gap: 10px;
  }

  .content :global(section > p) {
    max-width: 68ch;
  }
</style>
