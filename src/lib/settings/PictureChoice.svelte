<script lang="ts">
  import { t } from '../language/language.svelte';
  import type { Preview } from './definitions';
  import { settings } from './settings.svelte';
  import { boardColors, pieceUrl } from './theme';

  interface Props {
    id: string;
    preview: Preview;
    options: readonly { value: string; label: string }[];
    value: string;
    onchange: (value: string) => void;
  }

  let { id, preview, options, value, onchange }: Props = $props();

  const PIECES = ['wN', 'bQ', 'bN', 'wK'];
</script>

{#snippet board(theme: string, set: string)}
  <span
    class="picture board"
    data-scheme={settings.values.scheme}
    style:--board-light={boardColors(theme, settings.values)[0]}
    style:--board-dark={boardColors(theme, settings.values)[1]}
  >
    {#each PIECES as piece (piece)}
      <img src={pieceUrl(set, piece)} alt="" />
    {/each}
  </span>
{/snippet}

<div class="choices" role="radiogroup" aria-labelledby="{id}-label">
  {#each options as option (option.value)}
    <label>
      <input
        type="radio"
        class="visually-hidden"
        name={id}
        value={option.value}
        checked={option.value === value}
        onchange={() => onchange(option.value)}
      />
      {#if preview === 'board'}
        {@render board(option.value, settings.values.pieceSet)}
      {:else if preview === 'pieces'}
        {@render board(settings.values.boardTheme, option.value)}
      {:else}
        <span class="picture scheme" data-scheme={option.value}>
          <span class="squares"></span>
          <span class="lines"><i></i><i></i><i></i></span>
        </span>
      {/if}
      {t(option.label)}
    </label>
  {/each}
</div>

<style>
  .choices {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(104px, 1fr));
    gap: 8px;
    width: 100%;
  }

  label {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: 6px;
    align-items: center;
    padding: 8px 4px;
    font-size: 0.8125rem;
    text-align: center;
    border: 2px solid transparent;
    border-radius: 8px;
    cursor: pointer;
  }

  label:hover {
    background: var(--accent-soft);
  }

  label:has(:checked) {
    font-weight: 600;
    background: var(--accent-soft);
    border-color: var(--accent);
  }

  label:has(:focus-visible) {
    outline: 2px solid var(--accent);
    outline-offset: 2px;
  }

  .picture {
    width: 80px;
    height: 80px;
    overflow: hidden;
    border-radius: 4px;
  }

  .board {
    display: grid;
    grid-template-columns: 1fr 1fr;
    background: conic-gradient(
      var(--board-dark) 25%,
      var(--board-light) 0 50%,
      var(--board-dark) 0 75%,
      var(--board-light) 0
    );
  }

  img {
    width: 40px;
    height: 40px;
  }

  .scheme {
    display: flex;
    gap: 6px;
    align-items: center;
    padding: 8px;
    background: light-dark(oklch(93.5% var(--tint) var(--hue)), oklch(22% var(--tint) var(--hue)));
    border: 1px solid var(--border);
  }

  .squares {
    flex: none;
    width: 36px;
    height: 36px;
  }

  .lines {
    display: grid;
    flex: 1;
    gap: 5px;
  }

  i {
    height: 7px;
    background: light-dark(var(--accent-light), var(--accent-dark));
    border-radius: 2px;
  }

  i:nth-child(2) {
    background: var(--side-line);
  }

  i:nth-child(3) {
    background: light-dark(oklch(47% var(--tint) var(--hue)), oklch(77% var(--tint) var(--hue)));
  }
</style>
