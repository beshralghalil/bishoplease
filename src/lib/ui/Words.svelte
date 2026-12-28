<script lang="ts">
  /** What a button says. A phone has room for the short text, but reads out the long one. */
  let { long, short }: { long: string; short: string } = $props();
</script>

<span class="words">{long}</span><span class="on-phone" aria-hidden="true">{short}</span>
