<script lang="ts">
  import type { Color } from '../api';

  /** `letter`: K, Q, R, B, N or P. As large as the text around it. */
  let { letter, color }: { letter: string; color: Color } = $props();
</script>

<i class={color} style:--white="var(--piece-w{letter})" style:--black="var(--piece-b{letter})"></i>

<style>
  i {
    display: inline-block;
    flex: none;
    width: var(--piece-size, 1.3em);
    height: var(--piece-size, 1.3em);
    vertical-align: -0.28em;
  }

  .white {
    background: var(--white) center / contain no-repeat;
  }

  /* A flat shape, because black lines and details disappear on a dark background. */
  .black {
    background: var(--black-piece);
    mask: var(--black) center / contain no-repeat;
  }
</style>
