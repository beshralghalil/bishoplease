<script lang="ts">
  import { getDesk } from '../desk.svelte';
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
  <button type="button" onclick={() => choose(() => (desk.dialog = 'play'))}>
    <Icon name="play" />New game
  </button>
  <button type="button" onclick={() => choose(desk.leave)}>
    <Icon name="home" />{desk.game.isPlaying ? 'Leave. The game waits for you' : 'Leave'}
  </button>
</div>
