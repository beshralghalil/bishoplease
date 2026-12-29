<script lang="ts">
  import * as api from '../api';
  import type { Line } from '../api';
  import { t } from '../language/language.svelte';
  import { showFrom } from '../moves/notation';
  import { settings } from '../settings/settings.svelte';
  import { Lookup } from '../ui/lookup.svelte';
  import { book } from './book.svelte';
  import { sharedStart, shortName, type Course } from './course.svelte';

  interface Props {
    course: Course;
    onpractise: (title: string, lines: Line[]) => void;
    onadd: (lines: Line[]) => void;
  }

  let { course, onpractise, onadd }: Props = $props();

  const { name, moves: start } = $derived(course.opening);
  const found = new Lookup(
    () => ({ name, isInstalled: book.isInstalled }),
    ({ name }) => api.openingVariations(name),
  );
  const isSymbols = $derived(settings.values.notation === 'symbols');
  const isOpen = (line: Line) =>
    line.moves.length === course.line.length &&
    sharedStart(line.moves, course.line) >= line.moves.length;
</script>

{#if found.problem}
  <p role="alert">{found.problem}</p>
{:else if found.answer}
  {#each found.answer as variation, index (variation.name)}
    <details open={course.variation ? variation.name === course.variation : index === 0}>
      <summary>
        <b>{variation.name}</b>
        <span class="muted numbers">{variation.lines.length}</span>
      </summary>
      <div class="row">
        <button
          type="button"
          onclick={() => onpractise(`${name}: ${variation.name}`, variation.lines)}
        >
          {t('Practise all {n}', { n: variation.lines.length })}
        </button>
        <button type="button" onclick={() => onadd(variation.lines)}>
          {t('Add to my repertoire')}
        </button>
      </div>
      <ul>
        {#each variation.lines as line (line)}
          {const short = $derived(shortName(line.name, name, variation.name))}
          <li>
            <button
              type="button"
              class="quiet"
              aria-current={isOpen(line)}
              onclick={() => course.follow(line.moves)}
            >
              {#if short}<b>{short}</b>{/if}
              <span class="muted">
                <bdi>
                  {showFrom(line.moves, sharedStart(line.moves, start), isSymbols) ||
                    showFrom(line.moves, 0, isSymbols)}
                </bdi>
              </span>
            </button>
          </li>
        {/each}
      </ul>
    </details>
  {/each}
{/if}

<style>
  details {
    border-bottom: 1px solid var(--border);
  }

  summary {
    display: flex;
    gap: 8px;
    justify-content: space-between;
    padding: 10px 4px;
    cursor: pointer;
  }

  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    padding: 2px 4px 8px;
  }

  .row button {
    padding: 4px 10px;
    font-size: 0.875rem;
  }

  ul {
    padding-bottom: 8px;
  }

  li button {
    display: grid;
    gap: 2px;
    justify-items: start;
    width: 100%;
    padding: 7px 8px;
    font-size: 0.875rem;
    text-align: start;
  }

  li button[aria-current='true'] {
    background: var(--raised);
    box-shadow: inset 3px 0 var(--accent);
  }
</style>
