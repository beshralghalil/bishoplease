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
  let camera = $state<HTMLInputElement>();

  function choose(event: Event & { currentTarget: HTMLInputElement }) {
    const [file] = event.currentTarget.files ?? [];
    if (file) void notices.attempt(async () => onpicture(await read(file)));
    // The same file can be chosen again.
    event.currentTarget.value = '';
  }

  /** The camera leaves its photo in the folder of the app, where nothing else deletes it. */
  const read = (file: File) => fromFile(file).finally(() => window.PhoneScreen?.deletePhotos());

  const paste = () => notices.attempt(async () => onpicture(await api.pastePicture()));
</script>

<svelte:window onpaste={() => !isPhone && paste()} />

<div>
  {#if isPhone}
    <input
      type="file"
      accept="image/*"
      capture="environment"
      class="visually-hidden"
      tabindex="-1"
      aria-label={t('Take a photo')}
      bind:this={camera}
      onchange={choose}
    />
    <button type="button" class={{ primary: isNext }} onclick={() => camera?.click()}>
      {t('Take a photo')}
    </button>
  {/if}
  <input
    type="file"
    accept="image/*"
    class="visually-hidden"
    tabindex="-1"
    aria-label={t('Picture')}
    bind:this={input}
    onchange={choose}
  />
  <button type="button" class={{ primary: isNext && !isPhone }} onclick={() => input.click()}>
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
