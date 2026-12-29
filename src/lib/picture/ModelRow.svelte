<script lang="ts">
  import Row from '../ui/Row.svelte';
  import type { PictureModel } from './models.svelte';

  let { model }: { model: PictureModel } = $props();
</script>

<Row title={model.title} about={model.about} task={model.task}>
  {#if model.isInstalled}
    <b class="on">Installed</b>
  {:else}
    <button type="button" class="primary" onclick={model.install}>
      Get <span class="visually-hidden">{model.title}</span>
    </button>
  {/if}
</Row>
