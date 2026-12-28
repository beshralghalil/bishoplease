<script lang="ts">
  import * as api from '../api';
  import { isPhone } from '../ui/device';
  import Dialog from '../ui/Dialog.svelte';
  import { notices } from '../ui/notices.svelte';

  /** `folder` holds the saved games. */
  let { folder, onclose }: { folder: string; onclose: () => void } = $props();

  let withGames = $state(false);
</script>

<Dialog title="Clear app data" {onclose}>
  <p>
    Removes your accounts, reviews, training, engines, downloads and settings from this device. You
    cannot undo it.
  </p>
  <label>
    <input type="checkbox" bind:checked={withGames} />
    <span>Also delete my saved games <small class="muted">{folder}</small></span>
  </label>
  <div class="row">
    <button
      type="button"
      class="danger"
      onclick={() => notices.attempt(() => api.clearData(withGames))}
    >
      {isPhone ? 'Clear and close' : 'Clear and restart'}
    </button>
    <button type="button" onclick={onclose}>Cancel</button>
  </div>
</Dialog>

<style>
  label {
    display: flex;
    gap: 10px;
    align-items: start;
  }

  small {
    display: block;
    overflow-wrap: anywhere;
  }

  .danger {
    color: var(--danger);
  }
</style>
