<script lang="ts">
  import type { Snippet } from 'svelte';
  import { show } from './load';

  interface Props {
    picture: HTMLCanvasElement;
    /** On the picture. */
    handles: Snippet;
    /** Beside it. */
    children: Snippet;
  }

  let { picture, handles, children }: Props = $props();
</script>

<div class="sides">
  <div
    class="frame"
    dir="ltr"
    style:--ratio={picture.width / picture.height}
    {@attach show(picture)}
  >
    {@render handles()}
  </div>
  {@render children()}
</div>

<style>
  .sides {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(240px, 360px);
    gap: 28px;
    align-items: start;
  }

  .frame {
    position: relative;
    width: min(100%, (100dvh - 200px) * var(--ratio));
    aspect-ratio: var(--ratio);
  }

  .frame > :global(canvas) {
    display: block;
    width: 100%;
    height: 100%;
    border-radius: 4px;
  }

  @media (max-width: 720px) {
    .sides {
      grid-template-columns: minmax(0, 1fr);
    }

    .frame {
      justify-self: center;
      width: min(100%, 60dvh * var(--ratio));
    }
  }
</style>
