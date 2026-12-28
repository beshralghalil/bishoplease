<script lang="ts">
  import { isRightToLeft, t } from '../language/language.svelte';
  import type { Snippet } from 'svelte';
  import type { IconName } from '../ui/Icon.svelte';
  import Tabs from '../ui/Tabs.svelte';
  import {
    movePanel,
    nudgePanel,
    PANELS,
    resize,
    type Direction,
    type Layout,
    type PanelId,
    type Place,
  } from './layout';
  import Resizer from './Resizer.svelte';

  interface Props {
    layout: Layout;
    isAvailable: (panel: PanelId) => boolean;
    /** The ones shown last come first. Decides which tab of a group is in front. */
    recent: PanelId[];
    onshow: (panel: PanelId) => void;
    /** Without it, the panels stay where they are. */
    onchange?: (layout: Layout) => void;
    panel: Snippet<[PanelId]>;
  }

  let { layout, isAvailable, recent, onshow, onchange, panel }: Props = $props();

  const DIRECTIONS: Record<string, Direction> = {
    ArrowLeft: 'left',
    ArrowRight: 'right',
    ArrowUp: 'up',
    ArrowDown: 'down',
  };
  const ICONS: Record<PanelId, IconName> = {
    map: 'map',
    engine: 'engine',
    verdict: 'name',
    report: 'chart',
    moves: 'moves',
    openings: 'learn',
    repertoire: 'open',
    notes: 'edit',
  };
  /** Pixels before a click becomes a drag. */
  const THRESHOLD = 6;

  /** Only what can be shown now, with the numbers it has in the layout. */
  const columns = $derived(
    layout.flatMap(({ groups, size }, column) => {
      const shown = groups.flatMap(({ panels, size }, group) => {
        const visible = panels.filter(isAvailable);
        const front = recent.find((id) => visible.includes(id)) ?? visible[0];
        return front ? [{ group, size, visible, front }] : [];
      });
      return shown.length ? [{ column, size, groups: shown }] : [];
    }),
  );

  /** `x` and `y` are the pointer. `box` is where the panel would go. */
  let dragged = $state.raw<{ id: PanelId; x: number; y: number; to?: Place; box?: string }>();
  let dock: HTMLElement;

  function grab(event: PointerEvent, id: PanelId) {
    if (event.button !== 0) return;
    const { clientX, clientY } = event;
    const stop = new AbortController();
    const { signal } = stop;
    const end = () => {
      stop.abort();
      dragged = undefined;
    };
    addEventListener(
      'pointermove',
      ({ clientX: x, clientY: y }) => {
        if (!dragged && Math.hypot(x - clientX, y - clientY) < THRESHOLD) return;
        dragged = { id, x, y, ...aim(x, y) };
      },
      { signal },
    );
    addEventListener(
      'pointerup',
      () => {
        const to = dragged?.to;
        end();
        if (!to) return;
        onchange?.(movePanel(layout, id, to));
        onshow(id);
      },
      { signal },
    );
    addEventListener('pointercancel', end, { signal });
    addEventListener('keydown', ({ key }) => key === 'Escape' && end(), { signal });
  }

  /** The edges of a group make a new place next to it. The middle joins it. */
  function aim(x: number, y: number): { to?: Place; box?: string } {
    const target = document.elementFromPoint(x, y)?.closest<HTMLElement>('[data-group]');
    if (!target || !dock.contains(target)) return {};
    const column = Number(target.dataset.column);
    const group = Number(target.dataset.group);
    const { left, top, width, height } = target.getBoundingClientRect();
    const [across, down] = [(x - left) / width, (y - top) / height];
    const box = (x: number, y: number, w: number, h: number) =>
      `left:${left + x * width}px;top:${top + y * height}px;width:${w * width}px;height:${h * height}px`;
    if (y - top > 32) {
      if (across < 0.2) return { to: { kind: 'column', index: column }, box: box(0, 0, 0.3, 1) };
      if (across > 0.8) {
        return { to: { kind: 'column', index: column + 1 }, box: box(0.7, 0, 0.3, 1) };
      }
      if (down > 0.7) {
        return { to: { kind: 'row', column, index: group + 1 }, box: box(0, 0.6, 1, 0.4) };
      }
      if (down < 0.35) return { to: { kind: 'row', column, index: group }, box: box(0, 0, 1, 0.4) };
    }
    return { to: { kind: 'tab', column, group }, box: box(0, 0, 1, 1) };
  }

  function nudge(event: KeyboardEvent, id: PanelId) {
    const direction = DIRECTIONS[event.key];
    if (!direction || !event.altKey) return;
    event.preventDefault();
    event.stopPropagation();
    onchange?.(nudgePanel(layout, id, direction));
    onshow(id);
    requestAnimationFrame(() => document.getElementById(`tab-${id}`)?.focus());
  }

  const share = (first: { size: number }, second: { size: number }) =>
    first.size / (first.size + second.size);
</script>

<!-- Where panels are and go is counted from the left, in every language. -->
<div class="dock" dir="ltr" bind:this={dock}>
  {#each columns as { column, size, groups }, index (column)}
    {const before = $derived(columns[index - 1])}
    {#if before}
      <Resizer
        isBeside
        share={share(before, { size })}
        onchange={(share) => onchange?.(resize(layout, before.column, column, share))}
      />
    {/if}
    <div class="column" style:flex-grow={size}>
      {#each groups as { group, size, visible, front }, index (group)}
        {const above = $derived(groups[index - 1])}
        {#if above}
          <Resizer
            isBeside={false}
            share={share(above, { size })}
            onchange={(share) =>
              onchange?.(
                layout.map((other, index) =>
                  index === column
                    ? { ...other, groups: resize(other.groups, above.group, group, share) }
                    : other,
                ),
              )}
          />
        {/if}
        <div
          class="group panel"
          dir={isRightToLeft() ? 'rtl' : 'ltr'}
          data-column={column}
          data-group={group}
          style:flex-grow={size}
        >
          <Tabs
            label={t('Panels')}
            isCompact
            tabs={visible.map((id) => ({ id, label: t(PANELS[id]), icon: ICONS[id] }))}
            controls="panel-{front}"
            hint={onchange && t('Drag to move this panel, or press Alt and an arrow key')}
            ongrab={onchange && grab}
            onkey={onchange && nudge}
            bind:value={() => front, onshow}
          />
          <div class="content" id="panel-{front}" role="tabpanel" aria-labelledby="tab-{front}">
            {@render panel(front)}
          </div>
        </div>
      {/each}
    </div>
  {/each}
</div>

{#if dragged}
  {#if dragged.box}<div class="target" style={dragged.box}></div>{/if}
  <div class="ghost" style:left="{dragged.x}px" style:top="{dragged.y}px">
    {t(PANELS[dragged.id])}
  </div>
{/if}

<style>
  .dock,
  .column {
    display: flex;
    min-width: 0;
    min-height: 0;
  }

  .column {
    flex: 1 1 0;
    flex-direction: column;
    min-width: 230px;
  }

  .group {
    display: flex;
    flex: 1 1 0;
    flex-direction: column;
    min-height: 84px;
    overflow: hidden;
  }

  .content {
    /* Or hidden text inside it makes the whole window scroll. */
    position: relative;
    display: flex;
    flex: 1;
    flex-direction: column;
    min-height: 0;
    overflow-y: auto;
  }

  /* The dock already draws the frame. */
  .content > :global(.panel) {
    background: none;
    border: 0;
  }

  .target,
  .ghost {
    position: fixed;
    z-index: 40;
    pointer-events: none;
  }

  .target {
    background: var(--accent-soft);
    border: 2px solid var(--accent);
    border-radius: 10px;
  }

  .ghost {
    padding: 6px 14px;
    font-weight: 650;
    background: var(--raised);
    border: 1px solid var(--accent);
    border-radius: 6px;
    box-shadow: var(--shadow);
    translate: 10px 10px;
  }

  @media (max-width: 720px) {
    /* Below the board, and scrolling with it on a very small phone. */
    .dock {
      flex: 1 0 240px;
    }

    .group {
      border-width: 1px 0 0;
      border-radius: 0;
    }
  }
</style>
