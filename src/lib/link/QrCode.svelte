<script lang="ts">
  import { drawQr } from './qr';

  let { text, label }: { text: string; label: string } = $props();

  const { size, path } = $derived(drawQr(text));
</script>

<svg viewBox="0 0 {size} {size}" role="img" aria-label={label}><path d={path} /></svg>

<style>
  /* Cameras want dark on light, whatever the colours of the app. */
  svg {
    display: block;
    width: 220px;
    margin-bottom: 8px;
    background: #fff;
    border-radius: 8px;
    fill: #000;
    shape-rendering: crispEdges;
  }
</style>
