<script lang="ts">
  import type { Block, Color, Run } from '../api';
  import MiniBoard from '../board/MiniBoard.svelte';

  interface Props {
    blocks: Block[];
    orientation: Color;
    /** Goes to a position the text names. */
    ongo: (moves: string[]) => void;
  }

  let { blocks, orientation, ongo }: Props = $props();
</script>

{#snippet text(runs: Run[])}
  {#each runs as { text, bold, to }, index (index)}
    {#if to}
      <button type="button" class={['link', { bold }]} onclick={() => ongo(to)}>{text}</button>
    {:else if bold}<b>{text}</b>{:else}{text}{/if}
  {/each}
{/snippet}

<div lang="en" dir="ltr">
  {#each blocks as block, index (index)}
    {#if block.kind === 'heading'}
      <h3>{block.text}</h3>
    {:else if block.kind === 'board'}
      <figure>
        <MiniBoard fen={block.fen} {orientation} />
        <figcaption class="muted">{@render text(block.runs)}</figcaption>
      </figure>
    {:else}
      <p class={block.kind}>{@render text(block.runs)}</p>
    {/if}
  {/each}
</div>

<style>
  div {
    display: flow-root;
  }

  p,
  h3,
  figure {
    margin: 0 0 12px;
  }

  p {
    max-width: 68ch;
    line-height: 1.55;
  }

  .item {
    display: list-item;
    margin-inline-start: 1.2em;
    list-style: disc;
  }

  h3 {
    margin-top: 20px;
  }

  figure {
    display: grid;
    grid-template-columns: 160px minmax(0, 1fr);
    gap: 14px;
    align-items: center;
  }

  figcaption {
    font-size: 0.875rem;
  }

  button {
    font: inherit;
  }

  .bold {
    font-weight: 700;
  }
</style>
