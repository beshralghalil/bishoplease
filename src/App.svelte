<script lang="ts">
  import { onMount } from 'svelte';
  import { runBench } from './bench/bench';
  import * as api from './lib/api';
  import type { Color, InstalledEngine, Shape } from './lib/api';
  import Board from './lib/board/Board.svelte';
  import EvalBar from './lib/board/EvalBar.svelte';
  import PlayerStrip from './lib/board/PlayerStrip.svelte';
  import TypedMove from './lib/board/TypedMove.svelte';
  import { Analysis } from './lib/engine/analysis.svelte';
  import EnginePanel from './lib/engine/EnginePanel.svelte';
  import LibraryDialog from './lib/library/LibraryDialog.svelte';
  import AnalysisMap from './lib/map/AnalysisMap.svelte';
  import MoveList from './lib/moves/MoveList.svelte';
  import { speakPosition, speakSan } from './lib/moves/notation';
  import Notes from './lib/moves/Notes.svelte';
  import { BotGame } from './lib/play/game.svelte';
  import GamePanel from './lib/play/GamePanel.svelte';
  import PlayDialog from './lib/play/PlayDialog.svelte';
  import { settings } from './lib/settings/settings.svelte';
  import SettingsDialog from './lib/settings/SettingsDialog.svelte';
  import { applyTheme } from './lib/settings/theme';
  import Setup from './lib/setup/Setup.svelte';
  import { Study } from './lib/study.svelte';
  import TopBar from './lib/TopBar.svelte';
  import IconButton from './lib/ui/IconButton.svelte';
  import NoticeBar from './lib/ui/NoticeBar.svelte';

  type DialogName = 'library' | 'play' | 'settings' | 'engines' | 'setup';

  const study = new Study();
  const analysis = new Analysis((fen, score) => study.recordScore(fen, score));
  const game = new BotGame(study);

  let dialog = $state<DialogName>();
  let isFlipped = $state(false);

  const { values } = $derived(settings);
  const node = $derived(study.current);
  const bottom = $derived<Color>(game.isOpen ? game.you : values.bottom);
  const orientation = $derived<Color>(isFlipped === (bottom === 'white') ? 'black' : 'white');
  const top = $derived<Color>(orientation === 'white' ? 'black' : 'white');
  const isSideLine = $derived(values.sideLineCue && !game.isOpen && study.branch !== undefined);

  const hasEvalBar = $derived(game.isPlaying ? values.botEvalBar : values.evalBar);
  const isAnalysing = $derived(
    game.isPlaying ? values.botEvalBar : values.engineOn && !study.position?.ending,
  );
  const isThreat = $derived(values.threat && !game.isPlaying);
  const best = $derived(analysis.thinking?.lines[0]);
  const chances = $derived(values.evalStyle === 'chances' && !isThreat ? best?.chances : undefined);
  const arrows = $derived.by((): Shape[] => {
    const move = best?.moves[0];
    if (!move || !values.engineArrows || game.isPlaying) return [];
    // In check there is no threat to show, so Rust analyses the position itself.
    const color = isThreat && analysis.target !== node?.fen ? 'red' : 'blue';
    return [{ color, from: move.slice(0, 2), to: move.slice(2, 4) }];
  });

  const nameOf = (side: Color) => {
    const name = study.headers[side === 'white' ? 'White' : 'Black'];
    return name && name !== '?' ? name : side === 'white' ? 'White' : 'Black';
  };

  $effect(() => applyTheme(values));

  // Keeps the engine on the position you are looking at.
  $effect(() => {
    if (!analysis.isRunning || !node) return;
    if (isAnalysing) void analysis.look(node.fen, isThreat);
    else analysis.stop();
  });

  onMount(async () => {
    await settings.load();
    if (await api.benchEnabled()) return runBench(study, analysis);
    await Promise.all([study.open(api.resumeGame), analysis.start()]);
    if (analysis.list?.engines.length === 0) dialog = 'setup';
  });

  const close = () => (dialog = undefined);

  async function open(load: () => Promise<api.GameView>) {
    game.leave();
    await study.open(load);
  }

  function play(uci: string) {
    if (game.isOpen) return game.play(uci);
    return study.play(uci).then((worked) => worked || study.refresh());
  }

  async function startGame(engine: InstalledEngine) {
    close();
    isFlipped = false;
    await game.start(engine);
  }

  function onkeydown(event: KeyboardEvent) {
    const { target, key, ctrlKey, metaKey, altKey, shiftKey } = event;
    // An empty move box has no use for these keys, so they still step through the game.
    const isEmptyMoveBox =
      target instanceof HTMLInputElement && target.id === 'typed-move' && !target.value;
    const isTyping =
      target instanceof HTMLElement &&
      target.matches('input:not([type=checkbox]), textarea, select') &&
      !(isEmptyMoveBox && /^(Arrow|Home|End)/.test(key));
    if (dialog || isTyping || altKey) return;
    const command = shortcut(
      key.length === 1 ? key.toLowerCase() : key,
      ctrlKey || metaKey,
      shiftKey,
    );
    if (!command) return;
    event.preventDefault();
    void command();
  }

  function shortcut(
    key: string,
    isControl: boolean,
    isShift: boolean,
  ): (() => unknown) | undefined {
    if (isControl) {
      if (key === 'o') return () => (dialog = 'library');
      if (key === ',') return () => (dialog = 'settings');
      if (game.isOpen) return;
      if (key === 'n') return () => open(api.newGame);
      if (key === 'z') return () => (isShift ? study.redo() : study.undo());
      if (key === 'y') return () => study.redo();
      return;
    }
    switch (key) {
      case 'ArrowLeft':
        return () => study.back();
      case 'ArrowRight':
        return () => study.forward();
      case 'ArrowUp':
        return () => study.toAlternative(-1);
      case 'ArrowDown':
        return () => study.toAlternative(1);
      case 'Home':
        return () => study.toStart();
      case 'End':
        return () => study.toEnd();
      case 'f':
        return () => (isFlipped = !isFlipped);
      case 'm':
        return () => document.getElementById('typed-move')?.focus();
    }
    if (game.isOpen) return;
    if (key === 't') return () => settings.set('threat', !values.threat);
    if (key === 'Delete' && study.currentId) return () => study.delete(study.currentId);
  }
</script>

<svelte:window {onkeydown} />

<div class="app">
  <TopBar
    {study}
    isLocked={game.isPlaying}
    onnew={() => open(api.newGame)}
    onopen={() => (dialog = 'library')}
    onplay={() => (dialog = analysis.active ? 'play' : 'setup')}
    onsettings={() => (dialog = 'settings')}
  />

  {#if node}
    <main style:--board-size={values.boardSize / 100}>
      <div class="board">
        <PlayerStrip name={nameOf(top)} side={top} fen={node.fen} time={game.time?.[top]} />
        <div class={['play', { side: isSideLine }]}>
          {#if hasEvalBar}<EvalBar score={study.scoreOf(node)} {chances} {orientation} />{/if}
          <Board
            {node}
            position={study.position}
            {orientation}
            movable={game.isOpen ? game.movable : study.position?.turn}
            {arrows}
            onmove={play}
            ondraw={(shapes) => study.annotate(node.id, { shapes })}
          />
        </div>
        <PlayerStrip
          name={nameOf(orientation)}
          side={orientation}
          fen={node.fen}
          time={game.time?.[orientation]}
        />
        <div class="controls">
          <IconButton
            icon="first"
            label="Go to the start"
            shortcut="Home"
            onclick={() => study.toStart()}
          />
          <IconButton icon="back" label="Back" shortcut="Left arrow" onclick={() => study.back()} />
          <IconButton
            icon="forward"
            label="Forward"
            shortcut="Right arrow"
            onclick={() => study.forward()}
          />
          <IconButton
            icon="last"
            label="Go to the end"
            shortcut="End"
            onclick={() => study.toEnd()}
          />
          <IconButton
            icon="flip"
            label="Turn the board"
            shortcut="F"
            onclick={() => (isFlipped = !isFlipped)}
          />
          {#if isSideLine && study.branch?.parent != null}
            {const back = $derived(study.branch.parent)}
            <button type="button" class="return" onclick={() => study.select(back)}>
              Side line. Back to the game
            </button>
          {/if}
          <TypedMove onmove={(text) => (game.isOpen ? game.type(text) : study.type(text))} />
        </div>
        <div class="visually-hidden">
          <p aria-live="polite">{node.san ? speakSan(node.san) : 'Start of the game'}</p>
          <p>{speakPosition(node.fen)}</p>
        </div>
      </div>

      {#if game.isOpen}
        <aside class="game">
          <GamePanel {game} onnew={() => (dialog = 'play')} onanalyse={() => game.leave()} />
          <MoveList {study} />
        </aside>
      {:else}
        <AnalysisMap {study} {orientation} />
        <aside>
          <EnginePanel
            {analysis}
            ending={study.position?.ending}
            onplay={(moves) => study.play(...moves)}
            onsetup={() => (dialog = 'setup')}
          />
          <MoveList {study} />
          <Notes {study} {node} />
        </aside>
      {/if}
    </main>
  {/if}
</div>

{#if dialog === 'library'}
  <LibraryDialog {study} onopen={() => game.leave()} onclose={close} />
{:else if dialog === 'play'}
  <PlayDialog {analysis} onstart={startGame} onclose={close} />
{:else if dialog === 'settings'}
  <SettingsDialog {analysis} {study} onclose={close} />
{:else if dialog === 'setup'}
  <Setup {analysis} onclose={close} />
{/if}
{#if !dialog}<NoticeBar />{/if}

<style>
  .app {
    display: flex;
    flex-direction: column;
    height: 100%;
  }

  main {
    /* The board is as large as the height allows, but leaves room for the map. */
    --board: round(down, min(100dvh - 190px, 43vw) * var(--board-size), 8px);
    display: grid;
    flex: 1;
    grid-template-columns: auto minmax(280px, 1fr) minmax(280px, 320px);
    gap: 16px;
    min-height: 0;
    padding: 0 16px 16px;
  }

  .board {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .play {
    display: flex;
    gap: 8px;
    padding: 4px;
    border: 3px solid transparent;
    border-radius: 10px;
  }

  .play > :global(.frame) {
    width: var(--board);
  }

  .side {
    border-color: var(--side-line);
    border-style: dashed;
  }

  .controls {
    display: flex;
    gap: 2px;
    align-items: center;
  }

  .controls > :global(form) {
    margin-left: auto;
  }

  .return {
    margin-left: 8px;
    padding: 4px 10px;
    font-size: 0.875rem;
    border-color: var(--side-line);
  }

  aside {
    display: flex;
    flex-direction: column;
    gap: 12px;
    min-height: 0;
    overflow-y: auto;
  }

  .game {
    grid-column: 2 / -1;
    max-width: 420px;
  }

  @media (max-width: 1100px) {
    main {
      --board: round(down, min(100dvh - 190px, 54vw) * var(--board-size), 8px);
      grid-template-rows: minmax(200px, 1fr) minmax(200px, 1fr);
      grid-template-columns: auto minmax(260px, 1fr);
    }

    .board {
      grid-row: 1 / -1;
    }
  }

  @media (max-width: 720px) {
    main {
      --board: round(down, (100vw - 90px) * var(--board-size), 8px);
      display: flex;
      flex-direction: column;
      overflow-y: auto;
    }

    main > :global(*) {
      flex: none;
    }

    aside {
      overflow: visible;
    }
  }
</style>
