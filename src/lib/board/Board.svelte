<script lang="ts">
  import { Chessground } from '@lichess-org/chessground';
  import type { Dests, Key } from '@lichess-org/chessground/types';
  import '@lichess-org/chessground/assets/chessground.base.css';
  import '@lichess-org/chessground/assets/chessground.brown.css';
  import '@lichess-org/chessground/assets/chessground.cburnett.css';
  import type { Position } from '../api';

  interface Props {
    position: Position;
    lastMove?: string;
    onmove: (from: string, to: string) => void;
  }

  let { position, lastMove, onmove }: Props = $props();

  function chessground(element: HTMLElement) {
    const ground = Chessground(element, {
      movable: { free: false, events: { after: (from, to) => onmove(from, to) } },
      premovable: { enabled: false },
    });

    $effect(() => {
      ground.set({
        fen: position.fen,
        turnColor: position.turn,
        check: position.check,
        lastMove: lastMove ? ([lastMove.slice(0, 2), lastMove.slice(2, 4)] as Key[]) : [],
        movable: {
          color: position.turn,
          dests: new Map(Object.entries(position.destinations)) as Dests,
        },
      });
    });

    return () => ground.destroy();
  }
</script>

<div class="board" {@attach chessground}></div>

<style>
  .board {
    width: 100%;
    aspect-ratio: 1;
  }
</style>
