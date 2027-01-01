<script lang="ts">
  import { t } from '../language/language.svelte';
  import { untrack } from 'svelte';
  import type { Color, MoveNode } from '../api';
  import MiniBoard from '../board/MiniBoard.svelte';
  import { getDesk } from '../desk.svelte';
  import { moveNumber, symbolText } from '../moves/notation';
  import San from '../moves/San.svelte';
  import Badge from '../review/Badge.svelte';
  import { LABELS } from '../review/judge';
  import type { Review } from '../review/review.svelte';
  import { settings } from '../settings/settings.svelte';
  import type { Study } from '../study.svelte';
  import Icon from '../ui/Icon.svelte';
  import IconButton from '../ui/IconButton.svelte';
  import TaskBar from '../ui/TaskBar.svelte';
  import { tasks } from '../ui/tasks.svelte';
  import type { Dot } from './graph';
  import CompareDialog from './CompareDialog.svelte';
  import { lineScore, splitOf } from './lines';
  import ScoreChip from './ScoreChip.svelte';
  import { MapView } from './view.svelte';

  let { study, review, orientation }: { study: Study; review: Review; orientation: Color } =
    $props();

  const desk = getDesk();
  const growing = $derived(tasks.of('grow'));

  // One map per study, for as long as it is on screen.
  // svelte-ignore state_referenced_locally
  const view = new MapView(study, review);

  const PREVIEW_DELAY = 250;
  const PREVIEW_SIZE = 200;
  /** Pixels at the normal text size. */
  const ROWS = { tight: 28, normal: 34, wide: 42 };
  const LANE = 86;
  const NAMED_LANE = 190;
  /** A move without its text, one letter of it in bold, and the arrow that folds a line. */
  const MOVE = 48;
  const LETTER = 10;
  const ARROW = 18;
  const GUTTER = 38;
  /** From the left of a lane to the middle of its line. */
  const MIDDLE = 14;
  /** Rows drawn above and below what you see. */
  const SPARE = 5;
  /** Pixels drawn left and right of it. */
  const SPARE_WIDTH = 90;

  let naming = $state(false);
  let comparing = $state(false);
  let isPanning = $state(false);
  let preview = $state.raw<{ node: MoveNode; x: number; y: number }>();
  let timer: ReturnType<typeof setTimeout> | undefined;
  let scrolled = $state(0);
  let height = $state(0);
  let scrolledAcross = $state(0);
  let width = $state(0);
  let list: HTMLElement | undefined = $state();

  const { values } = $derived(settings);
  const isEmpty = $derived(study.nodes.size <= 1);
  /** What the name button names: the side line you are in, or this move. */
  const named = $derived(study.branch ?? study.current);
  const showsAll = $derived(values.mapOpen === 'all');

  const scale = $derived(values.textSize / 100);
  const step = $derived(ROWS[values.mapSpacing] * scale);
  const { rows, lanes } = $derived(view.graph);
  const isFoldable = (id: number) => view.isOpen(id) && view.count(id) > 1;
  function widthOf(node: MoveNode, hasArrow: boolean): number {
    if (node.name) return NAMED_LANE;
    const text = node.san + node.symbols.map(symbolText).join('');
    const isNoted = values.mapComments && node.comment;
    return MOVE + (text.length + (isNoted ? 2 : 0)) * LETTER + (hasArrow ? ARROW : 0);
  }

  /** Where each lane starts. Each is as wide as its longest move needs. */
  const lefts = $derived.by(() => {
    const widths = Array.from({ length: lanes }, () => LANE);
    for (const { node, lane, isBranch } of rows.flatMap(({ dots }) => dots)) {
      const width = widthOf(node, isBranch && isFoldable(node.id));
      widths[lane] = Math.max(widths[lane]!, width);
    }
    const lefts = [GUTTER * scale];
    for (let lane = 0; lane < lanes; lane++) {
      lefts.push(lefts[lane]! + widths[lane]! * scale);
    }
    return lefts;
  });
  const first = $derived(Math.max(0, Math.floor(scrolled / step) - SPARE));
  const last = $derived(Math.ceil((scrolled + height) / step) + SPARE);
  const firstLane = $derived(
    lefts.findLastIndex((left) => left <= Math.max(lefts[0]!, scrolledAcross - SPARE_WIDTH)),
  );
  const lastLane = $derived(
    lefts.findLastIndex((left) => left <= scrolledAcross + width + SPARE_WIDTH),
  );
  const isInView = ({ lane }: { lane: number }) => lane >= firstLane && lane <= lastLane;
  const visible = $derived(rows.slice(first, last));
  // The outer lanes first, so the shorter connections lie on top.
  const dots = $derived(
    visible
      .flatMap(({ dots }) => dots)
      .filter(({ lane, from }) => lane >= firstLane && (from?.lane ?? lane) <= lastLane)
      .sort((a, b) => b.lane - a.lane || a.row - b.row),
  );

  const x = (lane: number) => (lefts[lane] ?? 0) + MIDDLE * scale;
  const y = (row: number) => (row + 0.5) * step;

  /** Down, and to the side between two rows. */
  function connect({ from, lane, row }: Dot): string {
    if (!from) return '';
    const [x1, x2, y1, y2] = [x(from.lane), x(lane), y(from.row), y(row)];
    if (x1 === x2) return `M${x1} ${y1}V${y2}`;
    const [turn, bend] = [y2 - step / 2, step / 2.4];
    return `M${x1} ${y1}V${turn - bend}Q${x1} ${turn} ${x1 + bend} ${turn}H${x2 - bend}Q${x2} ${turn} ${x2} ${turn + bend}V${y2}`;
  }

  const labelOf = (node: MoveNode) => (view.hints.has(node.id) ? 'best' : review.labelOf(node));

  function choose(id: number) {
    const hint = view.hints.get(id);
    if (!hint) return study.select(id);
    return study.edit([{ kind: 'play', node: hint.from, moves: [hint.uci] }]);
  }

  function twinOf(node: MoveNode): MoveNode | undefined {
    return values.joinLines && node.twin !== null ? study.nodes.get(node.twin) : undefined;
  }

  // Keeps the move you are at in sight.
  $effect(() => {
    const row = rows.findIndex(({ dots }) => dots.some(({ node }) => node.id === study.currentId));
    if (!list || row < 0 || !values.mapFollow) return;
    const { lane } = rows[row]!.dots.find(({ node }) => node.id === study.currentId)!;
    const [top, left] = [y(row), lefts[lane]!];
    untrack(() => {
      const { scrollTop, scrollLeft, clientHeight, clientWidth } = list!;
      const margin = Math.min(step * 2.5, clientHeight / 3);
      const isHigh = top - margin < scrollTop;
      const isLow = top + margin > scrollTop + clientHeight;
      if (isHigh || isLow) list!.scrollTop = isHigh ? top - margin : top + margin - clientHeight;
      const isOutside = left < scrollLeft + GUTTER || lefts[lane + 1]! > scrollLeft + clientWidth;
      if (isOutside) list!.scrollLeft = left - clientWidth / 2;
    });
  });

  function point(event: PointerEvent) {
    const target = event.target instanceof Element ? event.target.closest('[data-move]') : null;
    hidePreview();
    const node = study.nodes.get(Number(target?.getAttribute('data-move') ?? -1));
    if (!target || !node || !values.mapPreview || event.pointerType === 'touch') return;
    timer = setTimeout(() => {
      const { left, bottom, top } = target.getBoundingClientRect();
      const fits = bottom + PREVIEW_SIZE + 40 < innerHeight;
      preview = {
        node,
        x: Math.min(left, innerWidth - PREVIEW_SIZE - 16),
        y: fits ? bottom + 6 : top - PREVIEW_SIZE - 40,
      };
    }, PREVIEW_DELAY);
  }

  function hidePreview() {
    clearTimeout(timer);
    preview = undefined;
  }

  /** The middle button drags the map. */
  function pan(event: PointerEvent & { currentTarget: HTMLElement }) {
    if (event.button !== 1) return;
    const { currentTarget: map, pointerId, clientX, clientY } = event;
    const { scrollLeft, scrollTop } = map;
    hidePreview();
    isPanning = true;
    map.setPointerCapture(pointerId);
    map.onpointermove = ({ clientX: x, clientY: y }) =>
      map.scrollTo(scrollLeft + clientX - x, scrollTop + clientY - y);
    map.onlostpointercapture = () => {
      map.onpointermove = null;
      isPanning = false;
    };
  }

  function rename(event: SubmitEvent) {
    event.preventDefault();
    const text = new FormData(event.currentTarget as HTMLFormElement).get('name');
    if (named) void study.rename(named.id, String(text));
    naming = false;
  }

  function toggleAll() {
    view.reset();
    settings.set('mapOpen', showsAll ? 'current' : 'all');
  }

  const focus = (input: HTMLInputElement) => input.select();
</script>

<section aria-label={t('Analysis map')}>
  <header>
    <button type="button" class="quiet all" aria-pressed={showsAll} onclick={toggleAll}>
      {t('Unfold all')}
    </button>
    <button
      type="button"
      class="quiet all explore"
      title={t(
        'Adds the best moves for {side} from here on, and what players rated {rating} reply',
        {
          side: t(orientation === 'white' ? 'White' : 'Black'),
          rating: String(values.yourRating),
        },
      )}
      disabled={growing !== undefined || review.progress !== undefined}
      onclick={() => desk.grow(orientation)}
    >
      {t('Explore')}
    </button>
    <IconButton
      icon="compare"
      label={t('Compare two lines')}
      disabled={!splitOf(study.nodes, study.currentId)}
      onclick={() => (comparing = true)}
    />
    <IconButton
      icon="name"
      label={study.branch ? t('Name this side line') : t('Name this move')}
      disabled={!study.currentId}
      onclick={() => (naming = !naming)}
    />
    <IconButton
      icon="promote"
      label={t('Make this the main line')}
      disabled={!study.branch}
      onclick={() => study.promote(study.currentId)}
    />
    <IconButton
      icon="trash"
      label={t('Delete from this move on')}
      shortcut="Delete"
      disabled={!study.currentId}
      onclick={() => study.delete(study.currentId)}
    />
  </header>
  {#if growing}<div class="growing"><TaskBar task={growing} isTitled /></div>{/if}
  {#if naming && named}
    <form onsubmit={rename}>
      <input
        type="text"
        name="name"
        maxlength="80"
        value={named.name}
        aria-label={t('Name for {san}', { san: named.san })}
        placeholder={t('Such as: Fried Liver Attack')}
        onkeydown={(event) => event.key === 'Escape' && (naming = false)}
        {@attach focus}
      />
      <button type="submit" class="primary">{t('Save name')}</button>
    </form>
  {/if}
  <!-- Only shows a picture of what is already in the text. -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div
    class={['lines', { panning: isPanning }]}
    dir={isEmpty ? undefined : 'ltr'}
    bind:this={list}
    bind:clientHeight={height}
    bind:clientWidth={width}
    onpointerover={point}
    onpointerleave={hidePreview}
    onpointerdown={pan}
    onmousedown={(event) => {
      // Or Windows scrolls by itself.
      if (event.button === 1) event.preventDefault();
    }}
    onscroll={(event) => {
      hidePreview();
      scrolled = event.currentTarget.scrollTop;
      scrolledAcross = event.currentTarget.scrollLeft;
    }}
    onclickcapture={hidePreview}
  >
    {#if isEmpty}
      <p class="muted">{t('Play a move, go back and try another.')}</p>
    {:else}
      <div
        class="graph"
        style:height="{rows.length * step}px"
        style:width="{lefts.at(-1)}px"
        style:--step="{step}px"
      >
        <svg aria-hidden="true" width={lefts.at(-1)} height={rows.length * step}>
          {#each dots as dot (dot.node.id)}
            {const label = $derived(dot.isAfterGap ? undefined : labelOf(dot.node))}
            <path
              class={{ path: study.path.has(dot.node.id), hint: view.hints.has(dot.node.id) }}
              style:stroke={label && `var(--${label})`}
              d={connect(dot)}
            />
          {/each}
        </svg>
        {#each visible as { number, dots, leaves, quiet }, index (first + index)}
          {const row = $derived(first + index)}
          <div class="row" style:top="{row * step}px">
            {#if number}<span class="number muted numbers">{number}</span>{/if}
            {#if quiet}
              <button
                type="button"
                class="quiet fold"
                tabindex="-1"
                style:left="{lefts[quiet.lane]}px"
                title={t('Show these moves')}
                onclick={() => view.openPlies(quiet.plies)}
              >
                <span aria-hidden="true">⋮</span>
                {t('{n} quiet moves', { n: Math.ceil(quiet.plies.length / 2) })}
              </button>
            {/if}
            {#each dots.filter(isInView) as { node, lane, isBranch } (node.id)}
              {const label = $derived(labelOf(node))}
              {const isCurrent = $derived(node.id === study.currentId)}
              <div
                class="dot"
                style:left="{lefts[lane]}px"
                style:max-width="{lefts[lane + 1]! - lefts[lane]!}px"
              >
                <button
                  type="button"
                  class={['move', { path: study.path.has(node.id), hint: view.hints.has(node.id) }]}
                  data-move={node.id}
                  aria-current={isCurrent}
                  tabindex={isCurrent ? 0 : -1}
                  title={view.hints.has(node.id)
                    ? t('The engine likes this more. Click to try it.')
                    : undefined}
                  onclick={() => choose(node.id)}
                >
                  <span class="mark">
                    {#if label}<Badge {label} isSilent />{:else}<i></i>{/if}
                  </span>
                  {#if node.parent === null}
                    {t('Start')}
                  {:else}
                    <span>
                      <San san={node.san} color={moveNumber(node.fen).color} />{node.symbols
                        .map(symbolText)
                        .join('')}
                    </span>
                    {#if label}<span class="visually-hidden">{t(LABELS[label].name)}</span>{/if}
                  {/if}
                  {#if values.mapComments && node.comment}
                    <span class="comment" title={node.comment}>✎</span>
                  {/if}
                  {#if node.name}<strong title={node.name}>{node.name}</strong>{/if}
                </button>
                {#if isBranch && isFoldable(node.id) && !study.path.has(node.id)}
                  <button
                    type="button"
                    class="quiet close"
                    tabindex="-1"
                    aria-label={t('Fold {name}', { name: node.name || node.san })}
                    title={t('Fold')}
                    onclick={() => view.toggle(node.id)}
                  >
                    <Icon name="down" />
                  </button>
                {/if}
              </div>
            {/each}
            {#each leaves.filter(isInView) as { last, lane, folded } (last.id)}
              {const twin = $derived(twinOf(last))}
              {const score = $derived(
                folded === undefined
                  ? (view.hints.get(last.id)?.score ?? study.scoreOf(last))
                  : lineScore(study.nodes, last.id, (node) => study.scoreOf(node)),
              )}
              <div class="leaf" style:left="{lefts[lane]}px">
                {#if folded !== undefined}
                  <button
                    type="button"
                    class="quiet more"
                    aria-label={t('Unfold {name}, {n} more moves', {
                      name: last.name || last.san,
                      n: view.count(folded) - 1,
                    })}
                    onclick={() => view.toggle(folded)}
                  >
                    +{view.count(folded) - 1}
                  </button>
                {/if}
                {#if twin}
                  <button
                    type="button"
                    class="quiet more"
                    title={t('Goes on there: same position')}
                    onclick={() => study.select(twin.id)}
                  >
                    = {moveNumber(twin.fen).number}{moveNumber(twin.fen).color === 'white'
                      ? '.'
                      : '…'}
                    {twin.san || t('Start')}
                  </button>
                {:else if score && values.mapScores}
                  <ScoreChip {score} />
                {/if}
              </div>
            {/each}
          </div>
        {/each}
      </div>
    {/if}
  </div>
</section>

{#if comparing}
  <CompareDialog {study} {review} {orientation} onclose={() => (comparing = false)} />
{/if}

{#if preview}
  <div
    class="preview"
    style:left="{preview.x}px"
    style:top="{preview.y}px"
    style:width="{PREVIEW_SIZE + 8}px"
  >
    <MiniBoard fen={preview.node.fen} {orientation} />
    {#if preview.node.comment}<p>{preview.node.comment}</p>{/if}
  </div>
{/if}

<style>
  section {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
  }

  header {
    display: flex;
    flex-wrap: wrap;
    gap: 2px;
    align-items: center;
    padding: 4px 6px;
  }

  .all {
    padding-inline: 10px;
    font-size: 0.875rem;
    white-space: nowrap;
  }

  /* The buttons with only an icon go to the other end. */
  .explore {
    margin-right: auto;
  }

  .growing {
    padding: 4px 12px 8px;
  }

  form {
    display: flex;
    gap: 8px;
    padding: 4px 12px 8px;
  }

  input {
    flex: 1;
    min-width: 0;
  }

  .lines {
    flex: 1;
    min-height: 0;
    padding-bottom: 16px;
    overflow: auto;
  }

  .panning {
    cursor: grabbing;
  }

  .lines > p {
    padding: 8px 14px;
  }

  .graph {
    position: relative;
  }

  svg {
    position: absolute;
    top: 0;
    left: 0;
  }

  path {
    fill: none;
    stroke: var(--muted);
    stroke-width: 2.5;
    opacity: 0.55;
  }

  /* The way to the move you are at. */
  path.path {
    stroke-width: 5;
    opacity: 1;
  }

  path.hint {
    stroke-dasharray: 5 4;
  }

  .move.hint {
    font-weight: 400;
    font-style: italic;
  }

  .row {
    position: absolute;
    right: 0;
    left: 0;
    height: var(--step);
  }

  .number {
    position: sticky;
    left: 0;
    z-index: 1;
    display: inline-grid;
    place-items: center end;
    width: 34px;
    height: 100%;
    font-size: 0.8125rem;
    /* Moves pass under it. */
    background: var(--surface);
  }

  .dot,
  .leaf,
  .fold {
    position: absolute;
    top: 50%;
    display: flex;
    align-items: center;
    translate: 0 -50%;
  }

  .move {
    display: flex;
    gap: 4px;
    align-items: center;
    min-width: 0;
    padding: 2px 7px 2px 3px;
    font-weight: 500;
    white-space: nowrap;
    background: none;
    border: 1px solid transparent;
    border-radius: 999px;
  }

  .move:hover {
    background: var(--accent-soft);
  }

  .move.path {
    font-weight: 700;
  }

  .move[aria-current='true'] {
    background: var(--raised);
    border-color: var(--text);
    box-shadow: 0 0 0 1px var(--text);
  }

  /* As wide as the line needs, so the line goes through its middle. */
  .mark {
    --badge: 1.25rem;
    display: grid;
    flex: none;
    place-items: center;
    width: 1.25rem;
    height: 1.25rem;
  }

  .mark i {
    width: 0.7rem;
    height: 0.7rem;
    background: var(--surface);
    border: 2.5px solid var(--muted);
    border-radius: 50%;
  }

  strong,
  .comment {
    font-size: 0.8125rem;
    color: var(--muted);
  }

  strong {
    overflow: hidden;
    font-weight: 650;
    color: var(--text);
    text-overflow: ellipsis;
  }

  .close {
    flex: none;
    padding: 1px;
    font-size: 0.75rem;
    color: var(--muted);
  }

  .leaf {
    gap: 4px;
    padding-left: 2px;
  }

  .fold,
  .more {
    padding: 1px 8px;
    font-size: 0.8125rem;
    color: var(--muted);
    white-space: nowrap;
    background: var(--surface);
  }

  .fold {
    gap: 8px;
    padding-left: 11px;
  }

  .more {
    font-weight: 600;
    border-color: var(--border);
  }

  .preview {
    position: fixed;
    z-index: 30;
    padding: 4px;
    pointer-events: none;
    background: var(--raised);
    border-radius: 8px;
    box-shadow: var(--shadow);
  }

  .preview p {
    padding: 6px 4px 2px;
    font-size: 0.8125rem;
  }
</style>
