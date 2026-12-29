<script lang="ts">
  import { t } from '../language/language.svelte';
  import type { Snippet } from 'svelte';
  import IconButton from './IconButton.svelte';
  import NoticeBar from './NoticeBar.svelte';

  interface Props {
    title: string;
    /** Shows a button to go back a step. */
    onback?: () => void;
    width?: string;
    onclose: () => void;
    children: Snippet;
  }

  let { title, onback, width = '520px', onclose, children }: Props = $props();
  const id = $props.id();

  function open(dialog: HTMLDialogElement) {
    dialog.showModal();
  }

  function closeOnBackdrop(event: MouseEvent) {
    if (event.target === event.currentTarget) onclose();
  }
</script>

<dialog aria-labelledby={id} style:width {onclose} onclick={closeOnBackdrop} {@attach open}>
  <div class="content">
    <header>
      {#if onback}<IconButton icon="back" label={t('Back')} data-back onclick={onback} />{/if}
      <h2 {id}>{title}</h2>
      <IconButton icon="close" label={t('Close')} onclick={onclose} />
    </header>
    {@render children()}
  </div>
  <!-- Everything outside an open dialog cannot be clicked. -->
  <NoticeBar />
</dialog>

<style>
  dialog {
    max-width: calc(100vw - 32px);
    max-height: calc(100dvh - 32px);
    padding: 0;
    color: var(--text);
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 12px;
  }

  dialog::backdrop {
    background: rgb(0 0 0 / 45%);
  }

  .content {
    display: flex;
    flex-direction: column;
    gap: 16px;
    padding: 20px;
  }

  @media (max-width: 720px) {
    /* A sheet from the bottom, where the thumb is. */
    dialog {
      width: 100% !important;
      max-width: none;
      max-height: calc(100dvh - 40px - env(safe-area-inset-top));
      margin: auto 0 0;
      border-width: 1px 0 0;
      border-radius: 18px 18px 0 0;
    }

    .content {
      padding: 12px 16px calc(16px + env(safe-area-inset-bottom));
    }

    .content > :global(button.primary) {
      min-height: 48px;
    }
  }

  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  h2 {
    flex: 1;
    font-size: 1.25rem;
  }
</style>
