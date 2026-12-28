<script lang="ts">
  import * as api from '../api';
  import type { Opening } from '../api';
  import MiniBoard from '../board/MiniBoard.svelte';
  import { getDesk } from '../desk.svelte';
  import { t } from '../language/language.svelte';
  import { showFrom } from '../moves/notation';
  import { matches } from '../settings/definitions';
  import { settings } from '../settings/settings.svelte';
  import { Lookup } from '../ui/lookup.svelte';
  import TaskBar from '../ui/TaskBar.svelte';
  import { book, BOOK_ABOUT } from './book.svelte';

  const desk = getDesk();
  const FIRST = 12;
  const SIDES = [
    { value: undefined, label: t('All') },
    { value: false, label: t('For White') },
    { value: true, label: t('For Black') },
  ];

  let query = $state('');
  let isBlack = $state<boolean>();
  let isWhole = $state(false);

  const list = new Lookup(() => ({ isInstalled: book.isInstalled }), api.listOpenings);
  const found = $derived(
    (list.answer ?? []).filter(
      (opening) =>
        (isBlack === undefined || opening.isBlack === isBlack) &&
        (matches(query, opening.name) || variationIn(opening)),
    ),
  );
  // The opening itself comes before others that only have a variation with this name.
  const sorted = $derived([
    ...found.filter((opening) => !variationIn(opening)),
    ...found.filter((opening) => variationIn(opening)),
  ]);
  const shown = $derived(isWhole || query ? sorted : sorted.slice(0, FIRST));

  /** The variation the search is about, if it is not the opening itself. */
  function variationIn({ name, variations }: Opening) {
    if (!query.trim() || matches(query, name)) return;
    return variations.find((variation) => matches(query, name, variation));
  }
</script>

<section aria-labelledby="learn-opening" style:max-width="1180px">
  <h2 id="learn-opening">{t('Learn an opening')}</h2>
  {#if book.task}
    <div class="book"><TaskBar task={book.task} isTitled /></div>
  {:else if !book.isInstalled}
    <div class="book panel">
      <p>
        <b>{t('Get the opening book.')}</b>
        {t(BOOK_ABOUT)}
        {t('It works offline after that.')}
      </p>
      <button type="button" class="primary" onclick={() => book.install()}>
        {t('Get the book (6 MB)')}
      </button>
    </div>
  {/if}
  <div class="row">
    <input
      type="search"
      aria-label={t('Search openings')}
      placeholder={t('London, King’s Indian, Najdorf…')}
      bind:value={query}
    />
    <div class="row" role="group" aria-label={t('Side')}>
      {#each SIDES as { value, label } (label)}
        <button type="button" aria-pressed={isBlack === value} onclick={() => (isBlack = value)}>
          {label}
        </button>
      {/each}
    </div>
  </div>
  {#if list.problem}
    <p role="alert">{list.problem}</p>
  {:else if list.answer}
    <ul>
      {#each shown as opening (opening.name)}
        {const variation = $derived(variationIn(opening))}
        <li>
          <button type="button" onclick={() => desk.learnOpening(opening, variation)}>
            <span class="board">
              <MiniBoard fen={opening.fen} orientation={opening.isBlack ? 'black' : 'white'} />
            </span>
            <span class="about">
              <b>{opening.name}</b>
              <span class="muted">
                <bdi>{showFrom(opening.moves, 0, settings.values.notation === 'symbols')}</bdi>
              </span>
              <small class="muted">
                {#if variation}
                  {t('Has: {variation}', { variation })}
                {:else}
                  {t('{n} variations', { n: opening.variations.length })}
                {/if}
              </small>
            </span>
          </button>
        </li>
      {:else}
        <li class="muted">{t('No opening has this name.')}</li>
      {/each}
    </ul>
    {#if shown.length < found.length}
      <button type="button" class="more" onclick={() => (isWhole = true)}>
        {t('Show all {n}', { n: found.length })}
      </button>
    {/if}
  {/if}
</section>

<style>
  .book {
    max-width: 640px;
  }

  .book.panel {
    display: flex;
    gap: 16px;
    align-items: center;
    padding: 14px 16px;
  }

  .book button {
    flex: none;
  }

  input {
    flex: 1 1 240px;
    max-width: 340px;
  }

  [aria-pressed='true'] {
    color: var(--on-accent);
    background: var(--accent);
    border-color: var(--accent);
  }

  ul {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(256px, 1fr));
    gap: 10px;
  }

  li button {
    display: flex;
    gap: 12px;
    align-items: center;
    width: 100%;
    height: 100%;
    padding: 10px;
    text-align: start;
  }

  .board {
    flex: none;
    width: 84px;
  }

  .about {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
    font-size: 0.875rem;
  }

  .about b {
    font-size: 1rem;
  }

  .more {
    align-self: start;
  }

  @media (max-width: 720px) {
    .book.panel {
      flex-wrap: wrap;
    }
  }
</style>
