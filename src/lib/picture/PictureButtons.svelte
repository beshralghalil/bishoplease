<script lang="ts">
  import * as api from '../api';
  import { t } from '../language/language.svelte';
  import { isPhone } from '../ui/device';
  import { notices } from '../ui/notices.svelte';
  import { fromFile } from './load';

  interface Props {
    /** Whether this is the next thing to do. */
    isNext: boolean;
    onpicture: (picture: ImageBitmap) => unknown;
  }

  let { isNext, onpicture }: Props = $props();
  let input: HTMLInputElement;

  function choose(event: Event & { currentTarget: HTMLInputElement }) {
    const [file] = event.currentTarget.files ?? [];
    if (file) void notices.attempt(async () => onpicture(await fromFile(file)));
    // The same file can be chosen again.
    event.currentTarget.value = '';
  }

  const paste = () => notices.attempt(async () => onpicture(await api.pastePicture()));
</script>

<svelte:window onpaste={() => !isPhone && paste()} />

<div>
  <input
    type="file"
    accept="image/*"
    class="visually-hidden"
    tabindex="-1"
    aria-label={t('Picture')}
    bind:this={input}
    onchange={choose}
  />
  <button type="button" class={{ primary: isNext }} onclick={() => input.click()}>
    {t('Choose a picture')}
  </button>
  {#if !isPhone}
    <button type="button" onclick={paste}>{t('Paste')}</button>
  {/if}
</div>

<style>
  div {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
</style>
