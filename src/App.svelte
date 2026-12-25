<script lang="ts">
  import type { Viewport } from '@xyflow/svelte';
  import { onMount } from 'svelte';
  import { runBench } from './bench/bench';
  import { benchEnabled, sampleTree } from './lib/api';
  import Board from './lib/board/Board.svelte';
  import EngineLines from './lib/engine/EngineLines.svelte';
  import AnalysisMap from './lib/map/AnalysisMap.svelte';
  import { Study } from './lib/study.svelte';

  const study = new Study();
  let viewport = $state.raw<Viewport>({ x: 40, y: 200, zoom: 1 });

  onMount(async () => {
    if (await benchEnabled()) {
      await runBench(study, (next) => (viewport = next));
    } else {
      await study.startEngine();
      await study.open(await sampleTree(2000));
    }
  });

  function onkeydown({ key }: KeyboardEvent) {
    if (key === 'ArrowLeft') study.back();
    if (key === 'ArrowRight') study.forward();
  }
</script>

<svelte:window {onkeydown} />

<main>
  <div class="side">
    {#if study.position}
      <Board
        position={study.position}
        lastMove={study.current?.uci}
        onmove={(from, to) => study.play(from, to)}
      />
      <EngineLines lines={study.lines} turn={study.position.turn} />
    {/if}
    {#if study.error}<p role="alert">{study.error}</p>{/if}
  </div>
  <div class="map"><AnalysisMap {study} bind:viewport /></div>
</main>

<style>
  main {
    display: grid;
    /* Leaves room for the engine lines below the square board. */
    grid-template-columns: min(40%, 100dvh - 184px) 1fr;
    gap: 16px;
    height: 100%;
    padding: 16px;
  }

  .side {
    display: flex;
    flex-direction: column;
    gap: 16px;
    min-width: 0;
  }

  .map {
    overflow: hidden;
    border: 1px solid var(--border);
    border-radius: 8px;
  }

  @media (max-width: 720px) {
    main {
      grid-template-columns: 1fr;
      grid-template-rows: auto 1fr;
    }
  }
</style>
