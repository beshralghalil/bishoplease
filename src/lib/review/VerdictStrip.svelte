<script lang="ts">
  import type { MoveNode } from '../api';
  import { getDesk } from '../desk.svelte';
  import Finds from '../people/Finds.svelte';
  import { moveNumber, showSan } from '../moves/notation';
  import { settings } from '../settings/settings.svelte';
  import { showKey } from '../settings/shortcuts';
  import { isBad, LABELS } from './judge';

  let { node }: { node: MoveNode } = $props();

  const desk = getDesk();
  const { review } = desk;
  const verdict = $derived(review.verdictOf(node));
  const from = $derived(desk.study.nodes.get(node.parent ?? -1));
  const san = (text: string) => showSan(text, settings.values.notation === 'symbols');
  const name = $derived.by(() => {
    const { number, color } = moveNumber(node.fen);
    return `${number}${color === 'white' ? '.' : '…'} ${san(node.san)}`;
  });
</script>

{#if verdict}
  {const { label, before, after, drop, best, depth } = $derived(verdict)}
  {#key node.id}
    <section class="panel" aria-label="Verdict on {node.san}">
      <h2>
        <span class="move">{name}</span>
        <span class={label} aria-live="polite">{LABELS[label].name} {LABELS[label].symbol}</span>
        <span class="depth muted numbers" title="How many moves ahead the engine looked">
          Depth {depth}
        </span>
      </h2>
      <p>
        {#if label === 'best'}
          The engine would play this too.
        {:else}
          Winning chances went from <b class="numbers">{Math.round(before)}%</b> to
          <b class="numbers">{Math.round(after)}%</b>.
          {#if best}{san(best)} was {drop < 1 ? 'about as good' : 'better'}.{/if}
        {/if}
      </p>
      {#if from && best}<Finds fen={from.fen} {best} played={node.san} />{/if}
      {#if label !== 'best'}
        <div>
          {#if isBad(label)}
            <button
              type="button"
              title={showKey(settings.values.keyWhy)}
              onclick={() => desk.showWhy()}
            >
              Show why
            </button>
          {/if}
          <button
            type="button"
            title={showKey(settings.values.keyBest)}
            onclick={() => desk.showBest()}
          >
            Show the best line
          </button>
        </div>
      {/if}
    </section>
  {/key}
{/if}

<style>
  section {
    display: flex;
    flex: none;
    flex-direction: column;
    gap: 6px;
    padding: 10px 16px 12px;
    /* The first moments of a search are often wrong. */
    animation: appear 0.15s 0.35s backwards;
  }

  @keyframes appear {
    from {
      visibility: hidden;
      opacity: 0;
    }
  }

  h2,
  div {
    display: flex;
    gap: 8px;
    align-items: baseline;
  }

  .depth {
    margin-left: auto;
    font-size: 0.8125rem;
    font-weight: 400;
  }

  .best {
    color: var(--best);
  }

  .inaccuracy {
    color: var(--inaccuracy);
  }

  .mistake {
    color: var(--mistake);
  }

  .blunder {
    color: var(--blunder);
  }

  p,
  button {
    font-size: 0.875rem;
  }

  button {
    padding: 3px 10px;
  }
</style>
