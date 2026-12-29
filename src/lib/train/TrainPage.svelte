<script lang="ts">
  import { showList, t } from '../language/language.svelte';
  import Words from '../ui/Words.svelte';
  import Say from '../language/Say.svelte';
  import type { Step } from '../api';
  import Board from '../board/Board.svelte';
  import PieceIcon from '../board/PieceIcon.svelte';
  import TypedMove from '../board/TypedMove.svelte';
  import { getDesk } from '../desk.svelte';
  import { moveNumber, showSan, speakPosition, speakSan } from '../moves/notation';
  import Finds from '../people/Finds.svelte';
  import { settings } from '../settings/settings.svelte';
  import { showKey } from '../settings/shortcuts';
  import Icon from '../ui/Icon.svelte';
  import IconButton from '../ui/IconButton.svelte';
  import GameTitle from './GameTitle.svelte';
  import SprintPanel from './SprintPanel.svelte';
  import { themeNames } from './themes';

  const desk = getDesk();
  const { trainer } = desk;
  const { exercise, step, tried, node, state, sprint } = $derived(trainer);
  const { values } = $derived(settings);

  const san = (text = '') => showSan(text, values.notation === 'symbols');
  const side = $derived(exercise?.side ?? 'white');

  const orientation = $derived(
    desk.isFlipped === (side === 'white') ? ('black' as const) : ('white' as const),
  );
  /** The move before the one on the board now. */
  const last = $derived(exercise?.steps[trainer.ply - 1]);
  const themes = $derived(themeNames(exercise?.themes ?? []));
  function showLast({ fen, san: text }: Step) {
    const { number, color } = moveNumber(fen);
    return `${number}${color === 'white' ? '.' : '…'} ${san(text)}`;
  }

  const focus = (button: HTMLElement) => button.focus();
  /** On a small phone, what is above it may need all the room. */
  const showAnswer = (element: HTMLElement) => {
    if (state !== 'try') element.scrollIntoView({ block: 'nearest' });
  };
</script>

<div class="page">
  <header>
    <h1>{trainer.title}</h1>
    {#if exercise && !sprint}
      <span class="muted numbers">
        {trainer.total
          ? t('{at} of {total}', { at: trainer.at + 1, total: trainer.total })
          : trainer.at + 1}
      </span>
      {#if trainer.total}
        <progress class="on-phone" max={trainer.total} value={trainer.at} aria-hidden="true"
        ></progress>
      {/if}
    {/if}
    <button
      type="button"
      class="stop"
      onclick={() => (sprint && !sprint.isOver ? sprint.finish() : desk.leave())}
    >
      <span class="on-phone"><Icon name="close" /></span>
      <span class="words">{state === 'done' ? t('Back') : t('Stop')}</span>
    </button>
  </header>

  {#if state === 'done' && sprint}
    <div class="end"><SprintPanel {sprint} /></div>
  {:else if state === 'done'}
    <section class="panel end">
      <h2>
        {#if trainer.solved + trainer.failed}
          {t('{solved} of {total} right the first time', {
            solved: trainer.solved,
            total: trainer.solved + trainer.failed,
          })}
        {:else}
          {t('All skipped')}
        {/if}
      </h2>
      <p>
        {#if trainer.failed}
          {t('The ones you missed come back soon.')}
        {:else if trainer.solved}
          {t('They come back just before you would forget them.')}
        {:else}
          {t('They wait for another time.')}
        {/if}
      </p>
      <button type="button" class="primary" onclick={desk.leave} {@attach focus}>
        {t('Done')}
      </button>
    </section>
  {:else if exercise && node}
    <main class="board-screen" style:--board-size={values.boardSize / 100}>
      <div class="board parts">
        <Board
          {node}
          position={trainer.position}
          {orientation}
          isWrong={state === 'wrong'}
          movable={trainer.canMove ? side : undefined}
          arrows={[]}
          onmove={(uci) => trainer.try(uci)}
          ondraw={() => {}}
        />
        <div class="controls">
          <IconButton
            icon="flip"
            label={t('Turn the board')}
            caption={t('Turn')}
            shortcut={showKey(values.keyFlip)}
            onclick={() => (desk.isFlipped = !desk.isFlipped)}
          />
          <TypedMove onmove={(text) => trainer.try(text)} />
        </div>
        <div class="visually-hidden">
          <p aria-live="polite">{node.san ? speakSan(node.san) : ''}</p>
          <p>{speakPosition(node.fen)}</p>
        </div>
      </div>

      {#if sprint}
        <SprintPanel {sprint} />
      {:else}<section class="panel parts" aria-label={t('Exercise')}>
          <div
            class={[
              'ask',
              { wrong: state === 'wrong', solved: state === 'solved' && !trainer.hasFailed },
            ]}
          >
            <h2>
              <PieceIcon letter="K" color={side} />
              {exercise.mistake
                ? t('Your mistake')
                : t(side === 'white' ? 'White to move' : 'Black to move')}
            </h2>
            {#if exercise.mistake}
              <p>
                <Say text={'In {game}, you played {move}. Find something better.'}>
                  {#snippet game()}<GameTitle title={exercise.title} />{/snippet}
                  {#snippet move()}<b class="move">{san(exercise.mistake?.san)}</b>{/snippet}
                </Say>
              </p>
            {:else if exercise.kind === 'opening'}
              <p>
                {#if last && state !== 'solved'}<bdi>{showLast(last)}</bdi>.{/if}
                {t('What do you play in “{name}”?', {
                  name: exercise.title.split('/').at(-1) ?? '',
                })}
              </p>
            {:else if exercise.kind === 'master'}
              <p>
                {#if last && state !== 'solved'}<bdi>{showLast(last)}</bdi>.{/if}
                <Say text={'What did the master play in {game}?'}>
                  {#snippet game()}<GameTitle title={exercise.title} />{/snippet}
                </Say>
              </p>
              <p class="muted numbers">
                {t('Found {found} of {asked}', { found: trainer.found, asked: trainer.asked })}
              </p>
            {:else}
              <p>{t('Find the best move.')}</p>
            {/if}

            <p class="answer" aria-live="polite" {@attach showAnswer}>
              {#if state === 'checking'}
                {t('Analysing…')}
              {:else if state === 'wrong'}
                {t('{move} is not it.', { move: san(tried?.san) })}
              {:else if state === 'shown'}
                {t('{move} was the move.', { move: san(last?.san) })}
              {:else if tried}
                {#if exercise.kind === 'opening'}
                  {t('{move} is right too. This line goes on with another move.', {
                    move: san(tried.san),
                  })}
                {:else if exercise.kind === 'master'}
                  {t('{move} is good too. The master chose another move.', {
                    move: san(tried.san),
                  })}
                {:else}
                  {t('{move} works too.', { move: san(tried.san) })}
                  {#if exercise.kind === 'mistake'}{t('The engine likes {move} most.', {
                      move: san(exercise.steps[0]?.san),
                    })}{/if}
                {/if}
              {:else if state === 'solved' && exercise.kind === 'master'}
                {t('That was the last move.')}
              {:else if state === 'solved'}
                {trainer.hasFailed ? t('That is all of it. It comes back soon.') : t('Right.')}
              {:else if trainer.ply > exercise.from && state === 'try'}
                {t('Right. Go on.')}
              {/if}
            </p>

            {#if state === 'solved'}
              {#if exercise.kind !== 'opening' && exercise.kind !== 'master'}
                {const at = $derived(exercise.from)}
                <Finds
                  fen={exercise.steps[at - 1]?.fen ?? exercise.fen}
                  best={exercise.steps[at]?.san ?? ''}
                />
              {/if}
              {#if themes.length || exercise.rating}
                <p class="muted">
                  {themes.length ? `${showList(themes)}.` : ''}
                  {exercise.rating ? t('Rated {rating}.', { rating: String(exercise.rating) }) : ''}
                </p>
              {/if}
            {/if}
          </div>

          <div class="actions">
            {#if state === 'solved'}
              <button type="button" class="primary" onclick={trainer.next} {@attach focus}>
                {trainer.isLast ? t('Finish') : t('Next')}
              </button>
              {#if exercise.path.length}
                <button type="button" onclick={() => desk.playOn(exercise)}>
                  <span class="on-phone"><Icon name="play" /></span><Words
                    long={t('Play on from here')}
                    short={t('Play on')}
                  />
                </button>
              {/if}
              {#if exercise.mistake}
                {const { game } = $derived(exercise.mistake)}
                <button type="button" onclick={() => desk.openFound(game)}>
                  <span class="on-phone"><Icon name="open" /></span>{t('Open the game')}
                </button>
              {/if}
            {:else if state === 'shown'}
              <button type="button" class="primary" onclick={trainer.goOn} {@attach focus}>
                {t('Go on')}
              </button>
            {:else}
              {#if state === 'wrong'}
                <button type="button" class="primary" onclick={trainer.retry} {@attach focus}>
                  {t('Retry')}
                </button>
              {/if}
              <button
                type="button"
                disabled={!step || !(trainer.canMove || state === 'wrong')}
                onclick={() => trainer.giveUp()}
              >
                <span class="on-phone"><Icon name="show" /></span>
                <Words long={t('Show the move')} short={t('Show move')} />
              </button>
              <button type="button" onclick={trainer.skip}>
                <span class="on-phone"><Icon name="skip" /></span>{t('Skip')}
              </button>
            {/if}
          </div>
        </section>{/if}
    </main>
  {/if}
</div>

<style>
  header {
    display: flex;
    gap: 12px;
    align-items: baseline;
  }

  header button {
    margin-inline-start: auto;
  }

  main {
    --board: round(down, min(100dvh - 170px, 58vw) * var(--board-size), 8px);
    display: grid;
    grid-template-columns: var(--board) minmax(260px, 420px);
    gap: 20px;
    align-items: start;
  }

  .board {
    width: var(--board);
  }

  .controls {
    display: flex;
    justify-content: space-between;
    padding-top: 8px;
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

  h2 {
    --piece-size: 28px;
    display: flex;
    gap: 6px;
    align-items: center;
  }

  .end {
    align-items: start;
    max-width: 420px;
  }

  .answer {
    min-height: 2.9em;
    font-weight: 600;
  }

  .move {
    color: var(--danger);
  }

  .wrong .answer {
    color: var(--danger);
  }

  .solved .answer {
    color: var(--accent);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  @media (max-width: 720px), (max-height: 500px) {
    header {
      position: relative;
      align-items: center;
    }

    .stop {
      order: -1;
      min-width: 44px;
      min-height: 44px;
      margin: 0;
      padding: 10px;
      background: none;
      border: 0;
    }

    header progress {
      position: absolute;
      inset: auto 12px 0;
      width: auto;
      height: 4px;
    }

    .ask {
      font-size: 1.0625rem;
    }

    .answer:empty {
      display: none;
    }

    .answer {
      min-height: 0;
      font-size: 1.125rem;
    }

    .end {
      display: flex;
      flex: 1;
      flex-direction: column;
      align-items: stretch;
      max-width: none;
      font-size: 1.0625rem;
      text-align: center;
      background: none;
      border: 0;
    }

    .end :global(h2) {
      justify-content: center;
      margin-top: auto;
      font-size: 1.75rem;
      line-height: 1.2;
    }

    .end > button {
      min-height: 52px;
      margin-top: auto;
    }
  }
</style>
