<script lang="ts">
  import * as api from '../api';
  import type { Eval, MoveNode } from '../api';
  import { moveNumber, showSan } from '../moves/notation';
  import { settings } from '../settings/settings.svelte';
  import { Lookup } from '../ui/lookup.svelte';
  import { isBad, type Label } from './judge';
  import { reasonsFor } from './reasons';

  interface Props {
    from: MoveNode;
    node: MoveNode;
    label: Label;
    before: Eval;
    after: Eval;
  }

  let { from, node, label, before, after }: Props = $props();

  /** The engine changes its mind often in the first moments. */
  const PAUSE = 150;
  const isBest = $derived(before.moves[0] === node.uci);
  const gains = new Lookup(
    () => ({ fen: from.fen, played: [node.uci, ...after.moves], best: before.moves, isBest }),
    ({ fen, played, best, isBest }) =>
      Promise.all([api.explainLine(fen, played), isBest ? null : api.explainLine(fen, best)]),
    PAUSE,
  );
  const reasons = $derived.by(() => {
    if (!gains.answer) return [];
    const [done, best] = gains.answer;
    const facts = {
      color: moveNumber(node.fen).color,
      isBad: isBad(label),
      isAnswer: from.san.includes('x'),
      before: before.score,
      after: after.score,
      done,
      best,
      bestSan: isBest ? undefined : before.san[0],
    };
    return reasonsFor(facts, (san) => showSan(san, settings.values.notation === 'symbols'));
  });
</script>

{#if reasons.length > 0}
  <p>{reasons.join(' ')}</p>
{/if}

<style>
  p {
    font-size: 0.875rem;
  }
</style>
