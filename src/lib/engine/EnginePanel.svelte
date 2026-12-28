<script lang="ts">
  import type { Color, EngineLine, Ending } from '../api';
  import ScoreChip from '../map/ScoreChip.svelte';
  import { moveNumber, turnOf } from '../moves/notation';
  import San from '../moves/San.svelte';
  import { describeEnding } from '../play/endings';
  import { settings } from '../settings/settings.svelte';
  import type { Analysis } from './analysis.svelte';

  interface Props {
    analysis: Analysis;
    ending: Ending | null | undefined;
    /** Only the best line, without numbers about the search. */
    isSimple: boolean;
    onplay: (moves: string[]) => void;
    onsetup: () => void;
  }

  let { analysis, ending, isSimple, onplay, onsetup }: Props = $props();

  const isOn = $derived(settings.values.engineOn);
  const isThreat = $derived(settings.values.threat);
  const hasPlan = $derived(settings.values.plan);
  const hasArrow = $derived(settings.values.engineArrows);
  const thinking = $derived(analysis.thinking);
  const lines = $derived(thinking?.lines.slice(0, isSimple ? 1 : undefined) ?? []);
  const second = $derived(isSimple ? undefined : analysis.second);

  /** Adds move numbers, starting from the analysed position. */
  function numbered(fen: string, line: string[]): { label: string; san: string; color: Color }[] {
    const last = moveNumber(fen);
    let number = last.color === 'black' ? last.number + 1 : last.number;
    let isWhite = turnOf(fen) === 'white';
    return line.map((san, index) => {
      const color = isWhite ? 'white' : 'black';
      const label = isWhite ? `${number}. ` : index === 0 ? `${number}… ` : '';
      if (!isWhite) number += 1;
      isWhite = !isWhite;
      return { label, san, color };
    });
  }

  function toggle() {
    const isStopped = !analysis.isRunning;
    settings.set('engineOn', isStopped || !isOn);
    if (isStopped) void analysis.start();
  }
</script>

<section class="panel" aria-label="Engine">
  <header>
    <h2>{analysis.active?.name ?? 'Engine'}</h2>
    {#if analysis.active}
      {#if !isSimple}<button
          type="button"
          class="quiet"
          aria-pressed={isThreat}
          title="What the other side would do now (T)"
          onclick={() => settings.set('threat', !isThreat)}
        >
          Threat
        </button>{/if}
      <button
        type="button"
        class="quiet"
        aria-pressed={hasArrow}
        title="Show the best move on the board"
        onclick={() => settings.set('engineArrows', !hasArrow)}
      >
        Arrow
      </button>
      {#if !isSimple}<button
          type="button"
          class="quiet"
          aria-pressed={hasPlan}
          title="Show where the pieces want to go"
          onclick={() => settings.set('plan', !hasPlan)}
        >
          Plan
        </button>{/if}
      <label>
        <input
          type="checkbox"
          role="switch"
          checked={isOn && analysis.isRunning}
          onchange={toggle}
        />
        On
      </label>
    {/if}
  </header>

  {#if !analysis.active}
    <p>No engine yet. <button type="button" onclick={onsetup}>Install one</button></p>
  {:else if ending}
    <p>{describeEnding(ending)}</p>
  {:else if !isOn || !analysis.isRunning}
    <p class="muted">The engine is off.</p>
  {:else}
    {#if !isSimple}<p class="muted numbers">
        {#if thinking}
          {isThreat ? 'Threat, depth' : 'Depth'}
          {thinking.depth}{#if analysis.isFromCloud}, from Lichess{:else if analysis.isFinished},
            finished{:else}, {(thinking.nps / 1_000_000).toFixed(1)} million positions per second{/if}
        {:else}
          Thinking…
        {/if}
      </p>{/if}
    {@render ranked(thinking?.fen ?? '', lines)}
    {#if second?.active}
      <h3>
        {second.active.name}
        {#if second.thinking}
          <span class="muted numbers">Depth {second.thinking.depth}</span>
        {/if}
      </h3>
      {@render ranked(second.thinking?.fen ?? '', second.thinking?.lines ?? [])}
    {/if}
  {/if}
</section>

{#snippet ranked(fen: string, lines: EngineLine[])}
  <ol class={{ simple: isSimple }}>
    {#each lines as line, index (index)}
      <li>
        {#if settings.values.evalStyle === 'chances' && line.chances}
          <span class="chances numbers" title="White wins, draw, Black wins">
            {line.chances.map((share) => Math.round(share / 10)).join('/')}
          </span>
        {:else}
          <ScoreChip score={line.score} />
        {/if}
        <span class="line">
          {#each numbered(fen, line.san) as { label, san, color }, step (step)}
            <button
              type="button"
              tabindex={step === 0 ? 0 : -1}
              disabled={isThreat}
              onclick={() => onplay(line.moves.slice(0, step + 1))}
            >
              {label}<San {san} {color} />
            </button>
          {/each}
        </span>
      </li>
    {/each}
  </ol>
{/snippet}

<style>
  section {
    container-type: inline-size;
    padding: 10px 16px 12px;
  }

  header {
    display: flex;
    gap: 8px;
    align-items: center;
  }

  h2 {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  h3 {
    padding-block: 8px 2px;
    font-size: 0.875rem;
    font-weight: 600;
  }

  h3 span {
    font-weight: 400;
  }

  /* One letter of the name helps nobody. */
  @container (width < 340px) {
    header h2 {
      display: none;
    }

    header label {
      margin-left: auto;
    }
  }

  label {
    display: flex;
    gap: 6px;
    align-items: center;
    cursor: pointer;
  }

  header button {
    padding: 2px 10px;
  }

  p {
    padding-block: 2px 6px;
    font-size: 0.875rem;
  }

  ol {
    /* Room for three lines, so the page does not jump while the engine starts. */
    min-height: 90px;
  }

  .simple {
    min-height: 30px;
  }

  li {
    display: flex;
    gap: 6px;
    align-items: center;
    height: 30px;
  }

  .chances {
    flex: none;
    font-size: 0.8125rem;
    font-weight: 600;
  }

  .line {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .line button {
    padding: 1px 3px;
    background: none;
    border: 0;
    opacity: 1;
  }

  .line button:hover:not(:disabled) {
    color: var(--accent);
    background: var(--accent-soft);
  }
</style>
