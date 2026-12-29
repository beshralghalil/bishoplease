<script lang="ts">
  import { t } from '../language/language.svelte';
  import { isKey, type Reviewed } from './judge';

  interface Props {
    moves: Reviewed[];
    /** Moves in the whole game, so the graph can grow while a report is made. */
    total: number;
    currentId: number;
    onselect: (id: number) => void;
  }

  let { moves, total, currentId, onselect }: Props = $props();

  const x = (index: number) => ((index + 1) / Math.max(1, total)) * 100;
  const line = $derived(moves.map(({ white }, index) => `L${x(index)} ${100 - white}`).join(''));
  const area = $derived(moves.length ? `M0 100V50${line}L${x(moves.length - 1)} 100Z` : '');
  const marked = $derived(
    moves.flatMap(({ node, white, verdict }, index) =>
      verdict && isKey(verdict.label)
        ? [{ id: node.id, label: verdict.label, left: x(index), top: 100 - white }]
        : [],
    ),
  );
  const current = $derived(moves.findIndex(({ node }) => node.id === currentId));

  function pick(event: MouseEvent & { currentTarget: HTMLElement }) {
    const { left, width } = event.currentTarget.getBoundingClientRect();
    const index = Math.round(((event.clientX - left) / width) * total) - 1;
    const move = moves[Math.min(moves.length - 1, Math.max(0, index))];
    // A click also ends a line that is shown.
    if (move && (event.type === 'click' || move.node.id !== currentId)) onselect(move.node.id);
  }

  /** Goes through the game while the button is held, also past the ends of the graph. */
  function drag(event: PointerEvent & { currentTarget: HTMLElement }) {
    if (event.currentTarget.hasPointerCapture(event.pointerId)) pick(event);
  }
</script>

<!-- Every move is also in the move list, which works by keyboard. -->
<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
<div
  class="graph"
  role="img"
  dir="ltr"
  aria-label={t("White's winning chances through the game")}
  onclick={pick}
  onpointerdown={(event) =>
    event.button === 0 && event.currentTarget.setPointerCapture(event.pointerId)}
  onpointermove={drag}
>
  <svg viewBox="0 0 100 100" preserveAspectRatio="none">
    <path d={area} />
    <line x1="0" x2="100" y1="50" y2="50" />
  </svg>
  {#if current >= 0}<i class="here" style:left="{x(current)}%"></i>{/if}
  {#each marked as { id, label, left, top } (id)}
    <i class="mark" style:background="var(--{label})" style:left="{left}%" style:top="{top}%"></i>
  {/each}
</div>

<style>
  .graph {
    position: relative;
    height: 96px;
    overflow: hidden;
    cursor: pointer;
    user-select: none;
    /* Up and down still scrolls on a phone. */
    touch-action: pan-y;
    background: var(--black-side);
    border: 1px solid var(--border);
    border-radius: 6px;
  }

  svg {
    display: block;
    width: 100%;
    height: 100%;
  }

  path {
    fill: var(--white-side);
  }

  line {
    stroke: rgb(128 128 128 / 70%);
    stroke-dasharray: 4 4;
    vector-effect: non-scaling-stroke;
  }

  .here {
    position: absolute;
    inset-block: 0;
    width: 2px;
    background: var(--arrow-blue);
    outline: 1px solid rgb(255 255 255 / 60%);
  }

  .mark {
    position: absolute;
    width: 10px;
    height: 10px;
    border: 1.5px solid #ffffff;
    border-radius: 50%;
    outline: 1px solid rgb(0 0 0 / 60%);
    translate: -50% -50%;
  }
</style>
