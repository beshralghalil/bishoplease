<script lang="ts">
  import { t } from '../language/language.svelte';
  import { LABELS, type Label } from './judge';

  /** `isSilent`: the name stands next to it. */
  let { label, isSilent = false }: { label: Label; isSilent?: boolean } = $props();

  /** Drawn, not typed, so they look the same everywhere. */
  const SHAPES: Partial<Record<Label, string>> = {
    best: 'M10 3.6l1.9 4.1 4.5.5-3.3 3.1.9 4.4L10 13.5l-4 2.2.9-4.4-3.3-3.1 4.5-.5z',
    excellent: 'M8.6 14.8 4.6 10.7l1.7-1.7 2.2 2.3 5.1-5.6 1.8 1.6z',
    good: 'M8.6 14.8 4.6 10.7l1.7-1.7 2.2 2.3 5.1-5.6 1.8 1.6z',
    book: 'M9.3 6.5C8 5.5 6.2 5.2 4.3 5.4v8.2c1.9-.2 3.7.1 5 1.1zM10.7 6.5c1.3-1 3.1-1.3 5-1.1v8.2c-1.9-.2-3.7.1-5 1.1z',
    miss: 'M6.7 5 10 8.3 13.3 5 15 6.7 11.7 10l3.3 3.3-1.7 1.7-3.3-3.3L6.7 15 5 13.3 8.3 10 5 6.7z',
  };
  const { name, symbol } = $derived(LABELS[label]);
</script>

<svg
  viewBox="0 0 20 20"
  style:--quality="var(--{label})"
  role={isSilent ? undefined : 'img'}
  aria-hidden={isSilent}
  aria-label={isSilent ? undefined : t(name)}
>
  {#if !isSilent}<title>{t(name)}</title>{/if}
  {#if SHAPES[label]}
    <path d={SHAPES[label]} />
  {:else}
    <text x="10" y="14.5">{symbol}</text>
  {/if}
</svg>

<style>
  svg {
    display: block;
    flex: none;
    width: var(--badge, 1.15em);
    height: var(--badge, 1.15em);
    /* Not a circle in the drawing: WebKit leaves the last colour around the new symbol. */
    background: var(--quality);
    border-radius: 50%;
  }

  path,
  text {
    fill: var(--on-quality);
  }

  text {
    font-size: 13px;
    font-weight: 800;
    text-anchor: middle;
    letter-spacing: -0.5px;
  }
</style>
