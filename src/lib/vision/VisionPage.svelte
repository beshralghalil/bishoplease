<script lang="ts">
  import Say from '../language/Say.svelte';
  import { getDesk } from '../desk.svelte';
  import { t } from '../language/language.svelte';
  import { formatTime } from '../play/clock';
  import { settings } from '../settings/settings.svelte';
  import { Sprint, SPRINTS } from '../train/sprint.svelte';
  import Icon from '../ui/Icon.svelte';
  import IconButton from '../ui/IconButton.svelte';
  import { anySquare, ask, SQUARES } from './questions';

  let { mode }: { mode: 'coordinates' | 'vision' } = $props();

  const desk = getDesk();

  let run = $derived(new Sprint(mode));
  let target = $state(anySquare(Math.random));
  let question = $state.raw(ask());
  let last = $state.raw<{ isRight: boolean; square?: string; fact?: string }>();
  let isFlipped = $state(false);
  const squares = $derived(isFlipped ? SQUARES.toReversed() : SQUARES);

  $effect(() => {
    const current = run;
    current.start(() => {});
    return () => current.stop();
  });

  function press(square: string) {
    if (run.isOver) return;
    const isRight = square === target;
    last = { isRight, square };
    run.count(isRight);
    if (isRight) target = anySquare(Math.random, target);
  }

  function answer(isYes: boolean) {
    if (run.isOver) return;
    const { fact, answer } = question;
    const isRight = isYes === answer;
    last = { isRight, fact };
    if (run.count(isRight)) question = ask();
    else run.finish();
  }

  function again() {
    last = undefined;
    question = ask();
    run = new Sprint(mode);
  }

  function onkeydown({ key, ctrlKey, metaKey, altKey }: KeyboardEvent) {
    if (desk.dialog || mode !== 'vision' || ctrlKey || metaKey || altKey) return;
    if (key === 'y' || key === 'ArrowRight') answer(true);
    else if (key === 'n' || key === 'ArrowLeft') answer(false);
  }

  const focus = (button: HTMLElement) => button.focus();
</script>

<svelte:window {onkeydown} />

<div class="page">
  <header>
    <button type="button" class="leave" onclick={desk.leave}>
      <span class="on-phone"><Icon name="close" /></span><span class="words">{t('Stop')}</span>
    </button>
    <h1>{t(SPRINTS[mode].name)}</h1>
  </header>
  <main
    class={['board-screen', { alone: mode === 'vision' }]}
    style:--board-size={settings.values.boardSize / 100}
  >
    {#if mode === 'coordinates'}
      <div class="frame squares" dir="ltr" role="group" aria-label={t('Board')}>
        {#each squares as square (square)}
          <button
            type="button"
            class={last?.square === square ? (last.isRight ? 'right' : 'wrong') : undefined}
            aria-label={square}
            onclick={() => press(square)}
          ></button>
        {/each}
      </div>
    {/if}
    <section class="panel parts" aria-label={t(SPRINTS[mode].name)}>
      <div class="ask">
        {#if run.isOver}
          <h2>{t('{score} right', { score: run.score })}</h2>
          <p aria-live="polite">
            {#if run.best !== undefined && run.score > run.best}
              {run.best
                ? t('A new record. Your best was {best}.', { best: run.best })
                : t('Your first score here.')}
            {:else if run.best}
              {t('Your best is {best}.', { best: run.best })}
            {/if}
          </p>
        {:else}
          <p class="numbers score">
            <span class={{ short: (run.left ?? 0) < 10_000 }} role="timer">
              {formatTime(run.left ?? 0)}
            </span>
            <span>
              <Say text={'{score} right'}>{#snippet score()}<b>{run.score}</b>{/snippet}</Say>
            </span>
          </p>
          <p class="target" aria-live="assertive">
            {mode === 'coordinates' ? target : question.text}
          </p>
        {/if}
        {#if mode === 'vision'}
          <p class={['fact', { muted: last?.isRight }]}>
            {last
              ? last.isRight
                ? t('Right.')
                : t('Wrong. {fact}', { fact: last.fact ?? '' })
              : ''}
          </p>
        {/if}
      </div>
      <div class="actions">
        {#if run.isOver}
          <button type="button" class="primary" onclick={again} {@attach focus}>
            {t('Again')}
          </button>
          <button type="button" onclick={desk.leave}>
            <span class="on-phone"><Icon name="back" /></span>{t('Done')}
          </button>
        {:else if mode === 'vision'}
          <button type="button" class="answer" onclick={() => answer(false)}>{t('No')}</button>
          <button type="button" class="answer" onclick={() => answer(true)}>{t('Yes')}</button>
        {/if}
      </div>
      {#if mode === 'coordinates'}
        <div class="controls">
          <IconButton
            icon="flip"
            label={t('Turn the board')}
            caption={t('Turn')}
            onclick={() => (isFlipped = !isFlipped)}
          />
        </div>
      {/if}
    </section>
  </main>
</div>

<style>
  header {
    display: flex;
    flex-direction: row-reverse;
    gap: 12px;
    align-items: baseline;
    justify-content: space-between;
  }

  main {
    --board: round(down, min(100dvh - 130px, 58vw) * var(--board-size), 8px);
    display: grid;
    grid-template-columns: var(--columns, var(--board) minmax(260px, 420px));
    gap: 20px;
    align-items: start;
  }

  .alone {
    --columns: minmax(260px, 560px);
  }

  .frame {
    display: grid;
    grid-template-columns: repeat(8, 1fr);
    width: var(--board);
    aspect-ratio: 1;
    overflow: hidden;
    border-radius: 4px;
  }

  .frame button {
    padding: 0;
    background: none;
    border: 0;
    border-radius: 0;
  }

  .frame button:focus-visible {
    outline-offset: -3px;
  }

  .frame .right {
    background: color-mix(in srgb, var(--accent) 45%, transparent);
  }

  .frame .wrong {
    background: color-mix(in srgb, var(--blunder) 60%, transparent);
  }

  section,
  .ask {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  section {
    padding: 16px;
  }

  .score {
    display: flex;
    gap: 20px;
    font-size: 1.25rem;
  }

  .short {
    color: var(--danger);
  }

  .target {
    font-size: 3rem;
    font-weight: 650;
    line-height: 1.15;
  }

  .alone .target {
    min-height: 2.3em;
    font-size: 1.75rem;
  }

  .fact {
    min-height: 1.5em;
  }

  .actions {
    display: flex;
    gap: 8px;
  }

  .answer {
    flex: 1;
    min-height: 52px;
    font-size: 1.125rem;
    font-weight: 650;
  }

  @media (max-width: 720px), (max-height: 500px) {
    header {
      flex-direction: row;
      justify-content: start;
    }

    .leave {
      min-width: 44px;
      min-height: 44px;
      padding: 10px;
      background: none;
      border: 0;
    }
  }

  @media (max-width: 720px) {
    .actions .answer {
      font-size: 1.125rem;
      background: var(--raised);
      border-color: var(--border);
    }
  }
</style>
