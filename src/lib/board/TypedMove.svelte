<script lang="ts">
  import { t } from '../language/language.svelte';
  /** `onmove` says whether the move was legal. */
  let { onmove }: { onmove: (text: string) => Promise<unknown> } = $props();

  let text = $state('');

  async function play(event: SubmitEvent) {
    event.preventDefault();
    const typed = text.trim();
    text = '';
    if (typed) await onmove(typed);
  }
</script>

<form onsubmit={play}>
  <input
    type="text"
    id="typed-move"
    aria-label={t('Type a move')}
    placeholder={t('Type a move (M)')}
    autocomplete="off"
    spellcheck="false"
    maxlength="10"
    bind:value={text}
  />
</form>

<style>
  input {
    width: 10.5rem;
    padding-block: 5px;
  }

  /* Nobody types moves on a phone. */
  @media (max-width: 720px), (max-height: 500px) {
    form {
      display: none;
    }
  }
</style>
