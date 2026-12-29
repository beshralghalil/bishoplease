<script lang="ts">
  import type { Color } from '../api';
  import { getDesk } from '../desk.svelte';
  import { t } from '../language/language.svelte';
  import { formatTime } from '../play/clock';
  import { keepAwake } from '../ui/awake';
  import { isPhone } from '../ui/device';
  import IconButton from '../ui/IconButton.svelte';

  const desk = getDesk();
  const { clock } = desk;

  /** Each player has half of the keyboard. */
  const LEFT = /^(Digit[1-5]|Key[QWERTASDFGZXCVB]|ShiftLeft)$/;
  const RIGHT = /^(Digit[6-90]|Key[YUIOPHJKLNM]|ShiftRight)$/;

  const isStanding = $derived(clock.state === 'paused' || clock.state === 'over');

  $effect(() => (clock.state === 'running' ? keepAwake() : undefined));
  $effect(() => () => clock.pause());

  /** One key for both players. The left one starts. */
  function next() {
    if (clock.state === 'paused') clock.resume();
    else clock.press(clock.state === 'ready' ? 'white' : clock.side);
  }

  function onkeydown(event: KeyboardEvent) {
    if (desk.dialog || event.repeat || event.ctrlKey || event.metaKey || event.altKey) return;
    if (event.code === 'Space') next();
    else if (event.code === 'Escape') {
      if (clock.state === 'running') clock.pause();
      else clock.resume();
    } else if (LEFT.test(event.code)) clock.press('black');
    else if (RIGHT.test(event.code)) clock.press('white');
    else return;
    event.preventDefault();
  }
</script>

<svelte:window {onkeydown} />

{#snippet half(side: Color, name: string)}
  {const time = $derived(clock.time[side])}
  {const isTheirs = $derived(clock.state !== 'ready' && clock.side === side)}
  <!-- A real clock reacts when it is hit, not when the finger leaves. Both players share a mouse,
       so it may be anywhere. -->
  <button
    type="button"
    class={[
      'half',
      side,
      { theirs: isTheirs, short: time < 20_000, over: isTheirs && clock.state === 'over' },
    ]}
    onpointerdown={({ pointerType }) =>
      pointerType === 'mouse' && clock.state === 'running' ? next() : clock.press(side)}
    onclick={({ detail }) => detail === 0 && clock.press(side)}
  >
    <span class="visually-hidden">{name}</span>
    <span class="time numbers">{formatTime(time)}</span>
    <span class="about" dir="auto">
      {#if clock.state === 'ready'}
        {t('Press to start the other clock')}
      {:else if isTheirs && clock.state === 'over'}
        {t('Time is over')}
      {:else}
        {t('{n} moves', { n: clock.moves[side] })}
      {/if}
    </span>
  </button>
{/snippet}

<main dir="ltr">
  <h1 class="visually-hidden">{t('Chess clock')}</h1>
  {@render half('black', t('First player'))}
  <div class="middle">
    {#if clock.state === 'running'}
      <IconButton icon="pause" label={t('Pause')} onclick={() => clock.pause()} />
    {:else}
      <IconButton icon="back" label={t('Leave the clock')} onclick={desk.leave} />
      {#if clock.state === 'paused'}
        <IconButton icon="play" label={t('Go on')} onclick={() => clock.resume()} />
      {/if}
      {#if isStanding}
        <IconButton icon="undo" label={t('Start again')} onclick={() => clock.reset()} />
      {:else}
        <IconButton
          icon="settings"
          label={t('Time')}
          onclick={() => desk.openSettings('Chess clock')}
        />
      {/if}
    {/if}
  </div>
  {@render half('white', t('Second player'))}
  {#if !isPhone}
    <p dir="auto">
      {t(
        'Press Space or click after each move. Esc pauses. Each player can also use their half of the keyboard.',
      )}
    </p>
  {/if}
</main>

<style>
  main {
    display: grid;
    flex: 1;
    grid-template: minmax(0, 1fr) auto / minmax(0, 1fr) auto minmax(0, 1fr);
    gap: 8px;
    min-width: 0;
    padding: 8px;
    touch-action: none;
    user-select: none;
  }

  .half {
    display: grid;
    gap: 8px;
    place-content: center;
    place-items: center;
    color: var(--text);
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 16px;
  }

  .time {
    font-size: clamp(4rem, 14vw, 13rem);
    font-weight: 650;
    line-height: 1;
  }

  .about {
    font-size: 1.125rem;
  }

  .theirs {
    color: var(--on-accent);
    background: var(--accent);
    border-color: var(--accent);
  }

  .short .time {
    text-decoration: underline;
    text-decoration-thickness: 0.05em;
    text-underline-offset: 0.12em;
  }

  .over {
    color: var(--on-quality);
    background: var(--blunder);
    border-color: var(--blunder);
  }

  .middle {
    display: flex;
    flex-direction: column;
    gap: 12px;
    justify-content: center;
  }

  .middle > :global(button) {
    min-width: 56px;
    min-height: 56px;
  }

  p {
    grid-column: 1 / -1;
    text-align: center;
  }

  /* The device lies between the players. */
  @media (orientation: portrait) {
    main {
      grid-template: minmax(0, 1fr) auto minmax(0, 1fr) auto / minmax(0, 1fr);
    }

    .time {
      font-size: clamp(4rem, 26vw, 13rem);
    }

    .black > * {
      rotate: 180deg;
    }

    .black {
      grid-template-areas: 'about' 'time';
    }

    .black .about {
      grid-area: about;
    }

    .middle {
      flex-direction: row;
    }
  }
</style>
