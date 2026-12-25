<script lang="ts">
  import type { Snippet } from 'svelte';
  import IconButton from './IconButton.svelte';
  import NoticeBar from './NoticeBar.svelte';

  interface Props {
    title: string;
    width?: string;
    onclose: () => void;
    children: Snippet;
  }

  let { title, width = '520px', onclose, children }: Props = $props();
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
      <h2 {id}>{title}</h2>
      <IconButton icon="close" label="Close" onclick={onclose} />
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
    background: rgb(20 12 36 / 45%);
  }

  .content {
    display: flex;
    flex-direction: column;
    gap: 16px;
    padding: 20px;
  }

  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  h2 {
    font-size: 1.25rem;
  }
</style>
