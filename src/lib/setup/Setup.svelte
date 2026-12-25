<script lang="ts">
  import logo from '../../assets/logo.svg';
  import type { Analysis } from '../engine/analysis.svelte';
  import Installer from '../engine/Installer.svelte';
  import Dialog from '../ui/Dialog.svelte';

  let { analysis, onclose }: { analysis: Analysis; onclose: () => void } = $props();
</script>

<Dialog title="Welcome to Bishop, Please" {onclose}>
  <div>
    <img src={logo} alt="" width="72" height="72" />
    <p>
      Install an engine to analyse games and play against. It runs on your computer, so it also
      works offline.
    </p>
  </div>
  <Installer {analysis} onlyBest ondone={onclose} />
  <button type="button" onclick={onclose}>Continue without an engine</button>
</Dialog>

<style>
  div {
    display: flex;
    gap: 16px;
    align-items: center;
  }

  img {
    flex: none;
  }
</style>
