<script lang="ts">
  import * as api from '../api';
  import MiniBoard from '../board/MiniBoard.svelte';
  import { getDesk } from '../desk.svelte';
  import { collection } from '../games/collection.svelte';
  import { t } from '../language/language.svelte';
  import { settings } from '../settings/settings.svelte';
  import { Lookup } from '../ui/lookup.svelte';
  import { describe, firstFen, planFor } from './plan';
  import { reviewer } from './reviewer.svelte';

  const desk = getDesk();

  const today = new Lookup(
    () => {
      // These bring new things to do.
      void [reviewer.version, collection.version];
      return planFor(settings.values, new Date());
    },
    (plan) => api.trainingSession(plan),
  );
  const { exercises, done } = $derived(today.answer ?? { exercises: [], done: 0 });
  const first = $derived(exercises[0]);
</script>

<div class="box">
  <section aria-labelledby="today">
    {#if first}
      <button
        type="button"
        class="board"
        tabindex="-1"
        aria-hidden="true"
        onclick={() => desk.train()}
      >
        <MiniBoard fen={firstFen(first)} orientation={first.side} />
      </button>
    {/if}
    <div class="text">
      <h2 id="today">{t('Today’s training')}</h2>
      {#if today.problem}
        <p role="alert">{today.problem}</p>
      {:else if first}
        <p>
          {done
            ? t('{what} left. You have done {n}.', { what: describe(exercises), n: done })
            : t('{what}.', { what: describe(exercises) })}
        </p>
        {#if done}
          <progress max={done + exercises.length} value={done} aria-label={t('Done today')}
          ></progress>
        {/if}
        <div>
          <button type="button" class="primary" onclick={() => desk.train()}>
            {done ? t('Go on') : t('Start (button)')}
          </button>
          <button type="button" onclick={() => desk.openSettings('Training')}>
            {t('Change the plan')}
          </button>
        </div>
      {:else if done}
        <p>
          {t('Done for today. You solved {n} things.', { n: done })}
        </p>
      {:else if today.answer}
        <p>
          {t(
            'It is built from your openings, your mistakes and puzzles. Add at least one of them.',
          )}
        </p>
        <div>
          <button type="button" onclick={() => desk.learn('puzzles')}>{t('Get puzzles')}</button>
          <button type="button" onclick={() => desk.learn('openings')}>
            {t('Build a repertoire')}
          </button>
          <button type="button" onclick={() => desk.learn('mistakes')}>
            {t('Find my mistakes')}
          </button>
        </div>
      {/if}
    </div>
  </section>
</div>

<style>
  .box {
    container-type: inline-size;
  }

  section {
    display: flex;
    flex-direction: row;
    gap: 20px;
    align-items: center;
  }

  .board {
    flex: none;
    width: clamp(104px, 34cqi, 168px);
    padding: 0;
    background: none;
    border: 0;
  }

  .text {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .text > div {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  progress {
    width: 100%;
    accent-color: var(--accent);
  }
</style>
