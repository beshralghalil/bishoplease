<script lang="ts">
  import { t } from '../language/language.svelte';
  import { untrack } from 'svelte';
  import { Chessground } from '@lichess-org/chessground';
  import '@lichess-org/chessground/assets/chessground.base.css';
  import type { DrawBrushes, DrawShape } from '@lichess-org/chessground/draw';
  import type { Dests, Key } from '@lichess-org/chessground/types';
  import type { Color, MoveNode, NodeState, Shape } from '../api';
  import { turnOf } from '../moves/notation';
  import Badge from '../review/Badge.svelte';
  import Icon from '../ui/Icon.svelte';
  import type { Label } from '../review/judge';
  import { settings } from '../settings/settings.svelte';
  import './board.css';
  import { drawArrows } from './arrow';
  import { wheelSteps } from './wheel';

  interface Props {
    node: MoveNode;
    /** Missing until the legal moves are known. */
    position: NodeState | undefined;
    orientation: Color;
    /** Whose pieces can be moved. */
    movable: Color | undefined;
    /** Whether those pieces can also be moved before it is their turn. */
    premoves?: boolean;
    /** Drawn by the engine. The person cannot erase them. */
    arrows: Shape[];
    /** How good the last move was, shown on its square. */
    label?: Label;
    /** Marks the last move in red. */
    isWrong?: boolean;
    /** The pieces of the side at the top face a player who sits there. */
    isReversed?: boolean;
    onmove: (uci: string) => void;
    ondraw: (shapes: Shape[]) => void;
    /** Scrolling goes through the moves. Without it, the page scrolls. */
    onstep?: (by: 1 | -1) => void;
  }

  let {
    node,
    position,
    orientation,
    movable,
    premoves = false,
    arrows,
    label,
    isWrong = false,
    isReversed = false,
    onmove,
    ondraw,
    onstep,
  }: Props = $props();

  const wheel = wheelSteps();

  function scroll(event: WheelEvent) {
    // With Ctrl it zooms, and a held button moves a piece or draws.
    if (!onstep || !settings.values.scrollSteps || event.ctrlKey || event.buttons) return;
    event.preventDefault();
    const by = wheel(event);
    if (by && !promotion) onstep(by);
  }

  /** From the left and the top, in squares. */
  const target = $derived.by(() => {
    const [file, row] = ['abcdefgh'.indexOf(node.uci.charAt(2)), 8 - Number(node.uci.charAt(3))];
    return orientation === 'white' ? { file, row } : { file: 7 - file, row: 7 - row };
  });

  let promotion = $state.raw<{ move: string; file: number; color: Color }>();

  const PROMOTIONS = [
    { letter: 'q', name: t('Queen') },
    { letter: 'n', name: t('Knight') },
    { letter: 'r', name: t('Rook') },
    { letter: 'b', name: t('Bishop') },
  ];

  /**
   * What the board library calls green is drawn without holding a key. Here that is a yellow
   * arrow or a red square, so those names change places.
   */
  function swap(color: string, isArrow: boolean): string {
    const usual = isArrow ? 'yellow' : 'red';
    if (color === 'green') return usual;
    return color === usual ? 'green' : color;
  }

  const BRUSHES = Object.fromEntries(
    ['green', 'red', 'blue', 'yellow'].map((name) => {
      const color = `var(--mark-${swap(name, true)})`;
      return [name, { key: name, color, opacity: 0.8, lineWidth: 10 }];
    }),
  ) as DrawBrushes;

  const toDrawn = ({ color, from, to }: Shape): DrawShape => ({
    orig: from as Key,
    dest: (to ?? undefined) as Key | undefined,
    brush: swap(color, Boolean(to)),
  });
  const fromDrawn = ({ orig, dest, brush }: DrawShape): Shape => ({
    color: swap(brush ?? 'green', Boolean(dest)),
    from: orig,
    to: dest ?? null,
  });

  /** Squares are coloured under the pieces. The library would draw a circle over them. */
  const marked = (shapes: Shape[]) =>
    new Map(
      shapes.filter(({ to }) => !to).map(({ from, color }) => [from as Key, `mark-${color}`]),
    );

  let putBack = () => {};

  function choose(letter?: string) {
    if (letter && promotion) onmove(promotion.move + letter);
    else putBack();
    promotion = undefined;
  }

  function chessground(element: HTMLElement) {
    const drawn = new MutationObserver(
      ([change]) => change && drawArrows(change.target as Element),
    );
    const ground = Chessground(element, {
      // So nothing flies in from the usual start.
      fen: untrack(() => node.fen),
      movable: {
        free: false,
        events: {
          after: (from, to, { premove }) => {
            const isPawn = ground.state.pieces.get(to)?.role === 'pawn';
            if (isPawn && /[18]$/.test(to) && !settings.values.autoQueen && !premove) {
              const file = 'abcdefgh'.indexOf(to.charAt(0));
              const color = to.endsWith('8') ? 'white' : 'black';
              promotion = { move: from + to, file, color };
            } else {
              onmove(from + to);
            }
          },
        },
      },
      drawable: {
        brushes: BRUSHES,
        onChange: (drawn) => {
          const shapes = drawn.map(fromDrawn);
          ground.set({ highlight: { custom: marked(shapes) } });
          ondraw(shapes);
        },
      },
      events: {
        // Called again whenever the whole board is drawn again.
        insert: ({ shapes }) => {
          const group = shapes?.querySelector('g');
          if (!group) return;
          drawn.disconnect();
          drawn.observe(group, { childList: true });
          drawArrows(group);
        },
      },
    });
    // The board library only notices a new size. When something beside the board comes or goes,
    // the board moves, and clicks would land on the square next to it.
    element.addEventListener('pointerdown', () => ground.state.dom.bounds.clear(), true);

    // Reading a prop here would build a new board on every move.
    let shown: number | undefined;
    const show = () => {
      // A premove answers the next move only, not a takeback or a look around.
      const isNext = node.id === shown || node.parent === shown;
      if (!isNext || !premoves || !movable) ground.cancelPremove();
      shown = node.id;
      ground.set({
        fen: node.fen,
        turnColor: turnOf(node.fen),
        check: position?.check ?? false,
        premovable: { enabled: premoves },
        lastMove: [node.uci.slice(0, 2), node.uci.slice(2, 4)].filter(Boolean) as Key[],
        movable: {
          color: position || premoves ? movable : undefined,
          dests: new Map(Object.entries(position?.destinations ?? {})) as Dests,
        },
        // Setting a position also clears the drawing, so both go together.
        drawable: { shapes: node.shapes.map(toDrawn) },
        highlight: { custom: marked(node.shapes) },
      });
      if (premoves && position?.turn === movable) ground.playPremove();
    };
    putBack = show;

    $effect(() => {
      const { values } = settings;
      ground.set({
        orientation,
        coordinates: values.coordinates,
        highlight: { lastMove: values.lastMove },
        animation: { enabled: values.animation > 0, duration: values.animation },
        movable: { showDests: values.legalDots },
        draggable: { enabled: values.moveBy !== 'click' },
        selectable: { enabled: values.moveBy !== 'drag' },
      });
      ground.redrawAll();
      // The old board may still have a drawing to do. It would mark new arrows as drawn, and this
      // board would never show them.
      requestAnimationFrame(() => (ground.state.drawable.prevSvgHash = 'unknown'));
    });
    $effect(show);
    $effect(() => ground.setAutoShapes(arrows.map(toDrawn)));

    return () => {
      drawn.disconnect();
      ground.destroy();
    };
  }
</script>

<svelte:window onkeydown={(event) => event.key === 'Escape' && promotion && choose()} />

<div class={['frame', { wrong: isWrong, reversed: isReversed }]} dir="ltr" onwheel={scroll}>
  <div class="board" {@attach chessground}></div>
  {#if isWrong && node.uci}
    <div
      class="label cross"
      style:left="{(target.file + 1) * 12.5}%"
      style:top="{target.row * 12.5}%"
    >
      <Icon name="close" />
    </div>
  {:else if label && node.uci}
    <div class="label" style:left="{(target.file + 1) * 12.5}%" style:top="{target.row * 12.5}%">
      <Badge {label} />
    </div>
  {/if}
  {#if promotion}
    {const { file, color } = $derived(promotion)}
    <button type="button" class="cancel" aria-label={t('Cancel promotion')} onclick={() => choose()}
    ></button>
    <div
      class={['promotion', { bottom: color !== orientation }]}
      style:left="{(orientation === 'white' ? file : 7 - file) * 12.5}%"
      role="group"
      aria-label={t('Promote to')}
    >
      {#each PROMOTIONS as { letter, name } (letter)}
        <button
          type="button"
          aria-label={name}
          title={name}
          style:background-image="var(--piece-{color.charAt(0)}{letter.toUpperCase()})"
          onclick={() => choose(letter)}
        ></button>
      {/each}
    </div>
  {/if}
</div>

<style>
  .frame {
    position: relative;
    width: 100%;
    aspect-ratio: 1;
  }

  .board {
    width: 100%;
    height: 100%;
    overflow: hidden;
    border-radius: 4px;
  }

  /* On the corner of the square, next to the piece and not over it. */
  .label {
    --badge: 100%;
    position: absolute;
    z-index: 10;
    width: 4.6%;
    aspect-ratio: 1;
    pointer-events: none;
    border-radius: 50%;
    box-shadow:
      0 0 0 1.5px #ffffff,
      0 2px 5px rgb(0 0 0 / 45%);
    translate: -50% -50%;
  }

  .wrong :global(square.last-move) {
    background: color-mix(in srgb, var(--blunder) 60%, transparent);
  }

  .cross {
    display: grid;
    place-items: center;
    color: var(--on-quality);
    background: var(--blunder);
  }

  .cancel,
  .promotion {
    position: absolute;
    z-index: 20;
  }

  .cancel {
    inset: 0;
    background: rgb(0 0 0 / 40%);
    border: 0;
  }

  .promotion {
    top: 0;
    display: flex;
    flex-direction: column;
    width: 12.5%;
  }

  .promotion.bottom {
    top: auto;
    bottom: 0;
    flex-direction: column-reverse;
  }

  .reversed .promotion.bottom button {
    rotate: 180deg;
  }

  .promotion button {
    aspect-ratio: 1;
    padding: 0;
    background-color: var(--raised);
    background-size: cover;
    border-radius: 4px;
  }
</style>
