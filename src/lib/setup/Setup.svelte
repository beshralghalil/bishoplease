<script lang="ts">
  import logo from '../../assets/logo.svg';
  import AddPerson from '../accounts/AddPerson.svelte';
  import type { Analysis } from '../engine/analysis.svelte';
  import Installer from '../engine/Installer.svelte';
  import { collection } from '../games/collection.svelte';
  import Dialog from '../ui/Dialog.svelte';

  let { analysis, onclose }: { analysis: Analysis; onclose: () => void } = $props();

  // svelte-ignore state_referenced_locally
  let step = $state<'engine' | 'accounts'>(analysis.active ? 'accounts' : 'engine');

  function next() {
    if (collection.people.length) onclose();
    else step = 'accounts';
  }
</script>

<Dialog title="Welcome to Bishop, Please" {onclose}>
  <div>
    <img src={logo} alt="" width="72" height="72" />
    {#if step === 'engine'}
      <p>
        Install an engine to analyse games and play against. It runs on your computer, so it also
        works offline.
      </p>
    {:else}
      <p>
        Link your accounts, and your games come here by themselves. The engine finds your mistakes
        and brilliant moves in them.
      </p>
    {/if}
  </div>
  {#if step === 'engine'}
    <Installer {analysis} onlyBest ondone={next} />
    <button type="button" onclick={next}>Continue without an engine</button>
  {:else}
    <AddPerson ondone={onclose} />
    <button type="button" onclick={onclose}>Skip, I can do this later</button>
  {/if}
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
