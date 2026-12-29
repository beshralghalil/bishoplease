<script lang="ts">
  import type { Color } from '../api';
  import { t } from '../language/language.svelte';
  import { formatTime } from '../play/clock';
  import { settings } from '../settings/settings.svelte';
  import PieceIcon from './PieceIcon.svelte';
  import { captured } from './material';

  interface Props {
    name: string;
    /** Such as `GM`. */
    title?: string;
    rating?: string;
    side: Color;
    fen: string;
    time?: number;
    /** It is their move in a game that is being played. */
    isActive?: boolean;
    /** For a player on the other side of the device. */
    isReversed?: boolean;
  }

  let { name, title, rating, side, fen, time, isActive, isReversed }: Props = $props();

  const taken = $derived(captured(fen, side));
  const enemy = $derived(side === 'white' ? 'black' : 'white');
</script>

<div class={['strip', { active: isActive, reversed: isReversed }]}>
  {#if title}<b class="title">{title}</b>{/if}
  <span class="name" dir="auto">{name}</span>
  {#if rating}<span class="muted numbers">({rating})</span>{/if}
  {#if settings.values.captured}
    <span
      class="captured"
      role="img"
      aria-label={t('{n} pieces captured', { n: taken.pieces.length })}
    >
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

  .reversed {
    rotate: 180deg;
  }

  .name {
    overflow: hidden;
    font-weight: 600;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .title {
    padding: 0 5px;
    font-size: 0.8125rem;
    color: var(--on-accent);
    background: var(--accent);
    border-radius: 4px;
  }

  .captured {
    display: flex;
    padding-inline-start: 8px;
  }

  .captured span {
    --piece-size: 20px;
    display: flex;
    margin-inline-start: -8px;
  }

  .captured .first {
    margin-inline-start: 1px;
  }

  .clock {
    margin-inline-start: auto;
    padding: 0 8px;
    font-size: 1.125rem;
    font-weight: 650;
    background: var(--raised);
    border: 1px solid var(--border);
    border-radius: 6px;
  }

  .active .clock {
    color: var(--on-accent);
    background: var(--accent);
    border-color: var(--accent);
  }

  .active .short,
  .short {
    color: var(--danger);
    background: var(--raised);
    border-color: var(--danger);
  }
</style>
