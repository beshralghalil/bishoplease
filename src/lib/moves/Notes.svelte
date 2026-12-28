<script lang="ts">
  import type { MoveNode } from '../api';
  import { t } from '../language/language.svelte';
  import type { Study } from '../study.svelte';
  import { MOVE_SYMBOLS, POSITION_SYMBOLS, symbolText, toggleSymbol } from './notation';

  let { study, node }: { study: Study; node: MoveNode } = $props();

  const SAVE_DELAY = 800;
  let save: (() => void) | undefined;
  let timer: ReturnType<typeof setTimeout> | undefined;

  function flush() {
    clearTimeout(timer);
    save?.();
    save = undefined;
  }

  function write(event: Event & { currentTarget: HTMLTextAreaElement }) {
    const { id } = node;
    const comment = event.currentTarget.value.trim();
    save = () => void study.annotate(id, { comment });
    clearTimeout(timer);
    timer = setTimeout(flush, SAVE_DELAY);
  }

  /** Shows the saved comment, but never replaces text while it is being typed. */
  function show(area: HTMLTextAreaElement) {
    let shown: number | undefined;
    $effect(() => {
      const { id, comment } = node;
      if (id !== shown || document.activeElement !== area) area.value = comment;
      shown = id;
    });
    return flush;
  }
</script>

<section class="panel" aria-label={t('Notes on this move')}>
  <textarea
    rows="2"
    aria-label={t('Comment')}
    placeholder={t('Write what you think about this move')}
    oninput={write}
    onblur={flush}
    {@attach show}></textarea>
  {#each [MOVE_SYMBOLS, POSITION_SYMBOLS] as group, index (index)}
    <div class="symbols">
      {#each group as { code, label } (code)}
        <button
          type="button"
          class="quiet"
          title={t(label)}
          aria-label={t(label)}
          aria-pressed={node.symbols.includes(code)}
          disabled={index === 0 && node.parent === null}
          onclick={() => study.annotate(node.id, { symbols: toggleSymbol(node.symbols, code) })}
        >
          {symbolText(code)}
        </button>
      {/each}
    </div>
  {/each}
  <p class="muted">{t('Drag with the right mouse button to draw arrows on the board.')}</p>
</section>

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 10px 16px 12px;
  }

  textarea {
    width: 100%;
    resize: vertical;
  }

  .symbols {
    display: flex;
    justify-content: space-between;
  }

  .symbols button {
    min-width: 2rem;
    padding: 2px;
    font-weight: 600;
  }

  p {
    font-size: 0.8125rem;
  }
</style>
