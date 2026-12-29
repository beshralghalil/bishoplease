<script lang="ts">
  import type { Color } from '../api';
  import { getDesk } from '../desk.svelte';
  import { t } from '../language/language.svelte';
  import { moveNumber } from '../moves/notation';
  import San from '../moves/San.svelte';
  import { settings } from '../settings/settings.svelte';
  import { describeResult } from '../play/endings';
  import Badge from './Badge.svelte';
  import Graph from './Graph.svelte';
  import { ALL_LABELS, isBlunt, LABELS } from './judge';

  const desk = getDesk();
  const { study, review } = desk;
  const { report, progress } = $derived(review);
  const SIDES: Color[] = ['white', 'black'];

  const seconds = $derived(Math.ceil((study.nodes.size * settings.values.reportTime) / 1000));
  const result = $derived(describeResult(study.headers, study.ending));
  const percent = (value: number | undefined) => (value === undefined ? '–' : value.toFixed(1));
  const mistakes = (color: Color) =>
    report.moments.filter(
      ({ color: mover, verdict }) => mover === color && verdict && isBlunt(verdict.label),
    ).length;
  /** Yours first, if this is your game. */
  const sides = $derived(desk.yourSide ? [desk.yourSide] : SIDES);
</script>

{#snippet graph(total: number)}
  <Graph
    moves={report.moves}
    {total}
    currentId={study.currentId}
    onselect={(id) => study.select(id, false)}
  />
{/snippet}

<section aria-label={t('Game review')}>
  {#if progress}
    <p role="status">
      {t('Looking at move {done} of {total}…', { done: progress.done, total: progress.total })}
    </p>
    <progress max={progress.total} value={progress.done} aria-label={t('Review')}></progress>
    {@render graph(progress.total)}
    <button type="button" onclick={() => review.stop()}>{t('Stop')}</button>
  {:else if review.isComplete}
    {#if result}<p><b>{result}</b></p>{/if}
    {@render graph(report.moves.length)}
    <table class="numbers">
      <thead>
        <tr>
          <th scope="col">{desk.nameOf('white')}</th>
          <td></td>
          <th scope="col">{desk.nameOf('black')}</th>
        </tr>
      </thead>
      <tbody>
        <tr class="accuracy">
          <td><span class="white">{percent(report.accuracy.white)}</span></td>
          <th scope="row">{t('Accuracy')}</th>
          <td><span class="black">{percent(report.accuracy.black)}</span></td>
        </tr>
        {#each ALL_LABELS as label (label)}
          {const { white, black } = $derived(report.counts)}
          <tr style:color={white[label] + black[label] ? `var(--${label})` : 'var(--muted)'}>
            <td>{white[label]}</td>
            <th scope="row"><Badge {label} isSilent />{t(LABELS[label].name)}</th>
            <td>{black[label]}</td>
          </tr>
        {/each}
      </tbody>
    </table>
    <div class="actions">
      {#if report.moments.length}
        <button type="button" class="primary" onclick={() => desk.toNextMoment(true)}>
          {t('Go through the key moves')}
        </button>
      {/if}
      {#each sides as side (side)}
        {#if mistakes(side)}
          <button type="button" onclick={() => desk.replayMistakes(side)}>
            {side === desk.yourSide
              ? t('Replay my mistakes')
              : t(side === 'white' ? 'Replay White’s mistakes' : 'Replay Black’s mistakes')}
          </button>
        {/if}
      {/each}
      <button type="button" onclick={() => desk.report(true)}>{t('Review again')}</button>
    </div>
    {#if report.moments.length}
      <h3>{t('Key moves')}</h3>
      <ol>
        {#each report.moments as { node, color, verdict } (node.id)}
          <li>
            <button
              type="button"
              aria-current={node.id === study.currentId}
              onclick={() => study.select(node.id)}
            >
              {#if verdict}<Badge label={verdict.label} isSilent />{/if}
              <b>
                {moveNumber(node.fen).number}{color === 'white' ? '.' : '…'}
                <San san={node.san} {color} />
              </b>
              {#if verdict}
                <span style:color="var(--{verdict.label})">{t(LABELS[verdict.label].name)}</span>
                {#if verdict.drop >= 1}
                  <span class="muted numbers drop">
                    {t('{before} to {after}', {
                      before: `${Math.round(verdict.before)}%`,
                      after: `${Math.round(verdict.after)}%`,
                    })}
                  </span>
                {/if}
              {/if}
            </button>
          </li>
        {/each}
      </ol>
    {/if}
  {:else if review.isEmpty}
    <p class="muted">{t('Play some moves or open a game to review it.')}</p>
  {:else}
    <p>
      {seconds < 90
        ? t('Takes about {n} seconds.', { n: seconds })
        : t('Takes about {n} minutes.', { n: Math.round(seconds / 60) })}
    </p>
    <button type="button" class="primary" onclick={() => desk.report()}>
      {t('Review the game')}
    </button>
  {/if}
</section>

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 14px;
  }

  progress {
    width: 100%;
    accent-color: var(--accent);
  }

  table {
    width: 100%;
    table-layout: fixed;
    border-collapse: collapse;
  }

  td,
  th {
    padding: 2px 0;
    font-weight: 650;
    text-align: center;
  }

  thead th {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  thead td {
    width: 44%;
  }

  tbody th {
    font-weight: 500;
  }

  tbody tr:not(.accuracy) th {
    display: flex;
    gap: 8px;
    align-items: center;
    padding-inline-start: 18%;
  }

  .accuracy > * {
    padding-bottom: 8px;
  }

  .accuracy span {
    display: inline-block;
    min-width: 4rem;
    padding: 3px 10px;
    font-size: 1.125rem;
    border: 1px solid var(--border);
    border-radius: 6px;
  }

  .white {
    color: var(--on-white-side);
    background: var(--white-side);
  }

  .black {
    color: var(--on-black-side);
    background: var(--black-side);
  }

  h3 {
    font-size: 0.9375rem;
  }

  li button {
    display: flex;
    gap: 8px;
    align-items: center;
    width: 100%;
    padding: 5px 8px;
    text-align: start;
    background: none;
    border-color: transparent;
  }

  li button[aria-current='true'] {
    background: var(--accent-soft);
  }

  .drop {
    margin-inline-start: auto;
    font-size: 0.875rem;
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
</style>
