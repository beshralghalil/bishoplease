<script lang="ts">
  import { people } from '../people/people.svelte';
  import PeopleModel from '../people/PeopleModel.svelte';
  import { relevant } from '../settings/definitions';
  import Field from '../settings/Field.svelte';
  import SettingField from '../settings/SettingField.svelte';
  import { settings } from '../settings/settings.svelte';
  import Dialog from '../ui/Dialog.svelte';
  import type { Analysis } from '../engine/analysis.svelte';
  import type { InstalledEngine } from '../api';

  interface Props {
    analysis: Analysis;
    onstart: (engine: InstalledEngine | undefined) => void;
    onclose: () => void;
  }

  let { analysis, onstart, onclose }: Props = $props();

  const engines = $derived(analysis.list?.engines ?? []);
  let chosen = $derived(analysis.active?.id);
  const engine = $derived(engines.find(({ id }) => id === chosen));
  const hasRatings = $derived(engine?.available.some(({ name }) => name === 'UCI_Elo'));
  const isElo = $derived(settings.values.botStrength === 'elo');
  const isPerson = $derived(settings.values.botStrength === 'person');
  const isReady = $derived(isPerson ? people.isInstalled : engine && (!isElo || hasRatings));
  const definitions = $derived(
    relevant(settings.values).filter(({ area }) => area === 'Bot games'),
  );
</script>

<Dialog title="Play a bot" {onclose}>
  <div>
    {#if engines.length > 1 && !isPerson}
      <Field id="bot-engine" label="Engine">
        <select id="bot-engine" bind:value={chosen}>
          {#each engines as { id, name } (id)}<option value={id}>{name}</option>{/each}
        </select>
      </Field>
    {/if}
    {#each definitions as definition (definition.key)}<SettingField {definition} />{/each}
  </div>
  {#if isElo && !hasRatings}
    <p role="alert">This engine cannot play at a chosen rating. Pick another strength.</p>
  {/if}
  {#if isPerson}<PeopleModel />{/if}
  <button type="button" class="primary" disabled={!isReady} onclick={() => onstart(engine)}>
    Start game
  </button>
</Dialog>
