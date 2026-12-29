<script lang="ts">
  import { t } from '../language/language.svelte';
  import Row from '../ui/Row.svelte';
  import type { PictureModel } from './models.svelte';

  let { model }: { model: PictureModel } = $props();
</script>

<Row title={t(model.title)} about={t(model.about)} task={model.task}>
  {#if model.isInstalled}
    <b class="on">{t('Installed')}</b>
  {:else}
    <button type="button" class="primary" onclick={model.install}>
      {t('Get')} <span class="visually-hidden">{t(model.title)}</span>
    </button>
  {/if}
</Row>
