<script lang="ts">
  import type { Color, Score } from '../api';
  import { describeScore, formatScore, whiteShare } from '../engine/score';
  import { t } from '../language/language.svelte';

  interface Props {
    score: Score | undefined;
    chances: [number, number, number] | null | undefined;
    orientation: Color;
  }

  let { score, chances, orientation }: Props = $props();

  const [white, draw] = $derived.by(() => {
    if (chances) return [chances[0] / 10, chances[1] / 10];
    return [(score ? whiteShare(score) : 0.5) * 100, 0];
  });
  const percent = (value: number) => `${Math.round(value)}%`;
  const text = $derived.by(() => {
    if (chances) {
      return t('White wins {white}, draw {draw}, Black wins {black}', {
        white: percent(white),
        draw: percent(draw),
        black: percent(100 - white - draw),
      });
    }
    return score ? describeScore(score) : t('No evaluation yet');
  });
</script>

<div
  class={['bar', { flipped: orientation === 'black' }]}
  role="img"
  aria-label={text}
  title={text}
>
  <div class="black" style:flex-grow={100 - white - draw}></div>
  <div class="draw" style:flex-grow={draw}></div>
  <div class="white" style:flex-grow={white}></div>
  {#if score && !chances}
    <span class={['numbers', { low: score.value >= 0 }]}>
      {formatScore(score).replace(/[+−]|(?<=\.\d)\d/g, '')}
    </span>
  {/if}
</div>

<style>
  .bar {
    position: relative;
    display: flex;
    flex-direction: column;
    width: 26px;
    overflow: hidden;
    border: 1px solid var(--border);
    border-radius: 4px;
  }

  .bar > div {
    flex-basis: 0;
    transition: flex-grow 0.25s;
  }

  .flipped {
    flex-direction: column-reverse;
  }

  .black {
    background: var(--black-side);
  }

  .draw {
    background: #8f8b85;
  }

  .white {
    background: var(--white-side);
  }

  span {
    position: absolute;
    top: 4px;
    width: 100%;
    font-size: 0.6875rem;
    font-weight: 600;
    color: var(--on-black-side);
    text-align: center;
  }

  /* The number sits on the colour of the side that is better. */
  .low,
  .flipped span:not(.low) {
    top: auto;
    bottom: 4px;
  }

  .low {
    color: var(--on-white-side);
  }

  .flipped .low {
    top: 4px;
    bottom: auto;
  }

  /* A thin line above the board of a phone, so the board gets the whole width. */
  @media (max-width: 720px) {
    .bar {
      flex-direction: row-reverse;
      width: 100%;
      height: 16px;
      border-width: 0;
      border-radius: 0;
    }

    .flipped {
      flex-direction: row;
    }

    .bar span {
      inset: 0 6px 0 auto;
      width: auto;
      line-height: 16px;
    }

    .bar .low,
    .flipped span:not(.low) {
      inset: 0 auto 0 6px;
    }

    .flipped .low {
      inset: 0 6px 0 auto;
    }
  }
</style>
