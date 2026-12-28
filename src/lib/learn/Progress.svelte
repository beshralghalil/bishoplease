<script lang="ts">
  import * as api from '../api';
  import { locale, t } from '../language/language.svelte';
  import { startOfDay, streak } from '../train/plan';
  import { Lookup } from '../ui/lookup.svelte';

  const DAYS = 14;
  const today = new Date();
  const days = new Lookup(
    () => startOfDay(today),
    (day) => api.trainingProgress(day, DAYS),
  );
  const answer = $derived(days.answer ?? []);
  const row = $derived(streak(answer));
  const most = $derived(Math.max(10, ...answer.map(({ right, wrong }) => right + wrong)));
  const right = $derived(answer.reduce((sum, day) => sum + day.right, 0));
  const total = $derived(answer.reduce((sum, day) => sum + day.right + day.wrong, 0));

  const dayOf = (index: number) =>
    new Date(today.getFullYear(), today.getMonth(), today.getDate() - answer.length + 1 + index);
  const letter = new Intl.DateTimeFormat(locale(), { weekday: 'narrow' });
  const name = new Intl.DateTimeFormat(locale(), {
    weekday: 'long',
    month: 'short',
    day: 'numeric',
  });
</script>

<section aria-labelledby="progress">
  <h2 id="progress">{t('Last two weeks')}</h2>
  <p>
    {#if row > 1}<b>{t('{n} days in a row.', { n: row })}</b>{/if}
    {#if total}
      {t('{right} of {total} right.', { right, total })}
    {:else}
      {t('Nothing solved yet.')}
    {/if}
  </p>
  <ol>
    {#each answer as { right, wrong }, index (index)}
      <li
        title={t('{day}: {right} right, {wrong} wrong', {
          day: name.format(dayOf(index)),
          right,
          wrong,
        })}
      >
        <span class="visually-hidden">
          {t('{day}: {right} right, {wrong} wrong', {
            day: name.format(dayOf(index)),
            right,
            wrong,
          })}
        </span>
        <span class="bar" aria-hidden="true">
          <i class="wrong" style:height="{(wrong / most) * 100}%"></i>
          <i class="right" style:height="{(right / most) * 100}%"></i>
        </span>
        <small class={['muted', { today: index === answer.length - 1 }]} aria-hidden="true">
          {letter.format(dayOf(index))}
        </small>
      </li>
    {/each}
  </ol>
  {#if total}
    <p class="legend muted" aria-hidden="true">
      <span><i class="right"></i>{t('Right')}</span>
      <span><i class="wrong"></i>{t('Wrong')}</span>
    </p>
  {/if}
</section>

<style>
  ol {
    display: grid;
    grid-auto-columns: 1fr;
    grid-auto-flow: column;
    gap: 5px;
  }

  li {
    display: grid;
    gap: 2px;
    text-align: center;
  }

  .bar {
    display: flex;
    flex-direction: column;
    gap: 2px;
    justify-content: end;
    height: 76px;
    border-bottom: 1px solid var(--border);
  }

  i {
    display: block;
    border-radius: 2px;
  }

  .right {
    background: var(--best);
  }

  .wrong {
    background: var(--mistake);
  }

  .today {
    font-weight: 700;
    color: var(--text);
  }

  .legend {
    display: flex;
    gap: 16px;
    font-size: 0.8125rem;
  }

  .legend span {
    display: flex;
    gap: 6px;
    align-items: center;
  }

  .legend i {
    width: 10px;
    height: 10px;
  }
</style>
