<script lang="ts">
  import { people } from './people.svelte';
</script>

{#if !people.isInstalled}
  <div>
    <p>
      The model of people is a small network that learned from millions of games. It plays like
      people of any rating, and knows what they would find.
    </p>
    <button type="button" disabled={people.progress !== undefined} onclick={() => people.install()}>
      {people.progress === undefined
        ? 'Get the model of people (21 MB)'
        : `Downloading ${people.progress}%`}
    </button>
    <p class="muted">Maia-3 by the University of Toronto, AGPL-3.0. Works offline after that.</p>
  </div>
{/if}

<style>
  div {
    display: flex;
    flex-direction: column;
    gap: 8px;
    align-items: start;
  }

  .muted {
    font-size: 0.8125rem;
  }
</style>
