<script lang="ts">
  import { tick } from 'svelte';
  import type { Color } from '../api';
  import MiniBoard from '../board/MiniBoard.svelte';
  import { settings } from '../settings/settings.svelte';
  import type { Study } from '../study.svelte';
  import IconButton from '../ui/IconButton.svelte';
  import Line from './Line.svelte';
  import { MapView, setMapView } from './view.svelte';

  let { study, orientation }: { study: Study; orientation: Color } = $props();

  // One map per study, for as long as the app runs.
  // svelte-ignore state_referenced_locally
  const view = setMapView(new MapView(study));

  const PREVIEW_DELAY = 250;
  const PREVIEW_SIZE = 200;
  const GAPS = { tight: '0px', normal: '3px', wide: '8px' };

  let naming = $state(false);
  let preview = $state.raw<{ fen: string; x: number; y: number }>();
  let timer: ReturnType<typeof setTimeout> | undefined;

  const isEmpty = $derived(study.nodes.size <= 1);
  /** What the name button names: the side line you are in, or this move. */
  const named = $derived(study.branch ?? study.current);
  const showsAll = $derived(settings.values.mapOpen === 'all');

  function follow(list: HTMLElement) {
    $effect(() => {
      void study.currentId;
      if (!settings.values.mapFollow) return;
      void tick().then(() => {
        list.querySelector('[aria-current=true]')?.scrollIntoView({ block: 'nearest' });
      });
    });
  }

  function point(event: PointerEvent) {
    const target = event.target instanceof Element ? event.target.closest('[data-move]') : null;
    clearTimeout(timer);
    preview = undefined;
    const node = study.nodes.get(Number(target?.getAttribute('data-move') ?? -1));
    if (!target || !node || !settings.values.mapPreview || event.pointerType === 'touch') return;
    timer = setTimeout(() => {
      const { left, bottom, top } = target.getBoundingClientRect();
      const fits = bottom + PREVIEW_SIZE + 8 < innerHeight;
      preview = {
        fen: node.fen,
        x: Math.min(left, innerWidth - PREVIEW_SIZE - 8),
        y: fits ? bottom + 6 : top - PREVIEW_SIZE - 6,
      };
    }, PREVIEW_DELAY);
  }

  function hidePreview() {
    clearTimeout(timer);
    preview = undefined;
  }

  function rename(event: SubmitEvent) {
    event.preventDefault();
    const text = new FormData(event.currentTarget as HTMLFormElement).get('name');
    if (named) void study.rename(named.id, String(text));
    naming = false;
  }

  function toggleAll() {
    view.reset();
    settings.set('mapOpen', showsAll ? 'current' : 'all');
  }

  const focus = (input: HTMLInputElement) => input.select();
</script>

<section class="panel" aria-label="Analysis map">
  <header>
    <h2>Map</h2>
    <button type="button" class="quiet all" aria-pressed={showsAll} onclick={toggleAll}>
      Unfold all
    </button>
    <IconButton
      icon="name"
      label={study.branch ? 'Name this branch' : 'Name this move'}
      disabled={!study.currentId}
      onclick={() => (naming = !naming)}
    />
    <IconButton
      icon="promote"
      label="Make this the main line"
      disabled={!study.branch}
      onclick={() => study.promote(study.currentId)}
    />
    <IconButton
      icon="trash"
      label="Delete from this move on"
      shortcut="Delete"
      disabled={!study.currentId}
      onclick={() => study.delete(study.currentId)}
    />
  </header>
  {#if naming && named}
    <form onsubmit={rename}>
      <input
        type="text"
        name="name"
        maxlength="80"
        value={named.name}
        aria-label="Name for {named.san}"
        placeholder="Such as: Fried Liver Attack"
        onkeydown={(event) => event.key === 'Escape' && (naming = false)}
        {@attach focus}
      />
      <button type="submit" class="primary">Save name</button>
    </form>
  {/if}
  <!-- Only shows a picture of what is already in the text. -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div
    class="lines"
    style:--gap={GAPS[settings.values.mapSpacing]}
    onpointerover={point}
    onpointerleave={hidePreview}
    onscroll={hidePreview}
    onclickcapture={hidePreview}
    {@attach follow}
  >
    {#if isEmpty}
      <p class="muted">
        Play a move on the board. Go back and try another, and it appears here as a branch.
      </p>
    {:else}
      <Line first={0} />
    {/if}
  </div>
</section>

{#if preview}
  <div
    class="preview"
    style:left="{preview.x}px"
    style:top="{preview.y}px"
    style:width="{PREVIEW_SIZE}px"
  >
    <MiniBoard fen={preview.fen} {orientation} />
  </div>
{/if}

<style>
  section {
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
  }

  header {
    display: flex;
    gap: 2px;
    align-items: center;
    padding: 8px 8px 8px 16px;
    border-bottom: 1px solid var(--border);
  }

  h2 {
    margin-right: auto;
  }

  .all {
    padding-inline: 10px;
    white-space: nowrap;
    font-size: 0.875rem;
  }

  form {
    display: flex;
    gap: 8px;
    padding: 8px 16px;
    border-bottom: 1px solid var(--border);
  }

  input {
    flex: 1;
    min-width: 0;
  }

  .lines {
    flex: 1;
    min-height: 0;
    padding: 8px 14px 24px;
    overflow-y: auto;
    overflow-x: hidden;
  }

  .muted {
    padding: 8px 2px;
  }

  .preview {
    position: fixed;
    z-index: 30;
    padding: 4px;
    pointer-events: none;
    background: var(--raised);
    border-radius: 8px;
    box-shadow: 0 6px 24px rgb(20 12 36 / 30%);
  }
</style>
