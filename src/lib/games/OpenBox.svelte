<script lang="ts">
  import * as api from '../api';
  import { getDesk } from '../desk.svelte';
  import { t } from '../language/language.svelte';
  import { notices } from '../ui/notices.svelte';

  /** `onadded`: several games were saved, so none of them was opened. */
  let { onadded }: { onadded: () => void } = $props();

  const desk = getDesk();
  let text = $state('');
  let isBusy = $state(false);

  async function add(read: () => Promise<string[]>) {
    isBusy = true;
    const names = (await notices.attempt(read)) ?? [];
    isBusy = false;
    const [only] = names;
    if (names.length === 1 && only) return desk.openSaved(only);
    if (names.length) {
      text = '';
      notices.tell(t('Added {n} new games.', { n: names.length }));
      onadded();
    }
  }

  function open(event: SubmitEvent) {
    event.preventDefault();
    if (text.trim()) void add(() => api.importText(text));
  }

  /** Enter opens. A PGN is pasted, not typed, so it needs no new lines from here. */
  function openOnEnter(event: KeyboardEvent & { currentTarget: HTMLTextAreaElement }) {
    if (event.key !== 'Enter' || event.shiftKey) return;
    event.preventDefault();
    event.currentTarget.form?.requestSubmit();
  }
</script>

<form onsubmit={open}>
  <textarea
    rows="1"
    aria-label={t('Link, PGN or FEN')}
    placeholder={t('Paste a Lichess or Chess.com link, a PGN or a FEN')}
    bind:value={text}
    onkeydown={openOnEnter}></textarea>
  <button type="submit" class="primary" disabled={isBusy || !text.trim()}>
    {isBusy ? t('Opening…') : t('Open')}
  </button>
  <button type="button" disabled={isBusy} onclick={() => add(api.importFile)}>
    {t('Choose a PGN file')}
  </button>
  <button type="button" onclick={() => desk.readPicture()}>{t('Read a picture')}</button>
  <button type="button" onclick={desk.setUp}>{t('Set up a position')}</button>
</form>

<style>
  form {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  textarea {
    flex: 1 1 260px;
    min-height: 36px;
    resize: vertical;
  }
</style>
