<script lang="ts">
  import { getDesk } from '../desk.svelte';
  import { t } from '../language/language.svelte';
  import CornerHandles from './CornerHandles.svelte';
  import { paint } from './load';
  import ModelRow from './ModelRow.svelte';
  import { sheets } from './models.svelte';
  import PictureButtons from './PictureButtons.svelte';
  import PictureFrame from './PictureFrame.svelte';
  import { MOST_BLOCKS, MOST_ROWS, sheet } from './sheet.svelte';

  const desk = getDesk();
  const SIDES = [t('White'), t('Black')];
  /** What a choice says when the game ends there. No move looks like this. */
  const END = '';

  const doubts = $derived(sheet.moves.filter(({ sure }) => !sure).length);

  /** Only when you are done, or a number could not be cleared to type another. */
  function setRows(
    { currentTarget }: { currentTarget: HTMLInputElement },
    block: { rows: number },
  ) {
    const rows = Math.round(currentTarget.valueAsNumber);
    if (rows >= 1 && rows <= MOST_ROWS) block.rows = rows;
    currentTarget.value = String(block.rows);
  }

  function choose(at: number, uci: string) {
    if (uci === END) sheet.endBefore(at);
    else void sheet.fix(at, uci);
  }
</script>

{#snippet move(at: number)}
  {const { uci, sure, choices } = $derived(sheet.moves[at]!)}
  <div class={{ unsure: !sure }}>
    <canvas aria-hidden="true" {@attach paint(sheet.cells[at]!)}></canvas>
    <select
      aria-label={t(sure ? '{number}, {side}' : '{number}, {side}, check this', {
        number: (at >> 1) + 1,
        side: SIDES[at % 2]!,
      })}
      bind:value={() => uci, (next) => choose(at, next)}
    >
      {#each choices as choice (choice.uci)}
        <option value={choice.uci}>{choice.san}</option>
      {/each}
      {#if at}<option value={END}>{t('The game ends before this')}</option>{/if}
    </select>
  </div>
{/snippet}

{#if !sheets.isInstalled}
  <ul><ModelRow model={sheets} /></ul>
{/if}
<PictureButtons isNext={!sheet.shown} onpicture={sheet.open} />
{#if sheet.shown}
  {const canvas = $derived(sheet.shown)}
  <PictureFrame picture={canvas}>
    {#snippet handles()}
      {#each sheet.blocks as block, index (block)}
        <CornerHandles
          bind:corners={block.corners}
          name={sheet.blocks.length > 1 ? t('Block {number}', { number: index + 1 }) : undefined}
          width={canvas.width}
          height={canvas.height}
          rows={block.rows}
          columns={2}
        />
      {/each}
    {/snippet}
    <section class="panel" aria-label={t('The moves')}>
      <p>{t('Drag the corners around the moves of White and Black, without the numbers.')}</p>
      <div class="row">
        {#each sheet.blocks as block, index (block)}
          <label>
            {t(sheet.blocks.length > 1 ? 'Rows in block {number}' : 'Rows', { number: index + 1 })}
            <input
              type="number"
              min="1"
              max={MOST_ROWS}
              value={block.rows}
              onchange={(event) => setRows(event, block)}
            />
          </label>
        {/each}
      </div>
      <div class="row">
        {#if sheet.blocks.length < MOST_BLOCKS}
          <button type="button" onclick={sheet.addBlock}>{t('Add a block')}</button>
        {/if}
        {#if sheet.blocks.length > 1}
          <button type="button" onclick={sheet.removeBlock}>{t('Remove the last')}</button>
        {/if}
        <button
          type="button"
          class={{ primary: !sheet.moves.length }}
          disabled={!sheets.isInstalled || sheet.isReading}
          onclick={sheet.read}
        >
          {sheet.isReading ? t('Reading…') : t('Read the moves')}
        </button>
      </div>
      {#if sheet.moves.length}
        <p role="status">
          {doubts
            ? t('Check the marked moves from the top. Each one you correct helps with the rest.')
            : t('Compare the moves with the sheet.')}
        </p>
        <ol dir="ltr">
          {#each { length: Math.ceil(sheet.moves.length / 2) }, row (row)}
            <li>
              <b>{row + 1}</b>
              {@render move(row * 2)}
              {#if row * 2 + 1 < sheet.moves.length}{@render move(row * 2 + 1)}{/if}
            </li>
          {/each}
        </ol>
        <button
          type="button"
          class="primary"
          disabled={sheet.isReading}
          onclick={() =>
            desk.openFrom(
              undefined,
              sheet.moves.map(({ uci }) => uci),
            )}
        >
          {t('Open the game')}
        </button>
      {/if}
    </section>
  </PictureFrame>
{:else}
  <p class="muted">{t('A photo of the paper you wrote your moves on, in English letters.')}</p>
{/if}

<style>
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 8px 16px;
    align-items: center;
  }

  label {
    display: flex;
    gap: 8px;
    align-items: center;
  }

  input {
    width: 70px;
  }

  section {
    display: grid;
    gap: 14px;
    padding: 16px;
  }

  ol {
    display: grid;
    gap: 8px;
    max-height: 60dvh;
    padding: 2px;
    margin: 0;
    overflow-y: auto;
    list-style: none;
  }

  li {
    display: grid;
    grid-template-columns: 2ch repeat(2, minmax(0, 1fr));
    gap: 8px;
    align-items: center;
  }

  li > div {
    display: grid;
    gap: 2px;
    padding: 4px;
    border-radius: 6px;
  }

  .unsure {
    outline: 2px solid var(--danger);
  }

  canvas {
    width: 100%;
    height: auto;
    aspect-ratio: 4;
    border-radius: 4px;
  }

  select {
    width: 100%;
  }
</style>
