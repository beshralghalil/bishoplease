<script lang="ts">
  import * as api from '../api';
  import { getDesk } from '../desk.svelte';
  import { t } from '../language/language.svelte';
  import { settings } from '../settings/settings.svelte';
  import { compact } from '../ui/device';
  import Icon from '../ui/Icon.svelte';
  import { notices } from '../ui/notices.svelte';
  import { isSolved, nextDrill, type Drill } from './drills';

  let { drill }: { drill: Drill } = $props();

  const desk = getDesk();
  const { game, study } = desk;
  /** Half-moves before a draw can be claimed. An engine would go on for fifty moves. */
  const LONG = 24;

  const canClaim = $derived(drill.goal === 'draw' && study.nodes.size > LONG);
  const isDone = $derived(game.winner !== undefined && isSolved(drill, game.winner));
  let isChecking = $state(false);

  async function claim() {
    isChecking = true;
    await desk.claimDraw();
    isChecking = false;
  }

  async function next() {
    const solved = (await notices.attempt(api.solvedEndgames)) ?? [];
    const following = nextDrill(drill, desk.drills, new Set(solved));
    if (following) await desk.startDrill(following);
    else desk.learn('mistakes');
  }
</script>

<section class="panel parts" aria-label={t(drill.name)}>
  <div class="ask">
    {#if game.isPlaying}
      <h2>{drill.goal === 'win' ? t('Win this') : t('Hold the draw')}</h2>
      <p>{t(drill.tip)}</p>
    {:else}
      <h2 class={isDone ? 'solved' : 'failed'}>{isDone ? t('Solved') : t('Not yet')}</h2>
      <p aria-live="polite">{game.outcome}</p>
    {/if}
  </div>
  <div class="actions">
    {#if game.isPlaying}
      {#if canClaim}
        <button
          type="button"
          class="primary"
          disabled={isChecking || !game.isYourTurn}
          onclick={claim}
        >
          {t('Claim draw')}
        </button>
      {/if}
      {#if settings.values.takebacks}
        <button type="button" onclick={() => game.takeBack()}>
          <span class="on-phone"><Icon name="undo" /></span>{t('Take back')}
        </button>
      {/if}
      <!-- The menu of a phone has it. -->
      {#if !(compact.current && canClaim)}
        <button type="button" onclick={() => desk.startDrill(drill)}>
          <span class="on-phone"><Icon name="sync" /></span>{t('Start again')}
        </button>
      {/if}
    {:else}
      <button type="button" class={{ primary: isDone }} onclick={next}>
        {#if !isDone}<span class="on-phone"><Icon name="skip" /></span>{/if}{t('Next drill')}
      </button>
      <button type="button" class={{ primary: !isDone }} onclick={() => desk.startDrill(drill)}>
        {#if isDone}<span class="on-phone"><Icon name="sync" /></span>{/if}{t('Try again')}
      </button>
      {#if !compact.current}
        <button type="button" onclick={() => desk.analyseGame()}>{t('Analyse')}</button>
      {/if}
    {/if}
  </div>
</section>

<style>
  section,
  .ask {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  section {
    padding: 14px 16px;
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  .solved {
    color: var(--accent);
  }

  .failed {
    color: var(--danger);
  }
</style>
