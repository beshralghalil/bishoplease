<script lang="ts">
  import * as api from '../api';
  import { getDesk } from '../desk.svelte';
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
      desk.tab = 'moves';
    });
</script>

<section aria-label="Repertoire">
  <p>
    Every move you play for {side === 'black' ? 'Black' : 'White'} on this board is an answer to learn.
    There {answers === 1 ? 'is 1 answer' : `are ${answers} answers`} so far.
  </p>
  <div>
    <button type="button" class="primary" disabled={!answers} onclick={practise}>
      Practise every line
    </button>
    <button type="button" onclick={remove}>Stop using as a repertoire</button>
  </div>

  <h2>Likely moves without an answer</h2>
  {#if gaps.problem}
    <p role="alert">{gaps.problem}</p>
  {:else if gaps.answer?.length}
    <ul>
      {#each gaps.answer as gap (`${gap.fen} ${gap.san}`)}
        <li>
          <button type="button" onclick={() => desk.answer(gap.fen, gap.san)}>
            <span>
              <b>{showNext(gap.fen, gap.san, isSymbols)}</b>
              {#if gap.line.length}
                <small class="muted">after {showLine(gap.fen, gap.line, isSymbols)}</small>
              {/if}
            </span>
            <span class="muted numbers">in {showShare(gap.share)} of games</span>
          </button>
        </li>
      {/each}
    </ul>
    <p class="muted">Pick one, then play your answer on the board.</p>
  {:else if gaps.answer && study.nodes.size > 1}
    <p class="muted">None. Nice work.</p>
  {:else if gaps.isBusy}
    <p class="muted">Looking…</p>
  {:else}
    <p class="muted">Play your first move on the board.</p>
  {/if}
  {#if !people.isInstalled}
    <p class="muted">
      Counted from your games and databases. The model of people on the
      <button type="button" class="link" onclick={() => desk.learn('openings')}>Learn page</button>
      also knows what players at your level do.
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
    text-align: left;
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
