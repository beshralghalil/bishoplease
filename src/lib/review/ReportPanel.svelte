<script lang="ts">
  import type { Color } from '../api';
  import { getDesk } from '../desk.svelte';
  import { moveNumber, showSan } from '../moves/notation';
  import { settings } from '../settings/settings.svelte';
  import Graph from './Graph.svelte';
  import { LABELS, LIMITS, type Label } from './judge';

  const desk = getDesk();
  const { study, review } = desk;
  const { report, progress } = $derived(review);
  const SIDES: Color[] = ['white', 'black'];
  const COUNTED = Object.keys(LIMITS) as Label[];

  const seconds = $derived(Math.ceil((study.nodes.size * settings.values.reportTime) / 1000));
  const percent = (value: number | undefined) =>
    value === undefined ? '–' : `${value.toFixed(1)}%`;
  const mistakes = (color: Color) => report.counts[color].mistake + report.counts[color].blunder;
  /** Yours first, if this is your game. */
  const sides = $derived(desk.yourSide ? [desk.yourSide] : SIDES);
</script>

{#snippet graph(total: number)}
  <Graph
    moves={report.moves}
    {total}
    currentId={study.currentId}
    onselect={(id) => study.select(id)}
  />
{/snippet}

<section aria-label="Game report">
  {#if progress}
    <p role="status">Looking at move {progress.done} of {progress.total}…</p>
    <progress max={progress.total} value={progress.done} aria-label="Report"></progress>
    {@render graph(progress.total)}
    <button type="button" onclick={() => review.stop()}>Stop</button>
  {:else if review.isComplete}
    <table class="numbers">
      <thead>
        <tr>
          <td></td>
          {#each SIDES as side (side)}<th scope="col">{desk.nameOf(side)}</th>{/each}
        </tr>
      </thead>
      <tbody>
        <tr class="accuracy">
          <th scope="row">Accuracy</th>
          {#each SIDES as side (side)}<td>{percent(report.accuracy[side])}</td>{/each}
        </tr>
        {#each COUNTED as label (label)}
          <tr>
            <th scope="row">
              {label === 'inaccuracy' ? 'Inaccuracies' : `${LABELS[label].name}s`}
              <span class={label}>{LABELS[label].symbol}</span>
            </th>
            {#each SIDES as side (side)}<td>{report.counts[side][label]}</td>{/each}
          </tr>
        {/each}
      </tbody>
    </table>
    {@render graph(report.moves.length)}
    {#if report.moments.length}
      <h3>Moves that decided the game</h3>
      <ol>
        {#each report.moments as { node, verdict } (node.id)}
          {const { number, color } = $derived(moveNumber(node.fen))}
          <li>
            <button
              type="button"
              aria-current={node.id === study.currentId}
              onclick={() => study.select(node.id)}
            >
              <b>
                {number}{color === 'white' ? '.' : '…'}
                {showSan(node.san, settings.values.notation === 'symbols')}
              </b>
              {#if verdict}
                <span class={verdict.label}>{LABELS[verdict.label].name}</span>
                <span class="muted numbers drop">
                  {Math.round(verdict.before)}% to {Math.round(verdict.after)}%
                </span>
              {/if}
            </button>
          </li>
        {/each}
      </ol>
    {:else}
      <p>Nobody made a real mistake in this game.</p>
    {/if}
    <div class="actions">
      {#each sides as side (side)}
        {#if mistakes(side)}
          <button type="button" class="primary" onclick={() => desk.replayMistakes(side)}>
            Replay {side === desk.yourSide ? 'my' : `${side === 'white' ? 'White' : 'Black'}’s`}
            mistakes
          </button>
        {/if}
      {/each}
      <button type="button" onclick={() => desk.report(true)}>Analyse again</button>
    </div>
  {:else if review.isEmpty}
    <p class="muted">Play some moves or open a game, and its report appears here.</p>
  {:else}
    <p>
      Checks every move, finds the moments that decided the game, and lets you replay your mistakes.
      Takes about {seconds < 90 ? `${seconds} seconds` : `${Math.round(seconds / 60)} minutes`}.
    </p>
    <button type="button" class="primary" onclick={() => desk.report()}>Make a report</button>
  {/if}
</section>

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 14px 16px 16px;
  }

  progress {
    width: 100%;
    accent-color: var(--accent);
  }

  table {
    width: 100%;
    border-collapse: collapse;
  }

  th {
    padding: 3px 0;
    font-weight: 400;
    text-align: left;
  }

  td,
  thead th {
    max-width: 112px;
    padding-left: 10px;
    overflow: hidden;
    text-align: right;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  thead th,
  .accuracy {
    font-weight: 650;
  }

  .accuracy td {
    font-size: 1.125rem;
  }

  h3 {
    font-size: 0.9375rem;
  }

  li button {
    display: flex;
    gap: 8px;
    align-items: baseline;
    width: 100%;
    padding: 5px 8px;
    text-align: left;
    background: none;
    border-color: transparent;
  }

  li button[aria-current='true'] {
    background: var(--accent-soft);
  }

  .drop {
    margin-left: auto;
    font-size: 0.875rem;
  }

  .inaccuracy {
    color: var(--inaccuracy);
  }

  .mistake {
    color: var(--mistake);
  }

  .blunder {
    color: var(--blunder);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
</style>
