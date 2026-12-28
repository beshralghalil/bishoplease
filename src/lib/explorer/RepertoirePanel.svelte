<script lang="ts">
  import Say from '../language/Say.svelte';
  import * as api from '../api';
  import { getDesk } from '../desk.svelte';
  import { t } from '../language/language.svelte';
  import { showLine, showNext, turnOf } from '../moves/notation';
  import { people, showShare } from '../people/people.svelte';
  import { settings } from '../settings/settings.svelte';
  import { Lookup } from '../ui/lookup.svelte';
  import { notices } from '../ui/notices.svelte';

  const desk = getDesk();
  const { study } = desk;
  /** Looking for gaps takes a while, so it waits until you stop adding moves. */
  const PAUSE = 700;

  const { values } = $derived(settings);
  const isSymbols = $derived(values.notation === 'symbols');
  const side = $derived(desk.repertoire);
  const answers = $derived(
    [...study.nodes.values()].filter(({ id, fen }) => id && turnOf(fen) !== side).length,
  );
  const gaps = new Lookup(
    () =>
      study.name === null
        ? undefined
        : {
            name: study.name,
            rating: values.yourRating,
            // Asks again when there are other moves, or the model arrives.
            nodes: study.nodes,
            isInstalled: people.isInstalled,
          },
    ({ name, rating }) => api.repertoireGaps(name, rating),
    PAUSE,
  );

  async function practise() {
    const { name } = study;
    const exercises = name && (await notices.attempt(() => api.repertoireLines(name)));
    if (exercises) desk.solve({ title: name.split('/').at(-1) ?? name, exercises });
  }

  const remove = () =>
    study.edit([{ kind: 'header', name: 'Repertoire', value: '' }], false).then(() => {
      desk.show('moves');
    });
</script>

<section aria-label={t('Repertoire')}>
  <p>
    {t(
      side === 'black'
        ? 'Every move you play for Black on this board is an answer to learn.'
        : 'Every move you play for White on this board is an answer to learn.',
    )}
    {t('There are {n} answers so far.', { n: answers })}
  </p>
  <div>
    <button type="button" class="primary" disabled={!answers} onclick={practise}>
      {t('Practise every line')}
    </button>
    <button type="button" onclick={remove}>{t('Stop using as a repertoire')}</button>
  </div>

  <h2>{t('Likely moves without an answer')}</h2>
  {#if gaps.problem}
    <p role="alert">{gaps.problem}</p>
  {:else if gaps.answer?.length}
    <ul>
      {#each gaps.answer as gap (`${gap.fen} ${gap.san}`)}
        <li>
          <button type="button" onclick={() => desk.answer(gap.fen, gap.san)}>
            <span>
              <b><bdi>{showNext(gap.fen, gap.san, isSymbols)}</bdi></b>
              {#if gap.line.length}
                <small class="muted">
                  {t('after {line}', { line: showLine(gap.fen, gap.line, isSymbols) })}
                </small>
              {/if}
            </span>
            <span class="muted numbers">
              {t('in {share} of games', { share: showShare(gap.share) })}
            </span>
          </button>
        </li>
      {/each}
    </ul>
    <p class="muted">{t('Pick one, then play your answer on the board.')}</p>
  {:else if gaps.answer && study.nodes.size > 1}
    <p class="muted">{t('None. Nice work.')}</p>
  {:else if gaps.isBusy}
    <p class="muted">{t('Looking…')}</p>
  {:else}
    <p class="muted">{t('Play your first move on the board.')}</p>
  {/if}
  {#if !people.isInstalled}
    <p class="muted">
      <Say
        text={'Counted from your games and databases. The model of people on the {page} also knows what players at your level do.'}
      >
        {#snippet page()}<button type="button" class="link" onclick={() => desk.learn('openings')}>
            {t('Learn page')}
          </button>{/snippet}
      </Say>
    </p>
  {/if}
</section>

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 14px 16px 16px;
  }

  div {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  li button {
    display: flex;
    gap: 12px;
    justify-content: space-between;
    width: 100%;
    text-align: start;
    background: none;
    border-color: transparent;
  }

  small {
    display: block;
  }

  .numbers {
    flex: none;
  }

  li button:hover {
    background: var(--accent-soft);
  }
</style>
