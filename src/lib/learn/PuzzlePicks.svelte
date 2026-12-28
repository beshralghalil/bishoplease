<script lang="ts">
  import * as api from '../api';
  import MiniBoard from '../board/MiniBoard.svelte';
  import { getDesk } from '../desk.svelte';
  import { t } from '../language/language.svelte';
  import { settings } from '../settings/settings.svelte';
  import { firstFen, puzzleRating } from '../train/plan';
  import { puzzles } from '../train/puzzles.svelte';
  import SprintPicks from '../train/SprintPicks.svelte';
  import { themeNames } from '../train/themes';
  import { Lookup } from '../ui/lookup.svelte';
  import TaskBar from '../ui/TaskBar.svelte';

  const desk = getDesk();
  const SHOWN = 3;
  /** The ones most people look for. */
  const POPULAR = ['mateIn1', 'mateIn2', 'fork', 'pin', 'hangingPiece', 'sacrifice', 'endgame'];

  const totals = new Lookup(() => puzzles.version, api.trainingTotals);
  const picks = new Lookup(
    () => (totals.answer?.puzzles ? puzzleRating(settings.values) : undefined),
    (rating) => api.themePuzzles([], rating, SHOWN),
  );
</script>

<section aria-labelledby="puzzles">
  <h2 id="puzzles">{t('Puzzles at your level')}</h2>
  {#if totals.answer?.puzzles}
    <ul class="boards">
      {#each picks.answer ?? [] as puzzle (puzzle.key)}
        <li>
          <button type="button" onclick={() => desk.puzzles([], [puzzle])}>
            <MiniBoard fen={firstFen(puzzle)} orientation={puzzle.side} />
            <b>{t(puzzle.side === 'white' ? 'White to move' : 'Black to move')}</b>
            {#if puzzle.rating}<small class="muted numbers">
                {t('Rated {rating}.', { rating: String(puzzle.rating) })}
              </small>{/if}
          </button>
        </li>
      {/each}
    </ul>
    <div class="row">
      {#each POPULAR as theme (theme)}
        <button type="button" class="theme" onclick={() => desk.puzzles([theme])}>
          {themeNames([theme])[0]}
        </button>
      {/each}
      <button type="button" class="link" onclick={() => desk.learn('puzzles')}>
        {t('All themes')}
      </button>
    </div>
    {#if totals.answer.failed}
      <div class="row">
        <button type="button" onclick={() => desk.practise('puzzle')}>
          {t('Try the {n} failed ones again', { n: totals.answer.failed })}
        </button>
      </div>
    {/if}
  {:else if totals.answer}
    <p>{t('300,000 puzzles from real games. They work offline.')}</p>
    <div class="row">
      {#if puzzles.task}
        <TaskBar task={puzzles.task} />
      {:else}
        <button type="button" class="primary" onclick={() => puzzles.install()}>
          {t('Get the puzzles (30 MB)')}
        </button>
      {/if}
    </div>
  {/if}
</section>
{#if totals.answer?.puzzles}<SprintPicks />{/if}

<style>
  .boards {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 16px;
  }

  .boards button {
    display: grid;
    gap: 2px;
    width: 100%;
    padding: 0;
    text-align: start;
    background: none;
    border: 0;
  }

  .boards button :global(.board) {
    margin-bottom: 6px;
  }

  .boards button:hover b {
    color: var(--accent);
  }

  .theme {
    padding: 4px 12px;
    font-size: 0.875rem;
    border-radius: 999px;
  }

  @media (max-width: 520px) {
    .boards {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
  }
</style>
