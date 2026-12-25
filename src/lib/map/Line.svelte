<script lang="ts">
  import { showSan, moveNumber } from '../moves/notation';
  import { settings } from '../settings/settings.svelte';
  import Icon from '../ui/Icon.svelte';
  import Self from './Line.svelte';
  import { splitLine } from './lines';
  import Move from './Move.svelte';
  import ScoreChip from './ScoreChip.svelte';
  import { getMapView } from './view.svelte';

  /** `first`: the first move of this line. */
  let { first }: { first: number } = $props();

  const PREVIEW = 5;

  const view = getMapView();
  const { study } = view;
  const stretches = $derived(splitLine(study.nodes, first));

  function preview(id: number): string {
    const words: string[] = [];
    let node = study.nodes.get(id);
    for (let index = 0; node && index < PREVIEW; index++) {
      const { number, color } = moveNumber(node.fen);
      const label = color === 'white' ? `${number}. ` : index ? '' : `${number}… `;
      words.push(label + showSan(node.san, settings.values.notation === 'symbols'));
      node = study.nodes.get(node.children[0] ?? -1);
    }
    return words.join(' ') + (node ? ' …' : '');
  }
</script>

{#each stretches as { moves, alternatives } (moves[0]?.id)}
  <div class="stretch">
    {#each moves as node, index (node.id)}<Move {node} isFirst={index === 0} />{/each}
  </div>
  {#if alternatives.length}
    <ul>
      {#each alternatives as id (id)}
        {const node = $derived(study.nodes.get(id))}
        {const isOpen = $derived(view.isOpen(id))}
        {const score = $derived(settings.values.mapScores ? view.score(id) : undefined)}
        <li class={{ inside: study.path.has(id) }}>
          <div class="head">
            <button
              type="button"
              class="quiet toggle"
              aria-expanded={isOpen}
              aria-label="{isOpen ? 'Fold' : 'Unfold'} {node?.name || node?.san}"
              disabled={study.path.has(id)}
              onclick={() => view.toggle(id)}
            >
              <Icon name={isOpen ? 'down' : 'right'} />
            </button>
            {#if score}<ScoreChip {score} />{/if}
            {#if isOpen}
              {#if node?.name}<strong>{node.name}</strong>{/if}
            {:else}
              <button type="button" class="folded" data-move={id} onclick={() => study.select(id)}>
                {#if node?.name}<strong>{node.name}</strong>{/if}
                <span class="preview">{preview(id)}</span>
                {#if view.lines(id) > 1}<span class="count">{view.lines(id)} lines</span>{/if}
              </button>
            {/if}
          </div>
          {#if isOpen}<div class="body"><Self first={id} /></div>{/if}
        </li>
      {/each}
    </ul>
  {/if}
{/each}

<style>
  .stretch {
    padding-block: var(--gap);
    line-height: 1.75;
    /* Long games: rows out of sight cost nothing. */
    content-visibility: auto;
    contain-intrinsic-height: auto 2em;
  }

  ul {
    margin: 0 0 var(--gap) 10px;
  }

  li {
    position: relative;
    padding-left: 14px;
    border-left: 2px solid var(--border);
  }

  /* The elbow that ties a branch to the move it replaces. */
  li::before {
    position: absolute;
    top: calc(var(--gap) + 0.8rem);
    left: 0;
    width: 10px;
    border-top: 2px solid var(--border);
    content: '';
  }

  li:last-child {
    border-color: transparent;
  }

  li:last-child::after {
    position: absolute;
    top: 0;
    left: -2px;
    height: calc(var(--gap) + 0.8rem + 2px);
    border-left: 2px solid var(--border);
    content: '';
  }

  li.inside::before,
  li.inside:last-child::after {
    border-color: var(--accent);
  }

  .head {
    display: flex;
    gap: 6px;
    align-items: center;
    padding-block: var(--gap);
  }

  .toggle {
    padding: 2px;
    color: var(--muted);
  }

  .toggle:disabled {
    opacity: 1;
  }

  .folded {
    display: flex;
    flex: 1;
    gap: 8px;
    align-items: baseline;
    min-width: 0;
    padding: 2px 6px;
    text-align: left;
    background: none;
    border: 0;
  }

  .folded:hover {
    background: var(--accent-soft);
  }

  strong {
    flex: none;
    max-width: 50%;
    overflow: hidden;
    font-weight: 650;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .preview {
    overflow: hidden;
    color: var(--muted);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .count {
    flex: none;
    margin-left: auto;
    font-size: 0.8125rem;
    color: var(--accent);
  }

  .body {
    padding-left: 4px;
  }
</style>
