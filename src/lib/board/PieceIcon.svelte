<script lang="ts">
  import type { Color } from '../api';

  /** `letter`: K, Q, R, B, N or P. As large as the text around it. */
  let { letter, color }: { letter: string; color: Color } = $props();
</script>

<i style:background-image="var(--icon-{color.charAt(0)}{letter})"></i>

<style>
  i {
    display: inline-block;
    flex: none;
    width: var(--piece-size, 1.3em);
    height: var(--piece-size, 1.3em);
    vertical-align: -0.28em;
    background-position: center;
    background-size: contain;
    background-repeat: no-repeat;
  }
</style>
