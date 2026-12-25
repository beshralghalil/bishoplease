<script lang="ts">
  import type { Color } from '../api';
  import { formatTime } from '../play/clock';
  import { settings } from '../settings/settings.svelte';
  import PieceIcon from './PieceIcon.svelte';
  import { captured } from './material';

  interface Props {
    name: string;
    side: Color;
    fen: string;
    time?: number;
  }

  let { name, side, fen, time }: Props = $props();

  const taken = $derived(captured(fen, side));
  const enemy = $derived(side === 'white' ? 'black' : 'white');
</script>

<div class="strip">
  <span class="name">{name}</span>
  {#if settings.values.captured}
    <span class="captured" role="img" aria-label="{taken.pieces.length} pieces captured">
      {#each taken.pieces as piece, index (index)}
        <span class={{ first: piece !== taken.pieces[index - 1] }}>
          <PieceIcon letter={piece.toUpperCase()} color={enemy} />
        </span>
      {/each}
    </span>
    {#if taken.lead}<span class="muted numbers">+{taken.lead}</span>{/if}
  {/if}
  {#if time !== undefined}
    <span class={['clock', 'numbers', { short: time < 20_000 }]} role="timer">
      {formatTime(time)}
    </span>
  {/if}
</div>

<style>
  .strip {
    display: flex;
    gap: 8px;
    align-items: center;
    height: 28px;
  }

  .name {
    overflow: hidden;
    font-weight: 600;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .captured {
    display: flex;
    padding-left: 8px;
  }

  .captured span {
    --piece-size: 20px;
    display: flex;
    margin-left: -8px;
  }

  .captured .first {
    margin-left: 1px;
  }

  .clock {
    margin-left: auto;
    padding: 0 8px;
    font-size: 1.125rem;
    font-weight: 650;
    background: var(--raised);
    border: 1px solid var(--border);
    border-radius: 6px;
  }

  .short {
    color: var(--danger);
    border-color: var(--danger);
  }
</style>
