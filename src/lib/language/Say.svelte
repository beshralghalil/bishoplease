<script lang="ts">
  import type { Snippet } from 'svelte';
  import { showNumber, template } from './language.svelte';

  interface Props {
    /** `{move}` in it is the snippet with this name, and `{n}` the number that picks the plural. */
    text: string;
    n?: number;
    [part: string]: Snippet | string | number | undefined;
  }

  let { text, n, ...parts }: Props = $props();
</script>

{#each template(text, n).split(/\{(\w+)\}/) as part, at (at)}
  {const show = $derived(parts[part])}
  <!-- prettier-ignore -->
  {#if at % 2 === 0}{part}{:else if part === 'n'}{showNumber(n ?? 0)}{:else if typeof show === 'function'}<bdi>{@render show()}</bdi>{/if}
{/each}
