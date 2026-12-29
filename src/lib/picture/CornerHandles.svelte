<script lang="ts">
  import { t } from '../language/language.svelte';
  import { project, type Corners, type Point } from './shape';

  interface Props {
    corners: Corners;
    /** Of the picture, in pixels. */
    width: number;
    height: number;
    rows?: number;
    columns?: number;
    /** Of these corners, when there are others. */
    name?: string;
    /** After a corner was moved. */
    onmoved?: () => void;
  }

  let {
    corners = $bindable(),
    width,
    height,
    rows = 8,
    columns = 8,
    name,
    onmoved,
  }: Props = $props();

  const NAMES = [
    t('Top left corner'),
    t('Top right corner'),
    t('Bottom right corner'),
    t('Bottom left corner'),
  ];
  const STEPS: Record<string, [number, number]> = {
    ArrowLeft: [-1, 0],
    ArrowRight: [1, 0],
    ArrowUp: [0, -1],
    ArrowDown: [0, 1],
  };

  const lines = $derived.by(() => {
    const at = project(corners);
    const show = (from: Point, to: Point) => `M${from.x} ${from.y}L${to.x} ${to.y}`;
    const down = Array.from({ length: columns + 1 }, (_, i) =>
      show(at(i / columns, 0), at(i / columns, 1)),
    );
    const across = Array.from({ length: rows + 1 }, (_, i) =>
      show(at(0, i / rows), at(1, i / rows)),
    );
    return [...down, ...across].join('');
  });

  function move(index: number, { x, y }: Point) {
    const inside = {
      x: Math.min(Math.max(x, 0), width),
      y: Math.min(Math.max(y, 0), height),
    };
    corners = corners.with(index, inside) as Corners;
  }

  function drag(event: PointerEvent & { currentTarget: HTMLElement }, index: number) {
    const handle = event.currentTarget;
    if (!handle.hasPointerCapture(event.pointerId)) return;
    const area = handle.parentElement!.getBoundingClientRect();
    move(index, {
      x: ((event.clientX - area.left) / area.width) * width,
      y: ((event.clientY - area.top) / area.height) * height,
    });
  }

  function press(event: KeyboardEvent, index: number) {
    const step = STEPS[event.key];
    const corner = corners[index];
    if (!step || !corner) return;
    event.preventDefault();
    const size = Math.max(width, height) / 200;
    move(index, { x: corner.x + step[0] * size, y: corner.y + step[1] * size });
  }
</script>

<svg viewBox="0 0 {width} {height}" aria-hidden="true">
  <path class="shade" d={lines} /><path d={lines} />
</svg>
{#each corners as { x, y }, index (index)}
  <button
    type="button"
    aria-label="{name ? `${name}. ` : ''}{NAMES[index]}. {t('The arrow keys move it.')}"
    style:left="{(x / width) * 100}%"
    style:top="{(y / height) * 100}%"
    onpointerdown={(event) => event.currentTarget.setPointerCapture(event.pointerId)}
    onpointermove={(event) => drag(event, index)}
    onlostpointercapture={onmoved}
    onkeydown={(event) => press(event, index)}
    onkeyup={(event) => event.key in STEPS && onmoved?.()}
  ></button>
{/each}

<style>
  svg {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
  }

  path {
    fill: none;
    stroke: var(--accent);
    stroke-width: 1.5;
    vector-effect: non-scaling-stroke;
  }

  /* Visible on light and on dark pictures. */
  .shade {
    stroke: var(--surface);
    stroke-width: 3;
    opacity: 0.6;
  }

  button {
    position: absolute;
    width: 44px;
    height: 44px;
    padding: 0;
    cursor: grab;
    touch-action: none;
    background: none;
    border: 0;
    transform: translate(-50%, -50%);
  }

  /* Hollow, so the corner below it stays visible. */
  button::after {
    display: block;
    width: 22px;
    height: 22px;
    margin: auto;
    content: '';
    border: 4px solid var(--accent);
    border-radius: 50%;
    box-shadow:
      0 0 0 2px var(--surface),
      inset 0 0 0 1px var(--surface);
  }

  button:active {
    cursor: grabbing;
  }
</style>
