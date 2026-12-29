<script lang="ts">
  import { t } from '../language/language.svelte';
  import Words from '../ui/Words.svelte';
  import * as api from '../api';
  import type { Color, Line } from '../api';
  import Board from '../board/Board.svelte';
  import TypedMove from '../board/TypedMove.svelte';
  import { getDesk } from '../desk.svelte';
  import { collection } from '../games/collection.svelte';
  import { speakPosition, speakSan, turnOf } from '../moves/notation';
  import San from '../moves/San.svelte';
  import { settings } from '../settings/settings.svelte';
  import { showKey } from '../settings/shortcuts';
  import { looseNode } from '../train/slips';
  import { compact } from '../ui/device';
  import Icon from '../ui/Icon.svelte';
  import IconButton from '../ui/IconButton.svelte';
  import { Lookup } from '../ui/lookup.svelte';
  import { notices } from '../ui/notices.svelte';
  import ShareBar from '../ui/ShareBar.svelte';
  import Tabs from '../ui/Tabs.svelte';
  import { book } from './book.svelte';
  import BookText from './BookText.svelte';
  import type { Course } from './course.svelte';
  import Variations from './Variations.svelte';

  let { course }: { course: Course } = $props();

  const desk = getDesk();
  const { values } = $derived(settings);
  const PAUSE = 120;
  const FIRST = 6;
  /** With fewer games, how often a move was played says little. */
  const ENOUGH = 20;
  const SIDES: { side: Color; label: string }[] = [
    { side: 'white', label: t('White') },
    { side: 'black', label: t('Black') },
  ];

  const PARTS = [
    { id: 'plan' as const, label: t('The plan') },
    { id: 'lines' as const, label: t('Lines to learn') },
  ];
  /** A phone has room for one of them. */
  let part = $state<'plan' | 'lines'>('plan');

  const reading = new Lookup(
    () => ({ moves: course.moves, isInstalled: book.isInstalled }),
    ({ moves }) => api.readOpening(moves),
  );
  const played = $derived(reading.answer?.line.at(-1));
  const fen = $derived(reading.answer?.fen);
  const node = $derived(
    fen === undefined
      ? undefined
      : looseNode(
          played ?? { san: '', uci: '', fen, sacrifice: false, opening: null },
          reading.answer?.line.length ?? 0,
        ),
  );
  const position = new Lookup(() => fen, api.lookAt);
  /** What people played here, from the games you have. */
  const games = new Lookup(
    () => (collection.sources.length ? fen : undefined),
    (fen) => api.explore(fen, 'all'),
    PAUSE,
  );
  const total = $derived(
    games.answer?.reduce((sum, { white, draws, black }) => sum + white + draws + black, 0) ?? 0,
  );
  const known = $derived(
    reading.answer?.next.map((move) => {
      const played = games.answer?.find(({ san }) => san === move.san);
      return { ...move, played, share: played && share(played) };
    }) ?? [],
  );
  const next = $derived(
    total < ENOUGH ? known : known.toSorted((a, b) => (b.share ?? -1) - (a.share ?? -1)),
  );
  /** The position whose moves are all shown. */
  let whole = $state<string>();
  const name = $derived(
    reading.answer?.line.findLast(({ opening }) => opening)?.opening ?? course.opening.name,
  );
  const color = $derived(turnOf(fen ?? ''));
  const orientation = $derived<Color>(
    desk.isFlipped === (course.side === 'white') ? 'black' : 'white',
  );
  const number = $derived(`${Math.floor(course.at / 2) + 1}${color === 'white' ? '. ' : '…'}`);
  const current = $derived<Line>({ name, moves: course.line });

  const share = ({ white, draws, black }: { white: number; draws: number; black: number }) =>
    Math.round(((white + draws + black) / total) * 100);

  async function play(text: string) {
    if (!fen) return;
    const played = await notices.attempt(() => api.tryMove(fen, text));
    if (played) course.play(played.san);
    // The board still shows the piece where it was dropped.
    else if (position.answer) position.answer = { ...position.answer };
  }

  async function practise(title: string, lines: Line[]) {
    const moves = lines.map(({ moves }) => moves);
    const exercises = await notices.attempt(() => api.practiseLines(title, course.side, moves));
    if (exercises) desk.solve({ title, exercises });
  }

  async function add(lines: Line[]) {
    const { opening, side } = course;
    const moves = lines.map(({ moves }) => moves);
    const file = await notices.attempt(() => api.addToRepertoire(opening.name, side, moves));
    if (!file) return;
    // The board shows it with the new lines.
    if (desk.study.name === file) await desk.study.open(() => api.openGame(file));
    notices.tell(
      t('Added to “{name}”. The daily training asks you for it.', { name: opening.name }),
    );
  }

  /** On a phone, the moves are one long row. */
  const showMove = (element: HTMLElement) => {
    void course.moves;
    element.querySelector('[aria-current]')?.scrollIntoView({ block: 'nearest', inline: 'center' });
  };
  const scrollUp = (element: HTMLElement) => {
    void course.moves;
    element.scrollTop = 0;
  };
</script>

<div class="page">
  <header>
    <h1>{course.opening.name}</h1>
    <div class="sides" role="group" aria-label={t('You play')}>
      {#each SIDES as { side, label } (side)}
        <button
          type="button"
          aria-pressed={course.side === side}
          onclick={() => (course.side = side)}
        >
          {label}
        </button>
      {/each}
    </div>
    <button type="button" class="back" onclick={() => desk.learn('openings')}>
      <span class="on-phone"><Icon name="back" /></span><span class="words">
        {t('All openings')}
      </span>
    </button>
  </header>

  <main class="board-screen" style:--board-size={values.boardSize / 100}>
    {#if compact.current}
      <div class="tabs">
        <Tabs
          label={t('About this opening')}
          tabs={PARTS}
          controls="part-{part}"
          bind:value={part}
        />
      </div>
    {/if}
    <div class="board parts">
      {#if node}
        <Board
          {node}
          position={position.answer}
          {orientation}
          movable={color}
          arrows={[]}
          onstep={desk.step}
          onmove={play}
          ondraw={() => {}}
        />
      {/if}
      <div class="controls" dir="ltr">
        {#if !compact.current}
          <IconButton
            icon="first"
            label={t('Go to the start')}
            shortcut={showKey(values.keyStart)}
            onclick={() => course.step(-Infinity)}
          />
        {/if}
        <IconButton
          icon="back"
          label={t('Back')}
          caption={t('Back')}
          shortcut={showKey(values.keyBack)}
          onclick={() => course.step(-1)}
        />
        <IconButton
          icon="forward"
          label={t('Forward')}
          caption={t('Next')}
          shortcut={showKey(values.keyForward)}
          onclick={() => course.step(1)}
        />
        {#if !compact.current}
          <IconButton
            icon="last"
            label={t('Go to the end')}
            shortcut={showKey(values.keyEnd)}
            onclick={() => course.step(Infinity)}
          />
          <IconButton
            icon="flip"
            label={t('Turn the board')}
            shortcut={showKey(values.keyFlip)}
            onclick={() => (desk.isFlipped = !desk.isFlipped)}
          />
        {/if}
        <TypedMove onmove={play} />
      </div>
      <p class="line" dir="ltr" {@attach showMove}>
        {#each course.line as san, index (index)}
          <button
            type="button"
            class={['quiet', { ahead: index >= course.at }]}
            aria-current={index === course.at - 1 ? 'step' : undefined}
            onclick={() => course.show(course.line, index + 1)}
          >
            {index % 2 ? '' : `${index / 2 + 1}. `}<San
              {san}
              color={index % 2 ? 'black' : 'white'}
            />
          </button>
        {/each}
      </p>
      {#if course.line.length}
        <div class="actions">
          <button type="button" class="primary" onclick={() => practise(name, [current])}>
            <Words long={t('Practise this line')} short={t('Practise')} />
          </button>
          <button type="button" onclick={() => add([current])}>
            <span class="on-phone"><Icon name="add" /></span>
            <span class="words">{t('Add it to my repertoire')}</span>
            <span class="on-phone" aria-hidden="true">{t('Repertoire')}</span>
          </button>
        </div>
      {/if}
      <div class="visually-hidden">
        <p aria-live="polite">{node?.san ? speakSan(node.san) : ''}</p>
        <p>{fen ? speakPosition(fen) : ''}</p>
      </div>
    </div>

    <section
      class={['panel', 'text', { away: part !== 'plan' }]}
      id="part-plan"
      aria-label={t('The plan')}
      {@attach scrollUp}
    >
      <h2>{name}</h2>
      {#if next.length}
        <ul aria-label={t('Known moves here')}>
          {#each whole === fen ? next : next.slice(0, FIRST) as { san, name: leadsTo, played, share } (san)}
            <li>
              <button type="button" class="quiet" onclick={() => course.play(san)}>
                <b>
                  <bdi dir="ltr">{number}<San {san} {color} /></bdi>
                </b>
                <span class="name">{leadsTo === name ? '' : leadsTo.split(': ').at(-1)}</span>
                {#if played}
                  <span class="muted numbers">{share}%</span>
                  <ShareBar
                    parts={[played.white, played.draws, played.black]}
                    labels={[t('White wins'), t('Draw'), t('Black wins')]}
                  />
                {/if}
              </button>
            </li>
          {/each}
          {#if whole !== fen && next.length > FIRST}
            <li>
              <button type="button" class="link" onclick={() => (whole = fen)}>
                {t('{n} more', { n: next.length - FIRST })}
              </button>
            </li>
          {/if}
        </ul>
      {/if}
      {#if reading.problem}
        <p role="alert">{reading.problem}</p>
      {:else if reading.answer?.page}
        <BookText
          blocks={reading.answer.page.blocks}
          {orientation}
          ongo={(moves) => course.show(moves)}
        />
        <p class="source muted">
          {t(
            'From “Chess Opening Theory” by the writers of Wikibooks, shortened. Licence: CC BY-SA 4.0 (creativecommons.org/licenses/by-sa/4.0).',
          )} <span>{reading.answer.url}</span>
        </p>
      {:else if !book.isInstalled}
        <p>{t('The plans are in the opening book, which you can download once.')}</p>
        <button type="button" onclick={() => desk.download('openings')}>
          {t('Get the opening book')}
        </button>
      {:else if reading.answer}
        <p class="muted">
          {t('The book has no page for this position. Go back a move to read on.')}
        </p>
      {/if}
    </section>

    <section
      class={['panel', 'lines', { away: part !== 'lines' }]}
      id="part-lines"
      aria-label={t('Lines to learn')}
    >
      <h2>{t('Lines to learn')}</h2>
      <Variations {course} onpractise={practise} onadd={add} />
    </section>
  </main>
</div>

<style>
  header {
    display: flex;
    flex-wrap: wrap;
    gap: 14px;
    align-items: center;
  }

  .sides {
    display: flex;
  }

  .sides button:first-child {
    border-start-end-radius: 0;
    border-end-end-radius: 0;
  }

  .sides button:last-child {
    margin-inline-start: -1px;
    border-start-start-radius: 0;
    border-end-start-radius: 0;
  }

  .sides [aria-pressed='true'] {
    color: var(--on-accent);
    background: var(--accent);
    border-color: var(--accent);
  }

  .back {
    margin-inline-start: auto;
  }

  main {
    --board: round(down, min(100dvh - 270px, 42vw) * var(--board-size), 8px);
    display: grid;
    flex: 1;
    grid-template-rows: minmax(0, 1fr);
    grid-template-columns: var(--board) minmax(300px, 1fr) minmax(240px, 330px);
    gap: 18px;
    min-height: 0;
  }

  .board {
    width: var(--board);
  }

  .controls,
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    align-items: center;
    padding-top: 8px;
  }

  .controls > :global(:last-child) {
    margin-inline-start: auto;
  }

  .line {
    display: flex;
    flex-wrap: wrap;
    max-height: 4.6em;
    padding-top: 6px;
    overflow-y: auto;
  }

  .line button {
    padding: 2px 5px;
  }

  .line [aria-current] {
    background: var(--raised);
  }

  .ahead {
    color: var(--muted);
  }

  .text,
  .lines {
    position: relative;
    padding: 16px 18px;
    overflow-y: auto;
  }

  h2 {
    margin-bottom: 10px;
  }

  ul {
    padding-bottom: 12px;
    margin-bottom: 14px;
    border-bottom: 1px solid var(--border);
  }

  li button.quiet {
    display: grid;
    grid-template-columns: 4.6em minmax(0, 1fr) 2.8em 78px;
    gap: 8px;
    align-items: center;
    width: 100%;
    padding: 5px 6px;
    text-align: start;
  }

  .name {
    font-size: 0.875rem;
    line-height: 1.25;
  }

  .link {
    margin: 6px;
  }

  .source {
    padding-top: 12px;
    margin-top: 18px;
    font-size: 0.8125rem;
    border-top: 1px solid var(--border);
  }

  .source span {
    user-select: text;
    overflow-wrap: anywhere;
  }

  @media (max-width: 1150px) {
    main {
      grid-template-rows: auto auto;
      grid-template-columns: var(--board) minmax(0, 1fr);
    }

    .text,
    .lines {
      overflow: visible;
    }

    .lines {
      grid-column: 1 / -1;
    }
  }

  @media (max-width: 720px), (max-height: 500px) {
    main {
      --ask: minmax(0, 1fr);
      --below: 0px;
      --rest: 340px;
    }

    .back {
      order: -1;
      min-width: 44px;
      min-height: 44px;
      padding: 10px;
      margin: 0;
      background: none;
      border: 0;
    }

    .sides {
      margin-inline-start: auto;
    }

    .tabs {
      grid-area: moves;
      min-width: 0;
    }

    .text,
    .lines {
      grid-area: ask;
      margin: 0;
      overflow-y: auto;
      border-width: 0 0 1px;
      border-radius: 0;
    }

    .away {
      display: none;
    }

    .line {
      flex-wrap: nowrap;
      grid-area: line;
      align-items: center;
      height: 44px;
      padding: 0 8px;
      overflow: auto hidden;
      white-space: nowrap;
      scrollbar-width: none;
    }

    .line button {
      flex: none;
    }
  }

  /* Beside the board, the lower one of the two rows is the one that grows. */
  @media (max-height: 500px) {
    main {
      --ask-sideways: auto;
      --moves-sideways: minmax(0, 1fr);
    }

    .tabs {
      grid-area: ask;
    }

    .text,
    .lines {
      grid-area: moves;
    }
  }
</style>
