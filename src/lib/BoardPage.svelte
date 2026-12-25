<script lang="ts">
  import type { Color, Shape } from './api';
  import Board from './board/Board.svelte';
  import EvalBar from './board/EvalBar.svelte';
  import PlayerStrip from './board/PlayerStrip.svelte';
  import TypedMove from './board/TypedMove.svelte';
  import { getDesk, type Tab } from './desk.svelte';
  import EnginePanel from './engine/EnginePanel.svelte';
  import ExplorerPanel from './explorer/ExplorerPanel.svelte';
  import AnalysisMap from './map/AnalysisMap.svelte';
  import MoveList from './moves/MoveList.svelte';
  import { showSan, speakPosition, speakSan } from './moves/notation';
  import Notes from './moves/Notes.svelte';
  import GamePanel from './play/GamePanel.svelte';
  import ReplayPanel from './review/ReplayPanel.svelte';
  import ReportPanel from './review/ReportPanel.svelte';
  import VerdictStrip from './review/VerdictStrip.svelte';
  import { settings } from './settings/settings.svelte';
  import { showKey } from './settings/shortcuts';
  import TopBar from './TopBar.svelte';
  import IconButton from './ui/IconButton.svelte';

  const desk = getDesk();
  const { study, analysis, game, review, replay, demo } = desk;
  const TABS: { id: Tab; label: string }[] = [
    { id: 'moves', label: 'Moves' },
    { id: 'report', label: 'Report' },
    { id: 'openings', label: 'Openings' },
  ];

  const { values } = $derived(settings);
  const node = $derived(study.current);
  /** What the board shows. Not a move of the game while a line is being shown. */
  const shown = $derived(demo.node ?? replay.node ?? node);
  const bottom = $derived<Color>(replay.isOn ? replay.color : (desk.yourSide ?? values.bottom));
  const orientation = $derived<Color>(desk.isFlipped === (bottom === 'white') ? 'black' : 'white');
  const top = $derived<Color>(orientation === 'white' ? 'black' : 'white');
  const isFree = $derived(!game.isOpen && !replay.isOn);
  const isSideLine = $derived(values.sideLineCue && isFree && study.branch !== undefined);
  const isSimple = $derived(values.view === 'simple');

  const movable = $derived.by((): Color | undefined => {
    if (demo.isOn) return undefined;
    if (replay.isOn) return replay.canMove ? replay.color : undefined;
    return game.isOpen ? game.movable : study.position?.turn;
  });

  const isAnalysing = $derived.by(() => {
    if (replay.isOn || review.progress) return false;
    return game.isPlaying ? values.botEvalBar : values.engineOn && !study.position?.ending;
  });
  const hasEvalBar = $derived(
    !replay.isOn && (game.isPlaying ? values.botEvalBar : values.evalBar),
  );
  const isThreat = $derived(values.threat && !game.isPlaying && !isSimple);
  const best = $derived(analysis.thinking?.lines[0]);
  const chances = $derived(values.evalStyle === 'chances' && !isThreat ? best?.chances : undefined);
  const arrows = $derived.by((): Shape[] => {
    const move = best?.moves[0];
    if (!move || !values.engineArrows || game.isPlaying || demo.isOn) return [];
    // In check there is no threat to show, so Rust analyses the position itself.
    const color = isThreat && analysis.target !== node?.fen ? 'red' : 'blue';
    return [{ color, from: move.slice(0, 2), to: move.slice(2, 4) }];
  });

  // Keeps the engine on the position you are looking at.
  $effect(() => {
    if (!analysis.isRunning || !node) return;
    if (isAnalysing) void analysis.look(node.fen, isThreat);
    else analysis.stop();
  });
  $effect(() => () => {
    analysis.stop();
    demo.stop();
  });

  function play(uci: string) {
    if (replay.isOn) return replay.try(uci);
    if (game.isOpen) return game.play(uci);
    return study.play(uci).then((worked) => worked || study.refresh());
  }

  function type(text: string) {
    if (replay.isOn) return replay.try(text);
    return game.isOpen ? game.type(text) : study.type(text);
  }

  function changeTab(event: KeyboardEvent) {
    const step = { ArrowLeft: -1, ArrowRight: 1 }[event.key];
    if (!step) return;
    event.preventDefault();
    event.stopPropagation();
    const index = TABS.findIndex(({ id }) => id === desk.tab);
    desk.tab = TABS[(index + step + TABS.length) % TABS.length]!.id;
    document.getElementById(`tab-${desk.tab}`)?.focus();
  }
</script>

<div class="desk">
  <TopBar />

  {#if node && shown}
    <main style:--board-size={values.boardSize / 100}>
      <div class="board">
        <PlayerStrip
          name={desk.nameOf(top)}
          side={top}
          fen={shown.fen}
          time={game.isOpen ? game.time?.[top] : undefined}
        />
        <div class={['play', { side: isSideLine || demo.isOn }]}>
          {#if hasEvalBar}<EvalBar score={study.scoreOf(node)} {chances} {orientation} />{/if}
          <Board
            node={shown}
            position={shown === node ? study.position : undefined}
            {orientation}
            {movable}
            premoves={game.isPlaying && values.premoves}
            {arrows}
            onmove={play}
            ondraw={(shapes) => shown === node && isFree && study.annotate(node.id, { shapes })}
          />
        </div>
        <PlayerStrip
          name={desk.nameOf(orientation)}
          side={orientation}
          fen={shown.fen}
          time={game.isOpen ? game.time?.[orientation] : undefined}
        />
        {#if demo.isOn}
          <div class="controls" role="group" aria-label={demo.title}>
            <IconButton icon="back" label="Back" onclick={() => demo.step(-1)} />
            <IconButton icon="forward" label="Forward" onclick={() => demo.step(1)} />
            <p class="line">
              <b>{demo.title}:</b>
              {#each demo.moves as san, index (index)}
                <span class={{ now: index === demo.at - 1, ahead: index >= demo.at }}>
                  {showSan(san, values.notation === 'symbols')}
                </span>{' '}
              {/each}
            </p>
            <button type="button" onclick={() => desk.addDemo()}>Add to the game</button>
            <button type="button" class="primary" onclick={() => demo.stop()}>Done</button>
          </div>
        {:else}
          <div class="controls">
            {#if !replay.isOn}
              <IconButton
                icon="first"
                label="Go to the start"
                shortcut={showKey(values.keyStart)}
                onclick={() => study.toStart()}
              />
              <IconButton
                icon="back"
                label="Back"
                shortcut={showKey(values.keyBack)}
                onclick={() => study.back()}
              />
              <IconButton
                icon="forward"
                label="Forward"
                shortcut={showKey(values.keyForward)}
                onclick={() => study.forward()}
              />
              <IconButton
                icon="last"
                label="Go to the end"
                shortcut={showKey(values.keyEnd)}
                onclick={() => study.toEnd()}
              />
            {/if}
            <IconButton
              icon="flip"
              label="Turn the board"
              shortcut={showKey(values.keyFlip)}
              onclick={() => (desk.isFlipped = !desk.isFlipped)}
            />
            {#if isSideLine && study.branch?.parent != null}
              {const back = $derived(study.branch.parent)}
              <button type="button" class="return" onclick={() => study.select(back)}>
                Side line. Back to the game
              </button>
            {/if}
            <TypedMove onmove={type} />
          </div>
        {/if}
        <div class="visually-hidden">
          <p aria-live="polite">{shown.san ? speakSan(shown.san) : 'Start of the game'}</p>
          <p>{speakPosition(shown.fen)}</p>
        </div>
      </div>

      {#if replay.isOn}
        <aside class="wide"><ReplayPanel /></aside>
      {:else if game.isOpen}
        <aside class="wide">
          <GamePanel
            {game}
            onnew={() => desk.play()}
            onanalyse={() => {
              desk.analyseGame();
              void desk.report();
            }}
          />
          <MoveList {study} />
        </aside>
      {:else}
        {#if !isSimple}<AnalysisMap {study} {orientation} />{/if}
        <aside class={{ wide: isSimple }}>
          <EnginePanel
            {analysis}
            {isSimple}
            ending={study.position?.ending}
            onplay={(moves) => study.play(...moves)}
            onsetup={() => (desk.dialog = 'setup')}
          />
          {#if values.feedback && node.parent !== null && !review.progress}
            <VerdictStrip {node} />
          {/if}
          <div class="panel tabs">
            <!-- The arrow keys belong to the whole row of tabs. -->
            <div role="tablist" tabindex="-1" aria-label="About this game" onkeydown={changeTab}>
              {#each TABS as { id, label } (id)}
                <button
                  type="button"
                  role="tab"
                  id="tab-{id}"
                  aria-selected={desk.tab === id}
                  aria-controls="tab-content"
                  tabindex={desk.tab === id ? 0 : -1}
                  onclick={() => (desk.tab = id)}
                >
                  {label}
                </button>
              {/each}
            </div>
            <div class="content" id="tab-content" role="tabpanel" aria-labelledby="tab-{desk.tab}">
              {#if desk.tab === 'report'}
                <ReportPanel />
              {:else if desk.tab === 'openings'}
                <ExplorerPanel {node} />
              {:else}
                <MoveList {study} labels={review.labels} />
                {#if !isSimple}<Notes {study} {node} />{/if}
              {/if}
            </div>
          </div>
        </aside>
      {/if}
    </main>
  {/if}
</div>

<style>
  .desk {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
  }

  main {
    /* The board is as large as the height allows, but leaves room for the map. */
    --board: round(down, min(100dvh - 190px, 41vw) * var(--board-size), 8px);
    display: grid;
    flex: 1;
    grid-template-columns: auto minmax(260px, 1fr) minmax(300px, 340px);
    gap: 16px;
    min-height: 0;
    padding: 0 16px 16px;
  }

  .board {
    display: flex;
    flex-direction: column;
    gap: 6px;
    width: min-content;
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
    min-height: 36px;
  }

  .controls > :global(form) {
    margin-left: auto;
  }

  .controls > button {
    margin-left: 6px;
    white-space: nowrap;
  }

  .line {
    flex: 1;
    margin-left: 6px;
  }

  .now {
    font-weight: 650;
    color: var(--accent);
  }

  .ahead {
    color: var(--muted);
  }

  .return {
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

  .wide {
    grid-column: 2 / -1;
    max-width: 460px;
  }

  .tabs {
    display: flex;
    flex: 1 1 320px;
    flex-direction: column;
    min-height: 240px;
  }

  [role='tablist'] {
    display: flex;
    flex: none;
    padding: 0 8px;
    border-bottom: 1px solid var(--border);
  }

  [role='tab'] {
    flex: 1;
    padding: 9px 4px 7px;
    color: var(--muted);
    background: none;
    border: 0;
    border-bottom: 3px solid transparent;
    border-radius: 0;
  }

  [role='tab'][aria-selected='true'] {
    font-weight: 650;
    color: var(--text);
    border-bottom-color: var(--accent);
  }

  .content {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-height: 0;
    overflow-y: auto;
  }

  /* The tabs already draw the frame. */
  .content > :global(.panel) {
    background: none;
    border: 0;
  }

  .content > :global(.panel + .panel) {
    border-top: 1px solid var(--border);
    border-radius: 0;
  }

  @media (max-width: 1160px) {
    main {
      --board: round(down, min(100dvh - 190px, 52vw) * var(--board-size), 8px);
      grid-template-rows: minmax(160px, 2fr) minmax(200px, 3fr);
      grid-template-columns: auto minmax(260px, 1fr);
    }

    .board,
    .wide {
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

    .controls {
      flex-wrap: wrap;
    }
  }
</style>
