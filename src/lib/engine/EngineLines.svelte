<script lang="ts">
  import type { Color, Line } from '../api';
  import { formatScore } from './score';

  let { lines, turn }: { lines: Line[]; turn: Color } = $props();

  const best = $derived(lines[0]);
</script>

<section aria-label="Engine">
  <p>
    {#if best}
      Depth {best.depth} · {(best.nps / 1_000_000).toFixed(1)}M positions/s
    {:else}
      Thinking…
    {/if}
  </p>
  <ol>
    {#each lines as line (line.rank)}
      <li><strong>{formatScore(line.score, turn)}</strong> {line.moves.join(' ')}</li>
    {/each}
  </ol>
</section>

<style>
  section {
    padding: 12px;
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 8px;
  }

  p {
    margin: 0 0 8px;
    color: var(--muted);
  }

  ol {
    /* Fixed height, so the page does not jump while the engine starts. */
    height: 78px;
    margin: 0;
    padding: 0;
    list-style: none;
    font-variant-numeric: tabular-nums;
  }

  li {
    overflow: hidden;
    line-height: 26px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  strong {
    display: inline-block;
    min-width: 56px;
  }
</style>
