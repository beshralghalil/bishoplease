<script lang="ts">
  import { t } from '../language/language.svelte';
  /** The border between two panels. `share`: how much of both the first one has. */
  interface Props {
    /** Panels next to each other, not above each other. */
    isBeside: boolean;
    share: number;
    /** Its place in the row. */
    order?: number;
    onchange: (share: number) => void;
  }

  let { isBeside, share, order, onchange }: Props = $props();

  function drag(event: PointerEvent & { currentTarget: HTMLElement }) {
    const { currentTarget: handle, pointerId } = event;
    // Without what a panel has in any case, which is not shared.
    const sizes = [neighbour(handle, 'previous'), neighbour(handle, 'next')].map((panel) =>
      panel
        ? panel[isBeside ? 'clientWidth' : 'clientHeight'] -
          parseFloat(getComputedStyle(panel).flexBasis)
        : 0,
    );
    const both = sizes.reduce((sum, size) => sum + size, 0);
    if (!both) return;
    event.preventDefault();
    const at = ({ clientX, clientY }: PointerEvent) => (isBeside ? clientX : clientY);
    // Not from the place of the pointer alone: the board can be between both.
    const [from, start] = [share, at(event)];
    handle.setPointerCapture(pointerId);
    handle.onpointermove = (event) => onchange(from + (at(event) - start) / both);
    handle.onlostpointercapture = () => (handle.onpointermove = null);
  }

  /** There can be two borders between two panels. */
  function neighbour(handle: Element, side: 'previous' | 'next'): Element | null {
    const next = handle[`${side}ElementSibling`];
    return next?.role === 'separator' ? neighbour(next, side) : next;
  }

  function step(event: KeyboardEvent) {
    const by = { ArrowLeft: -1, ArrowUp: -1, ArrowRight: 1, ArrowDown: 1 }[event.key];
    if (!by) return;
    event.preventDefault();
    onchange(share + by * 0.05);
  }
</script>

<!-- A separator that can take focus is a control. Svelte does not know that. -->
<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
<div
  class={{ beside: isBeside }}
  role="separator"
  aria-label={t('Resize')}
  aria-orientation={isBeside ? 'vertical' : 'horizontal'}
  aria-valuenow={Math.round(share * 100)}
  tabindex="0"
  style:order
  onpointerdown={drag}
  onkeydown={step}
></div>

<style>
  div {
    flex: none;
    height: 10px;
    cursor: row-resize;
    touch-action: none;
    border-radius: 5px;
  }

  /* Lies in the gap of the row. */
  .beside {
    z-index: 1;
    width: 12px;
    height: auto;
    margin-inline: -14px;
    cursor: col-resize;
  }

  div:hover,
  div:active,
  div:focus-visible {
    background: linear-gradient(var(--accent), var(--accent)) center / 40px 3px no-repeat;
  }

  .beside:hover,
  .beside:active,
  .beside:focus-visible {
    background-size: 3px 40px;
  }

  @media (max-width: 720px) {
    div {
      visibility: hidden;
    }
  }
</style>
