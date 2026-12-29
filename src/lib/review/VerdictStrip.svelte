<script lang="ts">
  import type { MoveNode } from '../api';
  import { getDesk } from '../desk.svelte';
  import ScoreChip from '../map/ScoreChip.svelte';
  import { moveNumber } from '../moves/notation';
  import San from '../moves/San.svelte';
  import { describeEnding } from '../play/endings';
  import Chances from '../people/Chances.svelte';
  import Finds from '../people/Finds.svelte';
  import { settings } from '../settings/settings.svelte';
  import { showKey } from '../settings/shortcuts';
  import Badge from './Badge.svelte';
  import Reasons from './Reasons.svelte';
  import { isBad, isBlunt, SENTENCES } from './judge';

  let { node }: { node: MoveNode } = $props();

  const desk = getDesk();
  const { review, study } = desk;
  const { values } = $derived(settings);
  const verdict = $derived(review.verdictOf(node));
  const from = $derived(study.nodes.get(node.parent ?? -1));
  const score = $derived(study.scoreOf(node));
  const had = $derived(from && study.evalOf(from));
  const has = $derived(study.evalOf(node));
  const { number, color } = $derived(moveNumber(node.fen));
  const ending = $derived(study.position?.ending);
  const reviewed = $derived(review.report.moves.find((move) => move.node.id === node.id));
</script>

{#if verdict}
  {const { label, before, after, best, drop, depth } = $derived(verdict)}
  {#key node.id}
    <div class="verdict">
      <h3>
        <Badge {label} isSilent />
        <span style:color="var(--{label})" aria-live="polite">
          {number}{color === 'white' ? '.' : '…'}
          <San san={node.san} {color} />
          {SENTENCES[label]}
        </span>
        {#if score}<ScoreChip {score} />{/if}
      </h3>
      <p title="The engine looked {depth} moves ahead">
        {#if label === 'book' && node.opening}{node.opening}.{/if}
        {#if drop >= 1}
          Winning chances went from <b class="numbers">{Math.round(before)}%</b> to
          <b class="numbers">{Math.round(after)}%</b>.
        {/if}
        {#if best && best !== node.san}
          <b><San san={best} {color} /></b> was {drop < 1 ? 'about as good' : 'better'}.
        {:else if best && label !== 'book'}
          The engine would play this too.
        {/if}
      </p>
      {#if ending && isBad(label)}
        <p>{describeEnding(ending)}.</p>
      {/if}
      {#if from && had && has && label !== 'book'}
        <Reasons {from} {node} {label} before={had} after={has} />
      {/if}
      {#if from && best}<Finds fen={from.fen} {best} played={node.san} />{/if}
      <Chances fen={node.fen} />
      <div class="actions">
        {#if isBlunt(label) && has?.moves.length}
          <button type="button" title={showKey(values.keyWhy)} onclick={() => desk.showWhy()}>
            Show why
          </button>
        {/if}
        {#if best && best !== node.san}
          <button type="button" title={showKey(values.keyBest)} onclick={() => desk.showBest()}>
            Show best
          </button>
        {/if}
        {#if reviewed && isBlunt(label)}
          <button type="button" onclick={() => desk.retry([reviewed], color)}>Retry</button>
        {/if}
        {#if review.isComplete}
          <button
            type="button"
            class="primary"
            title={showKey(values.keyMoment)}
            disabled={!desk.nextMoment}
            onclick={() => desk.toNextMoment()}
          >
            Next key move
          </button>
        {/if}
      </div>
    </div>
  {/key}
{:else}
  <p class="empty muted">
    {node.parent === null ? 'Step to a move to see how good it was.' : 'Looking at this move…'}
  </p>
{/if}

<style>
  .verdict {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 10px 14px 12px;
    /* The first moments of a search are often wrong. */
    animation: appear 0.15s 0.35s backwards;
  }

  @keyframes appear {
    from {
      visibility: hidden;
      opacity: 0;
    }
  }

  h3 {
    --badge: 1.6rem;
    display: flex;
    gap: 8px;
    align-items: center;
    font-size: 1rem;
    font-weight: 650;
  }

  h3 span {
    flex: 1;
  }

  h3 > :global(.chip) {
    flex: none;
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-top: 2px;
  }

  .actions .primary {
    margin-left: auto;
  }

  p,
  button {
    font-size: 0.875rem;
  }

  button {
    padding: 4px 10px;
  }

  .empty {
    padding: 12px 14px;
  }
</style>
