<script lang="ts">
  import { getDesk } from '../desk.svelte';
  import { t } from '../language/language.svelte';
  import { people } from '../people/people.svelte';

  interface Props {
    id: string;
    /** `person`, or the id of an engine. */
    value: string;
    onchange: (value: string) => void;
  }

  let { id, value, onchange }: Props = $props();

  const desk = getDesk();
  const engines = $derived(desk.analysis.list?.engines ?? []);
  // An engine that was removed is no longer an opponent.
  const chosen = $derived(value === 'person' ? value : desk.opponent?.id);
</script>

<select {id} bind:value={() => chosen, (next) => onchange(next ?? '')}>
  {#each engines as engine (engine.id)}
    <option value={engine.id}>{engine.name}</option>
  {/each}
  <option value="person">
    {people.isInstalled
      ? t('Maia, plays like people')
      : t('Maia, plays like people (not downloaded)')}
  </option>
</select>
