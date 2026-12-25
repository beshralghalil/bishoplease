<script lang="ts">
  import {
    Background,
    ControlButton,
    Controls,
    SvelteFlow,
    ViewportPortal,
    getViewportForBounds,
    type Viewport,
  } from '@xyflow/svelte';
  import '@xyflow/svelte/dist/style.css';
  import type { Study } from '../study.svelte';
  import { CARD, cardAt, cardsWithin, linkPath, placeCards } from './cards';
  import MoveCard from './MoveCard.svelte';
  import Overview from './Overview.svelte';

  interface Props {
    study: Study;
    viewport?: Viewport;
  }

  let { study, viewport = $bindable({ x: 0, y: 0, zoom: 1 }) }: Props = $props();

  const ZOOM = { min: 0.04, max: 2 };
  /** Below this the text on a card is too small to read. */
  const READABLE_ZOOM = 0.5;
  /** Visible cards change in steps of this many pixels, not on every frame. */
  const TILE = 256;

  let width = $state(0);
  let height = $state(0);

  const cards = $derived(placeCards(study.nodes));
  const links = $derived(linkPath(cards));
  const isOverview = $derived(viewport.zoom < READABLE_ZOOM);

  const left = $derived(Math.floor(-viewport.x / viewport.zoom / TILE) * TILE);
  const top = $derived(Math.floor(-viewport.y / viewport.zoom / TILE) * TILE);
  const right = $derived(Math.ceil((width - viewport.x) / viewport.zoom / TILE) * TILE);
  const bottom = $derived(Math.ceil((height - viewport.y) / viewport.zoom / TILE) * TILE);
  const visible = $derived(isOverview ? [] : cardsWithin(cards, { left, top, right, bottom }));

  function showAll() {
    const bounds = {
      x: 0,
      y: 0,
      width: Math.max(...cards.map(({ x }) => x)) + CARD.width,
      height: Math.max(...cards.map(({ y }) => y)) + CARD.height,
    };
    viewport = getViewportForBounds(bounds, width, height, ZOOM.min, ZOOM.max, 0.05);
  }

  function selectInOverview(event: MouseEvent, pane: DOMRect) {
    const x = (event.clientX - pane.x - viewport.x) / viewport.zoom;
    const y = (event.clientY - pane.y - viewport.y) / viewport.zoom;
    const card = cardAt(cards, x, y);
    if (card) study.select(card.move.id);
  }
</script>

<!-- Svelte Flow only pans and zooms. Its own nodes are too slow for thousands of cards. -->
<div bind:clientWidth={width} bind:clientHeight={height}>
  <SvelteFlow
    nodes={[]}
    edges={[]}
    bind:viewport
    minZoom={ZOOM.min}
    maxZoom={ZOOM.max}
    onpaneclick={({ event }) =>
      isOverview &&
      selectInOverview(event, (event.currentTarget as Element).getBoundingClientRect())}
  >
    <ViewportPortal target="front">
      <svg aria-hidden="true">
        <path d={links} />
        {#if isOverview}<Overview {cards} {study} />{/if}
      </svg>
      {#each visible as card (card.move.id)}
        <MoveCard {card} {study} />
      {/each}
    </ViewportPortal>
    <Background />
    <Controls showLock={false} showFitView={false}>
      <ControlButton onclick={showAll} title="Show everything" aria-label="Show everything">
        ⛶
      </ControlButton>
    </Controls>
  </SvelteFlow>
</div>

<style>
  div {
    height: 100%;
  }

  svg {
    position: absolute;
    overflow: visible;
    fill: none;
    pointer-events: none;
  }

  path {
    stroke: var(--link);
    stroke-width: 2;
  }
</style>
