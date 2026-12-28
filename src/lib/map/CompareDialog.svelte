<script lang="ts">
  import type { Color, MoveNode } from '../api';
  import MiniBoard from '../board/MiniBoard.svelte';
  import { t } from '../language/language.svelte';
  import { moveNumber } from '../moves/notation';
  import San from '../moves/San.svelte';
  import Badge from '../review/Badge.svelte';
  import type { Review } from '../review/review.svelte';
  import type { Study } from '../study.svelte';
  import Dialog from '../ui/Dialog.svelte';
  import IconButton from '../ui/IconButton.svelte';
  import { lineThrough, splitOf } from './lines';
  import ScoreChip from './ScoreChip.svelte';

  interface Props {
    study: Study;
    review: Review;
    orientation: Color;
    onclose: () => void;
  }

  let { study, review, orientation, onclose }: Props = $props();

  // The lines stay the same while this is open.
  // svelte-ignore state_referenced_locally
  const { nodes, path, currentId } = study;
  const split = splitOf(nodes, currentId);
  const options = (split?.children ?? []).flatMap((id) => nodes.get(id) ?? []);
  const yours = options.find(({ id }) => path.has(id)) ?? options[0];

  let chosen = $state([yours?.id, options.find((option) => option !== yours)?.id]);
  /** How many moves after the split. */
  let at = $state(1);

  /** From the split on. The line you are in goes through the move you are at. */
  function lineOf(first: number | undefined): MoveNode[] {
    if (first === undefined) return [];
    const line = lineThrough(nodes, path.has(first) ? currentId : first);
    return line.slice(line.findIndex(({ id }) => id === first));
  }
  const lines = $derived(chosen.map(lineOf));
  const longest = $derived(Math.max(...lines.map((line) => line.length)));

  function step(by: 1 | -1) {
    at = Math.min(longest, Math.max(1, at + by));
  }

  function numberOf(node: MoveNode, index: number): string {
    const { number, color } = moveNumber(node.fen);
    if (color === 'white') return `${number}.`;
    return index ? '' : `${number}…`;
  }

  function open(node: MoveNode) {
    onclose();
    void study.select(node.id, false);
  }

  function onkeydown(event: KeyboardEvent) {
    const by = { ArrowLeft: -1, ArrowRight: 1 }[event.key];
    if (!by || event.target instanceof HTMLSelectElement) return;
    event.preventDefault();
    step(by as 1 | -1);
  }
</script>

<svelte:window {onkeydown} />

<Dialog title={t('Compare two lines')} width="860px" {onclose}>
  <div class="lines">
    {#each lines as line, side (side)}
      {const shown = $derived(line[Math.min(at, line.length) - 1])}
      <section aria-label={side ? t('Second line') : t('First line')}>
        <select
          dir="ltr"
          bind:value={chosen[side]}
          aria-label={side ? t('Second line') : t('First line')}
        >
          {#each options as option (option.id)}
            <option value={option.id}>{numberOf(option, 0)} {option.san} {option.name}</option>
          {/each}
        </select>
        {#if shown}
          {const label = $derived(review.labelOf(shown))}
          {const score = $derived(study.scoreOf(shown))}
          <MiniBoard fen={shown.fen} {orientation} />
          <p class="state">
            {#if label}<Badge {label} isSilent />{/if}
            <b dir="ltr">
              {numberOf(shown, 0)}
              <San san={shown.san} color={moveNumber(shown.fen).color} />
            </b>
            {#if at > line.length}<span class="muted">{t('ends here')}</span>{/if}
            {#if score}<ScoreChip {score} />{/if}
          </p>
          <p class="moves" dir="ltr">
            {#each line as node, index (node.id)}
              <button
                type="button"
                class="quiet"
                aria-current={node === shown}
                tabindex={node === shown ? 0 : -1}
                onclick={() => (at = index + 1)}
              >
                {numberOf(node, index)}
                <San san={node.san} color={moveNumber(node.fen).color} />
              </button>
            {/each}
          </p>
          <button type="button" onclick={() => open(shown)}>{t('Go to this position')}</button>
        {/if}
      </section>
    {/each}
  </div>
  <div class="steps" dir="ltr">
    <IconButton icon="back" label={t('Back')} disabled={at === 1} onclick={() => step(-1)} />
    <span class="muted numbers">
      {t('Move {at} of {total} after the lines split', { at, total: longest })}
    </span>
    <IconButton
      icon="forward"
      label={t('Forward')}
      disabled={at >= longest}
      onclick={() => step(1)}
    />
  </div>
</Dialog>

<style>
  .lines {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 20px;
  }

  section {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .state {
    --badge: 1.25rem;
    display: flex;
    gap: 8px;
    align-items: center;
    min-height: 28px;
  }

  .state > :global(.chip) {
    margin-inline-start: auto;
  }

  .moves {
    flex: 1;
    max-height: 84px;
    overflow-y: auto;
    font-size: 0.875rem;
  }

  .moves button {
    padding: 1px 4px;
    font-size: inherit;
  }

  .moves [aria-current='true'] {
    background: var(--accent-soft);
  }

  .steps {
    display: flex;
    gap: 12px;
    align-items: center;
    justify-content: center;
  }
</style>
