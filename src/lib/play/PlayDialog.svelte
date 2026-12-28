<script lang="ts">
  import { getDesk } from '../desk.svelte';
  import { t } from '../language/language.svelte';
  import { people } from '../people/people.svelte';
  import PeopleModel from '../people/PeopleModel.svelte';
  import { relevant } from '../settings/definitions';
  import SettingField from '../settings/SettingField.svelte';
  import { settings } from '../settings/settings.svelte';
  import Dialog from '../ui/Dialog.svelte';

  let { onstart, onclose }: { onstart: () => void; onclose: () => void } = $props();

  const desk = getDesk();
  const engine = $derived(desk.opponent);
  const hasRatings = $derived(engine?.available.some(({ name }) => name === 'UCI_Elo'));
  const isPerson = $derived(settings.values.botOpponent === 'person');
  const isElo = $derived(!isPerson && settings.values.botStrength === 'elo');
  const isReady = $derived(isPerson ? people.isInstalled : engine && (!isElo || hasRatings));
  const definitions = $derived(
    relevant(settings.values).filter(({ area }) => area === 'Bot games'),
  );
</script>

<Dialog title={t('Play a bot')} {onclose}>
  <div>
    {#each definitions as definition (definition.key)}<SettingField {definition} />{/each}
  </div>
  {#if isElo && !hasRatings}
    <p role="alert">{t('This engine cannot play at a chosen rating. Pick another strength.')}</p>
  {/if}
  {#if isPerson}<PeopleModel />{/if}
  <button type="button" class="primary" disabled={!isReady} onclick={onstart}>
    {t('Start game')}
  </button>
</Dialog>
