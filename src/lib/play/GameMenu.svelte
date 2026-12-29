<script lang="ts">
  import { getDesk } from '../desk.svelte';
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

<IconButton icon="more" label="Menu" caption="Menu" popovertarget={id} />
<div {id} class="sheet menu" popover>
  <button type="button" onclick={() => choose(() => (desk.isFlipped = !desk.isFlipped))}>
    <Icon name="flip" />Turn the board
  </button>
  <button
    type="button"
    onclick={() => choose(() => document.getElementById(QUICK_SETTINGS)?.showPopover())}
  >
    <Icon name="settings" />Settings
  </button>
  {#if desk.drill}
    {const drill = $derived(desk.drill)}
    <button type="button" onclick={() => choose(() => desk.startDrill(drill))}>
      <Icon name="sync" />Start again
    </button>
    <button type="button" onclick={() => choose(() => desk.analyseGame())}>
      <Icon name="search" />Analyse
    </button>
  {:else}
    <button type="button" onclick={() => choose(desk.playNew)}>
      <Icon name="play" />New game
    </button>
  {/if}
  <button type="button" onclick={() => choose(desk.leave)}>
    <Icon name="home" />{desk.game.isPlaying ? 'Leave. The game waits for you' : 'Leave'}
  </button>
</div>
