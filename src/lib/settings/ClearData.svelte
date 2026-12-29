<script lang="ts">
  import * as api from '../api';
  import { t } from '../language/language.svelte';
  import { isPhone } from '../ui/device';
  import Dialog from '../ui/Dialog.svelte';
  import { notices } from '../ui/notices.svelte';

  /** `folder` holds the saved games. */
  let { folder, onclose }: { folder: string; onclose: () => void } = $props();

  let withGames = $state(false);
</script>

<Dialog title={t('Clear app data')} {onclose}>
  <p>
    {t(
      'Removes your accounts, reviews, training, engines, downloads and settings from this device. You cannot undo it.',
    )}
  </p>
  <label>
    <input type="checkbox" bind:checked={withGames} />
    <span>{t('Also delete my saved games')} <small class="muted"><bdi>{folder}</bdi></small></span>
  </label>
  <div class="row">
    <button
      type="button"
      class="danger"
      onclick={() => notices.attempt(() => api.clearData(withGames))}
    >
      {isPhone ? t('Clear and close') : t('Clear and restart')}
    </button>
    <button type="button" onclick={onclose}>{t('Cancel')}</button>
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
