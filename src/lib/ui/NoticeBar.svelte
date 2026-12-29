<script lang="ts">
  import { t } from '../language/language.svelte';
  import IconButton from './IconButton.svelte';
  import { notices } from './notices.svelte';

  const notice = $derived(notices.current);

  function act() {
    notice?.action?.run();
    notices.dismiss();
  }

  // Modal dialogs cover everything that is not in the top layer.
  function raise(element: HTMLElement) {
    element.showPopover();
  }
</script>

{#if notice}
  {#key notice}
    <div
      class={['notice', { error: notice.isError }]}
      role={notice.isError ? 'alert' : 'status'}
      popover="manual"
      {@attach raise}
    >
      <p>{notice.text}</p>
      {#if notice.action}
        <button type="button" onclick={act}>{notice.action.label}</button>
      {/if}
      <IconButton icon="close" label={t('Dismiss')} onclick={() => notices.dismiss()} />
    </div>
  {/key}
{/if}

<style>
  .notice {
    display: flex;
    gap: 12px;
    align-items: center;
    max-width: min(560px, calc(100vw - 32px));
    margin: auto auto 20px;
    padding: 8px;
    padding-inline-start: 16px;
    color: var(--text);
    background: var(--raised);
    border: 1px solid var(--border);
    border-radius: 10px;
    box-shadow: var(--shadow);
  }

  /* Above the main menu. */
  @media (max-width: 720px) {
    .notice {
      margin-bottom: calc(76px + env(safe-area-inset-bottom));
    }
  }

  .error {
    border-color: var(--danger);
  }
</style>
