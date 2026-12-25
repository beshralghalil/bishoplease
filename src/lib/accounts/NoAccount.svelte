<script lang="ts">
  import { getDesk } from '../desk.svelte';
  import { collection } from '../games/collection.svelte';
  import AddPerson from './AddPerson.svelte';

  const desk = getDesk();
</script>

{#if collection.person}
  <div>
    <button type="button" onclick={() => desk.go('accounts')}>
      Link an account for {collection.person.name}
    </button>
  </div>
{:else}
  <AddPerson />
{/if}
