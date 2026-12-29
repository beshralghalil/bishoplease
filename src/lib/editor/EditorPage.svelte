<script lang="ts">
  import { t } from '../language/language.svelte';
  import Words from '../ui/Words.svelte';
  import { Chessground } from '@lichess-org/chessground';
  import '@lichess-org/chessground/assets/chessground.base.css';
  import type { Api } from '@lichess-org/chessground/api';
  import type { MouchEvent, Piece, Role } from '@lichess-org/chessground/types';
  import { untrack } from 'svelte';
  import * as api from '../api';
  import type { Color } from '../api';
  import '../board/board.css';
  import { getDesk } from '../desk.svelte';
  import { speakPosition } from '../moves/notation';
  import { settings } from '../settings/settings.svelte';
  import { compact } from '../ui/device';
  import Icon from '../ui/Icon.svelte';
  import IconButton from '../ui/IconButton.svelte';
  import { Lookup } from '../ui/lookup.svelte';
  import { notices } from '../ui/notices.svelte';
  import { EMPTY, fromFen, possibleRights, RIGHTS, START, toFen, type Setup } from './setup';

  const desk = getDesk();
  const { values } = $derived(settings);

  const ROLES: Role[] = ['king', 'queen', 'rook', 'bishop', 'knight', 'pawn'];
  const LETTERS = { king: 'K', queen: 'Q', rook: 'R', bishop: 'B', knight: 'N', pawn: 'P' };

  let setup = $state.raw<Setup>(fromFen(desk.drawn ?? desk.study.current?.fen ?? '') ?? START);
  let orientation = $state<Color>(desk.orientation);
  /** What a press on a square puts there. Without one, pieces are moved. */
  let tool = $state.raw<Piece | 'eraser'>();
  let ground: Api | undefined;

  const fen = $derived(toFen(setup));
  const possible = $derived(possibleRights(setup.placement));
  const position = new Lookup(() => fen, api.lookAt);
  const isReady = $derived(position.answer?.fen !== undefined && !position.isBusy);
  const isOver = $derived(position.answer?.ending != null);

  function load(next: Setup) {
    setup = next;
    ground?.set({ fen: next.placement });
  }

  const read = () => ground && (setup = { ...setup, placement: ground.getFen() });

  function toggle(right: string) {
    const { rights } = setup;
    setup = {
      ...setup,
      rights: rights.includes(right) ? rights.replace(right, '') : rights + right,
    };
  }

  function paste(event: Event & { currentTarget: HTMLInputElement }) {
    const input = event.currentTarget;
    const next = fromFen(input.value);
    if (next) load(next);
    else notices.tell(t('This is not a FEN.'));
    input.value = fen;
  }

  const isTool = (piece: Piece) =>
    typeof tool === 'object' && tool.role === piece.role && tool.color === piece.color;

  function drag(piece: Piece, event: MouchEvent) {
    ground?.state.dom.bounds.clear();
    ground?.dragNewPiece(piece, event, true);
  }

  function chessground(element: HTMLElement) {
    const board = Chessground(element, {
      fen: untrack(() => setup.placement),
      movable: { free: true, color: 'both', showDests: false },
      premovable: { enabled: false },
      draggable: { deleteOnDropOff: true },
      drawable: { enabled: false },
      highlight: { lastMove: false, check: false },
      events: { change: read },
    });
    ground = board;

    const put = (event: PointerEvent) => {
      board.state.dom.bounds.clear();
      const square = board.getKeyAtDomPos([event.clientX, event.clientY]);
      if (!tool || !square) return;
      const old = board.state.pieces.get(square);
      // The same piece again takes it away.
      const isSame = !!old && isTool(old);
      board.setPieces(new Map([[square, tool === 'eraser' || isSame ? undefined : tool]]));
      read();
    };
    // The board itself listens to these. It would pick the piece up.
    const keep = (event: Event) => tool && event.stopPropagation();
    element.addEventListener('pointerdown', put, true);
    element.addEventListener('mousedown', keep, true);
    element.addEventListener('touchstart', keep, { capture: true, passive: true });

    $effect(() => {
      board.set({ orientation, coordinates: values.coordinates });
      board.redrawAll();
    });
    $effect(() => {
      if (tool) board.selectSquare(null);
    });
    return () => {
      ground = undefined;
      board.destroy();
    };
  }
</script>

{#snippet palette(color: Color)}
  <div
    class="palette {color}"
    role="group"
    aria-label={t(color === 'white' ? 'White pieces' : 'Black pieces')}
  >
    {#each ROLES as role (role)}
      {const piece = $derived({ role, color })}
      <button
        type="button"
        class="quiet"
        aria-label={t('Put: {side}, {piece}', {
          side: t(color === 'white' ? 'White' : 'Black'),
          piece: t(role),
        })}
        aria-pressed={isTool(piece)}
        style:--piece="var(--piece-{color.charAt(0)}{LETTERS[role]})"
        onmousedown={(event) => drag(piece, event)}
        ontouchstart={(event) => drag(piece, event)}
        onclick={() => (tool = isTool(piece) ? undefined : piece)}
      ></button>
    {/each}
    {#if color === orientation}
      <IconButton
        icon="trash"
        label={t('Take pieces away')}
        aria-pressed={tool === 'eraser'}
        onclick={() => (tool = tool === 'eraser' ? undefined : 'eraser')}
      />
    {/if}
  </div>
{/snippet}

<div class="page">
  <header>
    <button type="button" class="leave" onclick={desk.leave}>
      <span class="on-phone"><Icon name="back" /></span><span class="words">{t('Back')}</span>
    </button>
    <h1>{t('Set up a position')}</h1>
    <!-- The bar at the bottom of a phone is full. -->
    {#if compact.current}
      <button
        type="button"
        class="picture"
        aria-label={t('From a picture')}
        onclick={() => desk.readPicture(fen)}
      >
        <Icon name="camera" />{t('Picture')}
      </button>
    {/if}
  </header>
  <main class="board-screen" style:--board-size={values.boardSize / 100}>
    <div class="board parts">
      {@render palette(orientation === 'white' ? 'black' : 'white')}
      <div class="frame" dir="ltr"><div class="ground" {@attach chessground}></div></div>
      {@render palette(orientation)}
      <p class="visually-hidden">{speakPosition(fen)}</p>
    </div>

    <section class="panel parts" aria-label={t('Position')}>
      <div class="options">
        <label class="turn">
          <span>{t('To move')}</span>
          <select
            value={setup.turn}
            onchange={({ currentTarget }) =>
              (setup = { ...setup, turn: currentTarget.value === 'black' ? 'black' : 'white' })}
          >
            <option value="white">{t('White')}</option>
            <option value="black">{t('Black')}</option>
          </select>
        </label>
        <fieldset>
          <legend class="visually-hidden">{t('Castling')}</legend>
          {#each RIGHTS as { right, label } (right)}
            {const isPossible = $derived(possible.includes(right))}
            <label class={{ muted: !isPossible }}>
              <input
                type="checkbox"
                disabled={!isPossible}
                checked={isPossible && setup.rights.includes(right)}
                onchange={() => toggle(right)}
              />
              {t(label)}
            </label>
          {/each}
        </fieldset>
        <input type="text" class="fen" aria-label={t('FEN')} value={fen} onchange={paste} />
      </div>
      <div class="ask">
        <p class={{ problem: position.problem }} aria-live="polite">
          {position.problem ?? (isOver ? t('The game is over here.') : '')}
        </p>
      </div>
      <div class="controls">
        <IconButton
          icon="flip"
          label={t('Turn the board')}
          caption={t('Turn')}
          onclick={() => (orientation = orientation === 'white' ? 'black' : 'white')}
        />
        <button type="button" onclick={() => load(START)}>
          <span class="on-phone"><Icon name="undo" /></span><Words
            long={t('Start position')}
            short={t('Start')}
          />
        </button>
        <button type="button" onclick={() => load({ ...setup, placement: EMPTY })}>
          <span class="on-phone"><Icon name="trash" /></span>{t('Clear')}
        </button>
        {#if !compact.current}
          <button type="button" onclick={() => desk.readPicture(fen)}>{t('From a picture')}</button>
        {/if}
      </div>
      <div class="actions">
        <button
          type="button"
          disabled={setup.placement === EMPTY}
          onclick={() => desk.findGames({ shown: { placement: setup.placement, by: 'squares' } })}
        >
          <span class="on-phone"><Icon name="search" /></span><Words
            long={t('Find games')}
            short={t('Games')}
          />
        </button>
        <button type="button" disabled={!isReady || isOver} onclick={() => desk.play(fen)}>
          <span class="on-phone"><Icon name="play" /></span><Words
            long={t('Play from here')}
            short={t('Play')}
          />
        </button>
        <button
          type="button"
          class="primary"
          disabled={!isReady}
          onclick={() => desk.openFrom(fen)}
        >
          {t('Analyse')}
        </button>
      </div>
    </section>
  </main>
</div>

<style>
  header {
    display: flex;
    flex-direction: row-reverse;
    gap: 12px;
    align-items: baseline;
    justify-content: space-between;
  }

  main {
    --board: round(down, min(100dvh - 230px, 58vw) * var(--board-size), 8px);
    display: grid;
    grid-template-columns: var(--board) minmax(260px, 420px);
    gap: 20px;
    align-items: start;
  }

  .frame {
    width: var(--board);
    aspect-ratio: 1;
  }

  .ground {
    width: 100%;
    height: 100%;
    overflow: hidden;
    touch-action: none;
    border-radius: 4px;
  }

  .palette {
    display: grid;
    grid-template-columns: repeat(7, 48px);
    gap: 4px;
    padding: 4px 0;
  }

  .palette > :global(button) {
    display: grid;
    place-items: center;
    aspect-ratio: 1;
    touch-action: none;
    background-image: var(--piece);
    background-size: cover;
  }

  .palette > :global(button[aria-pressed='true']) {
    background-color: var(--accent-soft);
    border-color: var(--accent);
  }

  section,
  .options {
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  section {
    padding: 16px;
  }

  .ask {
    min-height: 1.5em;
    font-weight: 600;
  }

  .problem {
    color: var(--danger);
  }

  fieldset {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
    padding: 0;
    margin: 0;
    border: 0;
  }

  label {
    display: flex;
    gap: 8px;
    align-items: center;
  }

  .turn {
    justify-content: space-between;
  }

  .fen {
    width: 100%;
    font-size: 0.875rem;
  }

  .controls,
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  @media (max-width: 720px), (max-height: 500px) {
    main {
      --rest: 374px;
      --rest-sideways: 60px;
    }

    header {
      flex-direction: row;
      justify-content: start;
    }

    .leave {
      min-width: 44px;
      min-height: 44px;
      padding: 10px;
      background: none;
      border: 0;
    }

    .picture {
      display: flex;
      gap: 6px;
      align-items: center;
    }

    .palette {
      grid-area: bottom;
      grid-template-columns: repeat(7, minmax(0, 48px));
      justify-content: center;
    }

    .palette:first-child {
      grid-area: top;
    }

    .options {
      grid-area: line;
      gap: 8px;
      padding: 4px 16px;
      font-size: 0.875rem;
    }

    fieldset {
      grid-template-columns: repeat(2, auto);
      gap: 6px 12px;
    }

    .fen {
      padding-block: 4px;
    }
  }

  @media (max-height: 500px) {
    .palette {
      grid-template-columns: repeat(7, 38px);
      padding: 0;
    }

    fieldset {
      grid-template-columns: repeat(4, auto);
    }
  }

  /* To move and castling share a line. */
  @media (max-width: 720px) {
    /* Leaves room for the word on the filled button. */
    main .controls :global(button),
    main .actions button:not(.primary) {
      min-width: 48px;
    }

    .options {
      display: grid;
      grid-template-columns: auto minmax(0, 1fr);
      align-items: center;
    }

    .turn {
      flex-direction: column;
      gap: 2px;
      align-items: start;
    }

    .fen {
      grid-column: 1 / -1;
    }
  }
</style>
