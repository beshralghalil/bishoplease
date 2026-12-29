<script lang="ts">
  import type { Color, EngineLine, Ending } from '../api';
  import { t } from '../language/language.svelte';
  import { wheelSteps } from '../board/wheel';
  import ScoreChip from '../map/ScoreChip.svelte';
  import { moveNumber, turnOf } from '../moves/notation';
  import San from '../moves/San.svelte';
  import { describeEnding } from '../play/endings';
  import { settings } from '../settings/settings.svelte';
  import { Lookup } from '../ui/lookup.svelte';
  import type { Analysis } from './analysis.svelte';
  import { CLOUDS } from './clouds';
  import type { Peek } from './peek.svelte';

  interface Props {
    analysis: Analysis;
    /** The position on the board. */
    fen: string;
    ending: Ending | null | undefined;
    /** Only the best line, without numbers about the search. */
    isSimple: boolean;
    peek: Peek;
    onplay: (moves: string[]) => void;
    /** Keeps a line without going there. */
    onadd: (moves: string[]) => void;
    onsetup: () => void;
  }

  let { analysis, fen, ending, isSimple, peek, onplay, onadd, onsetup }: Props = $props();

  const isOn = $derived(settings.values.engineOn);
  const isThreat = $derived(analysis.active !== undefined && settings.values.threat);
  const hasPlan = $derived(settings.values.plan);
  const hasArrow = $derived(settings.values.engineArrows);
  const thinking = $derived(analysis.thinking);
  const lines = $derived(thinking?.lines.slice(0, isSimple ? 1 : undefined) ?? []);
  const second = $derived(isSimple ? undefined : analysis.second);

  /** Without an installed engine there is no switch to turn it on. */
  const isAsking = $derived(!ending && !isThreat && (isOn || !analysis.active));
  /** So stepping through a game does not ask for every position on the way. */
  const CLOUD_DELAY = 300;
  const clouds = CLOUDS.map(({ id, setting, name }) => ({
    id,
    name,
    isShown: () => isAsking && settings.values[setting],
    lookup: new Lookup(
      () => (isAsking && settings.values[setting] ? fen : undefined),
      async (asked) => ({ fen: asked, known: await analysis.askCloud(id, asked) }),
      CLOUD_DELAY,
    ),
  }));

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

  const wheel = wheelSteps();
  /** Where the mouse was when it last scrolled. */
  let scrolledAt = '';
  const placeOf = ({ clientX, clientY }: MouseEvent) => `${clientX} ${clientY}`;

  function point(
    event: PointerEvent,
    list: string,
    lines: EngineLine[],
    line: number,
    step: number,
  ) {
    if (event.pointerType === 'touch' || isThreat || !settings.values.linePreview) return;
    // Scrolling moves the line under a mouse that stands still.
    if (placeOf(event) === scrolledAt) return;
    peek.hold({ list, fen, lines, line, step });
  }

  function scroll(event: WheelEvent) {
    if (!peek.held || event.ctrlKey) return;
    event.preventDefault();
    scrolledAt = placeOf(event);
    const by = wheel(event);
    if (by) peek.turn(by);
  }

  /** Keeps the move that is shown in sight. */
  const follow = (step: number | undefined) => (line: HTMLElement) => {
    const move = line.children[Math.max(step ?? 0, 0)];
    if (!(move instanceof HTMLElement)) return;
    const end = move.offsetLeft - line.offsetLeft + move.offsetWidth;
    line.scrollLeft = step === undefined ? 0 : end - line.clientWidth;
  };

  function toggle() {
    const isStopped = !analysis.isRunning;
    settings.set('engineOn', isStopped || !isOn);
    if (isStopped) void analysis.start();
  }
</script>

<section class="panel" aria-label={t('Engine')}>
  <header>
    <h2>{analysis.active?.name ?? t('Engine')}</h2>
    {#if analysis.active}
      {#if !isSimple}<button
          type="button"
          class="quiet"
          aria-pressed={isThreat}
          title={t('What the other side would do now (T)')}
          onclick={() => settings.set('threat', !isThreat)}
        >
          {t('Threat')}
        </button>{/if}
      <button
        type="button"
        class="quiet"
        aria-pressed={hasArrow}
        title={t('Show the best move on the board')}
        onclick={() => settings.set('engineArrows', !hasArrow)}
      >
        {t('Arrow')}
      </button>
      {#if !isSimple}<button
          type="button"
          class="quiet"
          aria-pressed={hasPlan}
          title={t('Show where the pieces want to go')}
          onclick={() => settings.set('plan', !hasPlan)}
        >
          {t('Plan')}
        </button>{/if}
      <label>
        <input
          type="checkbox"
          role="switch"
          checked={isOn && analysis.isRunning}
          onchange={toggle}
        />
        {t('On')}
      </label>
    {/if}
  </header>

  {#if !analysis.active}
    <p>
      {t('No engine installed.')}
      <button type="button" onclick={onsetup}>{t('Install one')}</button>
    </p>
  {:else if ending}
    <p>{describeEnding(ending)}</p>
  {:else if !isOn || !analysis.isRunning}
    <p class="muted">{t('The engine is off.')}</p>
  {:else}
    {#if !isSimple}<p class="muted numbers">
        {#if thinking}
          {isThreat ? t('Threat, depth') : t('Depth')}
          {thinking.depth}{analysis.isFinished
            ? t(', finished')
            : t(', {speed} million positions per second', {
                speed: (thinking.nps / 1_000_000).toFixed(1),
              })}
        {:else}
          {t('Thinking…')}
        {/if}
      </p>{/if}
    {@render ranked('own', thinking?.fen ?? '', lines)}
    {#if second?.active}
      <h3>
        {second.active.name}
        {#if second.thinking}
          <span class="muted numbers">{t('Depth {depth}', { depth: second.thinking.depth })}</span>
        {/if}
      </h3>
      {@render ranked('second', second.thinking?.fen ?? '', second.thinking?.lines ?? [])}
    {/if}
  {/if}
  {#each clouds.filter(({ isShown }) => isShown()) as { id, name, lookup } (id)}
    {const answer = $derived(lookup.answer?.fen === fen ? lookup.answer : undefined)}
    <h3>
      {name}
      {#if answer?.known?.depth}
        <span class="muted numbers">{t('Depth {depth}', { depth: answer.known.depth })}</span>
      {/if}
    </h3>
    {#if answer?.known}
      {@render ranked(id, fen, answer.known.lines.slice(0, isSimple ? 1 : undefined))}
    {:else}
      <p class="muted">
        {lookup.problem ?? (answer ? t('It does not know this position.') : t('Asking…'))}
      </p>
    {/if}
  {/each}
</section>

{#snippet ranked(list: string, from: string, newest: EngineLine[])}
  {const held = $derived(peek.held?.list === list ? peek.held : undefined)}
  {const lines = $derived(held?.lines ?? newest)}
  <ol
    dir="ltr"
    class={{ simple: isSimple }}
    onpointerleave={peek.letGo}
    onwheel={scroll}
    {@attach () => peek.letGo}
  >
    {#each lines as line, index (index)}
      {const shown = $derived(held?.line === index ? held.step : undefined)}
      <li>
        {#if settings.values.evalStyle === 'chances' && line.chances}
          <span class="chances numbers" title={t('White wins, draw, Black wins')}>
            {line.chances.map((share) => Math.round(share / 10)).join('/')}
          </span>
        {:else}
          <ScoreChip score={line.score} />
        {/if}
        <span class="line" {@attach follow(shown)}>
          {#each numbered(held?.fen ?? from, line.san) as { label, san, color }, step (step)}
            <button
              type="button"
              class={{ now: step === shown }}
              tabindex={step === 0 ? 0 : -1}
              disabled={isThreat}
              onclick={() => onplay(line.moves.slice(0, step + 1))}
              onpointerenter={(event) => point(event, list, lines, index, step)}
              onmousedown={(event) => {
                if (event.button !== 1) return;
                // Windows would start to scroll.
                event.preventDefault();
                onadd(line.moves);
              }}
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
      margin-inline-start: auto;
    }

    header {
      flex-wrap: wrap;
      gap: 2px;
    }

    header button {
      padding-inline: 6px;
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

  .line .now,
  .line button:hover:not(:disabled) {
    color: var(--accent);
    background: var(--accent-soft);
  }
</style>
