<script lang="ts">
  /** Won, drawn and lost games, or White, draws and Black. */
  interface Props {
    parts: [number, number, number];
    labels: [string, string, string];
  }

  let { parts, labels }: Props = $props();

  const total = $derived(parts[0] + parts[1] + parts[2]);
  const shares = $derived(parts.map((part) => (total ? (part / total) * 100 : 0)));
  const text = $derived(
    labels.map((label, index) => `${label} ${Math.round(shares[index]!)}%`).join(', '),
  );
</script>

<span class="bar numbers" role="img" aria-label={text} title={text}>
  {#each shares as share, index (index)}
    <span class="part-{index}" style:flex-grow={share}>{share >= 18 ? Math.round(share) : ''}</span>
  {/each}
</span>

<style>
  .bar {
    display: flex;
    height: 18px;
    overflow: hidden;
    font-size: 0.75rem;
    line-height: 16px;
    border: 1px solid var(--border);
    border-radius: 4px;
  }

  .bar > span {
    flex-basis: 0;
    text-align: center;
  }

  .part-0 {
    color: var(--on-white-side);
    background: var(--white-side);
  }

  .part-1 {
    background: var(--even-side);
  }

  .part-2 {
    color: var(--on-black-side);
    background: var(--black-side);
  }
</style>
