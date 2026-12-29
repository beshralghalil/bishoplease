<script lang="ts">
  import { getDesk } from '../desk.svelte';
  import { t } from '../language/language.svelte';
  import { QUICK_SETTINGS } from '../settings/QuickSettings.svelte';
  import Icon from '../ui/Icon.svelte';
  import IconButton from '../ui/IconButton.svelte';

  /** What you rarely need during a game, for screens without a main menu beside it. */
  const desk = getDesk();
  const id = $props.id();

  function choose(run: () => void) {
    document.getElementById(id)?.hidePopover();
    run();
  }
</script>

<IconButton icon="more" label={t('Menu')} caption={t('Menu')} popovertarget={id} />
<div {id} class="sheet menu" popover>
  <button type="button" onclick={() => choose(() => (desk.isFlipped = !desk.isFlipped))}>
    <Icon name="flip" />{t('Turn the board')}
  </button>
  <button
    type="button"
    onclick={() => choose(() => document.getElementById(QUICK_SETTINGS)?.showPopover())}
  >
    <Icon name="settings" />{t('Settings')}
  </button>
  {#if desk.drill}
    {const drill = $derived(desk.drill)}
    <button type="button" onclick={() => choose(() => desk.startDrill(drill))}>
      <Icon name="sync" />{t('Start again')}
    </button>
    <button type="button" onclick={() => choose(() => desk.analyseGame())}>
      <Icon name="search" />{t('Analyse')}
    </button>
  {:else}
    <button type="button" onclick={() => choose(desk.playNew)}>
      <Icon name="play" />{t('New game')}
    </button>
  {/if}
  <button type="button" onclick={() => choose(desk.leave)}>
    <Icon name="home" />{desk.game.isPlaying ? t('Leave. The game waits for you') : t('Leave')}
  </button>
</div>
