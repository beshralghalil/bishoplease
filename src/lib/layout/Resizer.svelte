<script lang="ts">
  import { t } from '../language/language.svelte';
  /** The border between two panels. `share`: how much of both the first one has. */
  interface Props {
    /** Panels next to each other, not above each other. */
    isBeside: boolean;
    share: number;
    onchange: (share: number) => void;
  }

  let { isBeside, share, onchange }: Props = $props();

  function drag(event: PointerEvent & { currentTarget: HTMLElement }) {
    const { currentTarget: handle, pointerId } = event;
    const [before, after] = [handle.previousElementSibling, handle.nextElementSibling];
    if (!before || !after) return;
    event.preventDefault();
    const [first, last] = [before.getBoundingClientRect(), after.getBoundingClientRect()];
    const [start, end] = isBeside ? [first.left, last.right] : [first.top, last.bottom];
    handle.setPointerCapture(pointerId);
    handle.onpointermove = ({ clientX, clientY }) =>
      onchange(((isBeside ? clientX : clientY) - start) / (end - start));
    handle.onlostpointercapture = () => (handle.onpointermove = null);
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

  .beside {
    width: 12px;
    height: auto;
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
