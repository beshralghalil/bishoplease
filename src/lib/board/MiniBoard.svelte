<script lang="ts">
  import type { Color } from '../api';
  import { readPieces } from '../moves/notation';

  let { fen, orientation }: { fen: string; orientation: Color } = $props();

  const pieces = $derived(readPieces(fen));
  const place = (index: number) => (orientation === 'white' ? index : 7 - index) * 12.5;
</script>

<div class="board squares" dir="ltr" aria-hidden="true">
  {#each pieces as { letter, file, row } (`${file}${row}`)}
    <i
      style:left="{place(file)}%"
      style:top="{place(row)}%"
      style:background-image="var(--piece-{letter < 'a' ? 'w' : 'b'}{letter.toUpperCase()})"
    ></i>
  {/each}
</div>

<style>
  .board {
    position: relative;
    width: 100%;
    aspect-ratio: 1;
    overflow: hidden;
    border-radius: 4px;
  }

  i {
    position: absolute;
    width: 12.5%;
    height: 12.5%;
    background-size: cover;
  }
</style>
