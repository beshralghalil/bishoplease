<script lang="ts">
  import { isRightToLeft, t } from './language/language.svelte';
  import Words from './ui/Words.svelte';
  import { MediaQuery } from 'svelte/reactivity';
  import type { Color, Shape } from './api';
  import Board from './board/Board.svelte';
  import EvalBar from './board/EvalBar.svelte';
  import PlayerStrip from './board/PlayerStrip.svelte';
  import TypedMove from './board/TypedMove.svelte';
  import { getDesk } from './desk.svelte';
  import { planOf } from './engine/plan';
  import EnginePanel from './engine/EnginePanel.svelte';
  import { Peek } from './engine/peek.svelte';
  import ExplorerPanel from './explorer/ExplorerPanel.svelte';
  import RepertoirePanel from './explorer/RepertoirePanel.svelte';
  import DrillPanel from './learn/DrillPanel.svelte';
  import Dock from './layout/Dock.svelte';
  import {
    boardColumn,
    LAYOUTS,
    PHONE,
    readLayout,
    writeLayout,
    type Layout,
    type PanelId,
  } from './layout/layout';
  import AnalysisMap from './map/AnalysisMap.svelte';
  import MoveList from './moves/MoveList.svelte';
  import MoveStrip from './moves/MoveStrip.svelte';
  import { speakPosition, speakSan, turnOf } from './moves/notation';
  import San from './moves/San.svelte';
  import Notes from './moves/Notes.svelte';
  import GameMenu from './play/GameMenu.svelte';
  import GamePanel from './play/GamePanel.svelte';
  import ReplayPanel from './review/ReplayPanel.svelte';
  import ReportPanel from './review/ReportPanel.svelte';
  import VerdictStrip from './review/VerdictStrip.svelte';
  import QuickSettings, { QUICK_SETTINGS } from './settings/QuickSettings.svelte';
  import { settings } from './settings/settings.svelte';
  import { showKey } from './settings/shortcuts';
  import TopBar from './TopBar.svelte';
  import { keepAwake } from './ui/awake';
  import { compact, isPhone, small } from './ui/device';
  import Icon from './ui/Icon.svelte';
  import IconButton from './ui/IconButton.svelte';

  const desk = getDesk();
  const { study, analysis, game, review, replay, demo } = desk;
  const { values } = $derived(settings);
  const node = $derived(study.current);
  const peek = new Peek(() => node);
  /** What the board shows. Not a move of the game while a line is being shown. */
  const shown = $derived(demo.node ?? replay.node ?? peek.node ?? node);
  const { orientation } = $derived(desk);
  const top = $derived<Color>(orientation === 'white' ? 'black' : 'white');
  const isFree = $derived(!game.isOpen && !replay.isOn);
  const isSideLine = $derived(values.sideLineCue && isFree && study.branch !== undefined);
  /** What the board shows is not in the game. */
  const isLine = $derived(isSideLine || demo.isOn || peek.node !== undefined);
  const isSimple = $derived(values.view === 'simple');

  /** On the square the last move went to. */
  const label = $derived(
    shown && values.boardLabels && !game.isOpen && !replay.isOn && !demo.isOn && !peek.node
      ? review.labelOf(shown)
      : undefined,
  );

  const narrow = new MediaQuery('max-width: 1160px');
  const layoutKey = $derived.by(() => {
    if (!isFree) return narrow.current ? 'layoutPlayNarrow' : 'layoutPlay';
    if (narrow.current) return 'layoutNarrow';
    return isSimple ? 'layoutSimple' : 'layoutPro';
  });
  const layout = $derived.by((): Layout => {
    if (small.current) return PHONE;
    const usual: Layout = LAYOUTS[layoutKey];
    return readLayout(values[layoutKey], isRightToLeft() ? usual.toReversed() : usual);
  });
  let dock = $state<Dock>();

  function isAvailable(panel: PanelId): boolean {
    // It would give the answer away.
    if (panel === 'moves') return !replay.isOn;
    if (panel === 'map' || panel === 'notes') return !isSimple;
    if (panel === 'verdict') return values.feedback;
    // A repertoire has nothing to review.
    if (panel === 'report') return !desk.repertoire;
    return panel !== 'repertoire' || desk.repertoire !== undefined;
  }

  const movable = $derived.by((): Color | undefined => {
    if (demo.isOn) return undefined;
    if (replay.isOn) return replay.canMove ? replay.color : undefined;
    return game.isOpen ? game.movable : study.position?.turn;
  });

  /** People play without help. */
  const hasGameBar = $derived(values.botEvalBar && game.kind === 'bot');
  /** The device lies between the players. */
  const isTable = $derived(game.isShared && values.friendBoard === 'table');

  /** An engine in the background would only empty the battery. */
  let isAway = $state(false);
  const isAnalysing = $derived.by(() => {
    if (isAway || replay.isOn || review.progress) return false;
    return game.isPlaying ? hasGameBar : values.engineOn && !study.position?.ending;
  });
  /** It may not appear above the board of a phone when a game ends, or the board would move. */
  const isInGame = $derived(small.current ? game.isOpen : game.isPlaying);
  const hasEvalBar = $derived(!replay.isOn && (isInGame ? hasGameBar : values.evalBar));
  const isThreat = $derived(values.threat && !game.isPlaying && !isSimple);
  const best = $derived(analysis.thinking?.lines[0]);
  const chances = $derived(values.evalStyle === 'chances' && !isThreat ? best?.chances : undefined);
  const arrows = $derived.by((): Shape[] => {
    const move = best?.moves[0];
    if (!move || game.isPlaying || demo.isOn || peek.node) return [];
    // In check there is no threat to show, so Rust analyses the position itself.
    const isOfThreat = isThreat && analysis.target !== node?.fen;
    if (values.plan && !isSimple) return planOf(best.moves);
    if (!isOfThreat && !values.engineArrows) return [];
    return [{ color: isOfThreat ? 'red' : 'blue', from: move.slice(0, 2), to: move.slice(2, 4) }];
  });

  // Keeps the engine on the position you are looking at.
  $effect(() => {
    if (!analysis.isRunning || !node) return;
    if (isAnalysing) void analysis.look(node.fen, isThreat);
    else analysis.stop();
  });
  // People think longer than a phone waits.
  $effect(() => (game.isPlaying && game.kind !== 'bot' ? keepAwake() : undefined));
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
</script>

{#snippet player(side: Color, fen: string)}
  <PlayerStrip
    name={desk.nameOf(side)}
    {...desk.standingOf(side)}
    {side}
    {fen}
    time={game.isOpen ? game.time?.[side] : undefined}
    isActive={game.isPlaying && turnOf(fen) === side}
    isReversed={isTable && side === top}
  />
{/snippet}

{#snippet controls()}
  {#if replay.isOn}
    <ReplayPanel />
  {:else if desk.drill}
    <DrillPanel drill={desk.drill} />
  {:else}
    <GamePanel
      {game}
      onnew={() => desk.play()}
      onleave={() => desk.analyseGame()}
      onanalyse={() => {
        desk.analyseGame();
        void desk.report();
      }}
    />
  {/if}
{/snippet}

<svelte:document onvisibilitychange={() => (isAway = isPhone && document.hidden)} />

<div class="desk">
  {#if replay.isOn && compact.current}
    <header>
      <IconButton icon="back" label={t('Back to the game')} onclick={() => replay.stop()} />
      <h1>{t('Your mistakes')}</h1>
    </header>
  {:else if !game.isOpen}<TopBar />{/if}

  {#if node && shown}
    <main
      class={{
        game: game.isOpen,
        roomy: isSimple,
        'board-screen': game.isOpen || replay.isOn,
      }}
      style:--board-size={values.boardSize / 100}
      style:--bar={hasEvalBar && !small.current ? '30px' : '0px'}
    >
      <div
        class="board parts"
        data-column={boardColumn(layout)}
        style:order={small.current ? undefined : boardColumn(layout) * 2}
      >
        {@render player(top, shown.fen)}
        <div class={['play', isLine && values.lineLook]} dir="ltr">
          {#if hasEvalBar}<EvalBar score={study.scoreOf(node)} {chances} {orientation} />{/if}
          <Board
            node={shown}
            position={shown === node ? study.position : undefined}
            {orientation}
            {movable}
            premoves={game.isPlaying && !game.isShared && values.premoves}
            isReversed={isTable}
            {arrows}
            {label}
            isWrong={replay.isOn && replay.state === 'wrong'}
            onmove={play}
            onstep={replay.isOn ? undefined : desk.step}
            ondraw={(shapes) => shown === node && isFree && study.annotate(node.id, { shapes })}
          />
        </div>
        {@render player(orientation, shown.fen)}
        {#if demo.isOn}
          <div class="controls bar" dir="ltr" role="group" aria-label={demo.title}>
            <IconButton
              icon="back"
              label={t('Back')}
              caption={t('Back')}
              onclick={() => demo.step(-1)}
            />
            <IconButton
              icon="forward"
              label={t('Forward')}
              caption={t('Next')}
              onclick={() => demo.step(1)}
            />
            <p class="line">
              <b>{demo.title}:</b>
              {#each demo.moves as { san, color }, index (index)}
                <span class={{ now: index === demo.at - 1, ahead: index >= demo.at }}>
                  <San {san} {color} />
                </span>{' '}
              {/each}
            </p>
            <button type="button" onclick={() => desk.addDemo()}>
              <span class="on-phone"><Icon name="add" /></span>{t('Add to the game')}
            </button>
            <button type="button" class="primary" onclick={() => demo.stop()}>{t('Done')}</button>
          </div>
        {:else}
          <div class="controls bar" dir="ltr">
            {#if game.isOpen && compact.current}<GameMenu />{/if}
            {#if !replay.isOn}
              {#if !(compact.current && game.isOpen)}
                <IconButton
                  icon="first"
                  caption={t('Start')}
                  label={t('Go to the start')}
                  shortcut={showKey(values.keyStart)}
                  onclick={() => study.toStart()}
                />
              {/if}
              <IconButton
                icon="back"
                label={t('Back')}
                caption={t('Back')}
                shortcut={showKey(values.keyBack)}
                onclick={() => study.back()}
              />
              <IconButton
                icon="forward"
                label={t('Forward')}
                caption={t('Next')}
                shortcut={showKey(values.keyForward)}
                onclick={() => study.forward()}
              />
              {#if !(compact.current && game.isOpen)}
                <IconButton
                  icon="last"
                  caption={t('End')}
                  label={t('Go to the end')}
                  shortcut={showKey(values.keyEnd)}
                  onclick={() => study.toEnd()}
                />
              {/if}
            {/if}
            {const back = $derived(isSideLine ? study.branch?.parent : undefined)}
            {#if !(compact.current && (game.isOpen || back != null))}
              <IconButton
                icon="flip"
                label={t('Turn the board')}
                caption={t('Turn')}
                shortcut={showKey(values.keyFlip)}
                onclick={() => (desk.isFlipped = !desk.isFlipped)}
              />
            {/if}
            {#if !compact.current}
              <IconButton
                icon="move"
                label={t('Move the board')}
                title={t('Drag to move the board, or press Alt and an arrow key')}
                style="cursor: grab"
                onpointerdown={(event) => dock?.grab(event, 'board')}
                onkeydown={(event) => dock?.nudge(event, 'board')}
              />
            {/if}
            {#if game.isOpen && !compact.current}
              <IconButton icon="settings" label={t('Settings')} popovertarget={QUICK_SETTINGS} />
            {/if}
            {#if back != null}
              <button type="button" class="return" onclick={() => study.select(back)}>
                <span class="on-phone"><Icon name="undo" /></span>
                <Words long={t('Side line. Back to the game')} short={t('Back to the game')} />
              </button>
            {/if}
            <TypedMove onmove={type} />
          </div>
        {/if}
        <div class="visually-hidden">
          <p aria-live="polite">{shown.san ? speakSan(shown.san) : t('Start of the game')}</p>
          <p>{speakPosition(shown.fen)}</p>
        </div>
      </div>

      {#if !isFree && compact.current}
        <aside class="wide parts">
          {@render controls()}
          {#if game.isOpen}
            {#if small.current}<MoveStrip {study} />{:else}<MoveList {study} />{/if}
          {/if}
        </aside>
      {:else}
        <Dock
          bind:this={dock}
          {layout}
          {isAvailable}
          recent={desk.recent}
          onshow={desk.show}
          onchange={small.current
            ? undefined
            : (layout) => settings.set(layoutKey, writeLayout(layout))}
        >
          {#snippet panel(id)}
            {#if id === 'game'}
              {@render controls()}
            {:else if id === 'map'}
              <AnalysisMap {study} {review} {orientation} />
            {:else if id === 'engine'}
              <EnginePanel
                {analysis}
                {isSimple}
                {peek}
                fen={node.fen}
                ending={study.position?.ending}
                onplay={(moves) => study.play(...moves)}
                onadd={study.add}
                onsetup={() => (desk.dialog = 'setup')}
              />
            {:else if id === 'verdict'}
              <VerdictStrip {node} />
            {:else if id === 'report'}
              <ReportPanel />
            {:else if id === 'moves'}
              <MoveList {study} labels={review.labels} />
            {:else if id === 'openings'}
              <ExplorerPanel {node} />
            {:else if id === 'repertoire'}
              <RepertoirePanel />
            {:else}
              <Notes {study} {node} />
            {/if}
          {/snippet}
        </Dock>
      {/if}
    </main>
    {#if !replay.isOn}<QuickSettings />{/if}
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
    --board: round(down, min(100dvh - var(--rest), var(--share)) * var(--board-size), 8px);
    --rest: 190px;
    --share: 41vw;
    display: flex;
    flex: 1;
    gap: 16px;
    justify-content: center;
    min-height: 0;
    padding: 0 16px 16px;
  }

  /* No map beside the board, so the panels need only their smallest width on both sides. */
  .roomy,
  .game {
    --share: 100vw - 660px;
  }

  /* Columns are counted from the left in every language. */
  @media (min-width: 720.1px) {
    :global([dir='rtl']) main {
      flex-direction: row-reverse;
    }
  }

  /* Smaller screens use `.board-screen` of app.css. */
  @media (min-width: 720.1px) and (min-height: 500.1px) {
    .game {
      --rest: 160px;
      padding-top: 16px;
    }

    /* The buttons below a small board are wider than it. */
    .play {
      align-self: center;
    }

    /* A wide list of moves is only empty. */
    .game :global(.column) {
      max-width: 380px;
    }

    .game :global(.far) {
      max-width: calc(380px + var(--rail));
    }
  }

  .board {
    display: flex;
    flex: none;
    flex-direction: column;
    gap: 6px;
    width: min-content;
  }

  .play {
    --usual-light: var(--board-light);
    --usual-dark: var(--board-dark);
    display: flex;
    gap: 8px;
    padding: 4px;
    border: 3px solid transparent;
    border-radius: 10px;
  }

  .play > :global(.frame) {
    width: var(--board);
  }

  .border {
    border-color: var(--side-line);
    border-style: dashed;
  }

  .light > :global(.frame) {
    --board-light: color-mix(in oklab, var(--usual-light) 55%, white);
    --board-dark: color-mix(in oklab, var(--usual-dark) 55%, white);
  }

  /* The schemes choose a colour that is far from their squares. Mixed with white it is pale. */
  .color > :global(.frame) {
    --pale: color-mix(in oklab, var(--side-line) 55%, white);
    --board-light: color-mix(in oklab, var(--usual-light) 80%, var(--pale));
    --board-dark: color-mix(in oklab, var(--usual-dark) 45%, var(--pale));
  }

  .controls {
    display: flex;
    gap: 2px;
    align-items: center;
    min-height: 36px;
  }

  .controls > :global(form) {
    margin-inline-start: auto;
  }

  .controls > button {
    margin-inline-start: 6px;
    white-space: nowrap;
  }

  .line {
    flex: 1;
    margin-inline-start: 6px;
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

  .wide {
    display: flex;
    flex-direction: column;
    gap: 12px;
    min-height: 0;
  }

  @media (max-width: 1160px) {
    main {
      --share: 52vw;
    }

    .roomy,
    .game {
      --share: 56vw;
    }
  }

  @media (max-width: 720px) {
    main {
      --board: round(down, 100vw, 8px);
      display: flex;
      flex-direction: column;
      gap: 0;
      padding: 0;
      overflow-y: auto;
    }

    /* Its parts stand between the panels: the board above them, the buttons below. */
    .board {
      display: contents;
    }

    .board > :global(.strip) {
      flex: none;
      padding-inline: 12px;
    }

    .play {
      position: relative;
      flex: none;
      flex-direction: column;
      gap: 0;
      align-items: center;
      padding: 0;
      border: 0;
      border-radius: 0;
    }

    /* A border would make the board smaller. */
    .border::after {
      position: absolute;
      inset: 0;
      pointer-events: none;
      content: '';
      border: 3px dashed var(--side-line);
    }

    .controls {
      position: sticky;
      bottom: 0;
      z-index: 1;
      flex: none;
      flex-wrap: wrap;
      gap: 4px;
      order: 1;
      padding: 6px;
      background: var(--surface);
      border-top: 1px solid var(--border);
    }

    .controls > button {
      margin: 0;
    }

    .controls .line {
      flex: 1 0 100%;
      order: -1;
      padding: 4px 8px;
      margin: 0;
    }

    .controls .return {
      color: var(--side-line);
    }

    .board-screen .play {
      grid-area: board;
    }

    .board-screen .controls {
      position: static;
      background: none;
      border: 0;
    }

    .board-screen .board > :global(.strip) {
      grid-area: top;
    }

    .board-screen .play + :global(.strip) {
      grid-area: bottom;
    }

    .game .board > :global(.strip) {
      height: 52px;
      font-size: 1.0625rem;
    }

    .game .board > :global(.strip .clock) {
      padding: 3px 12px;
      font-size: 1.375rem;
    }

    /* Three buttons for you to look around, two for the game. */
    .game {
      --left: minmax(0, 1.5fr);
      --rest: 230px;
    }

    /* Or three, when a draw is possible. */
    .game:has(:global(.actions > :nth-child(3))) {
      --left: minmax(0, 1fr);
    }

    main.game .controls > :global(button),
    main.game :global(.actions button:not(.primary)) {
      min-width: 48px;
    }

    .game .wide > :global(ol) {
      grid-area: moves;
    }
  }

  /* The names have to make room for the panels. */
  @media (max-width: 720px) and (max-height: 740px) {
    main:not(.game) .board > :global(.strip) {
      display: none;
    }
  }

  /* A phone on its side: only the board and the panels fit. */
  @media (max-height: 500px) {
    .desk > :global(header),
    main:not(.game) .board > :global(.strip) {
      display: none;
    }

    .game .board > :global(.strip) {
      grid-area: top;
      padding-inline: 8px;
    }

    .game .play + :global(.strip) {
      grid-area: bottom;
    }

    main,
    .game {
      --rest: 80px;
      padding-top: 8px;
    }

    .board-screen {
      --rest-sideways: 24px;
    }

    .game {
      --ask-sideways: auto;
      --moves-sideways: minmax(0, 1fr);
    }

    .game .wide > :global(:last-child) {
      grid-area: moves;
      min-height: 0;
      margin: 0 8px 4px;
    }

    .board-screen .play {
      align-self: start;
      margin-bottom: calc(-1 * var(--board));
    }

    .board-screen .play > :global(.frame) {
      margin: 0;
    }
  }
</style>
