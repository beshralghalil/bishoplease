<script lang="ts">
  import { getDesk } from '../desk.svelte';
  import { t } from '../language/language.svelte';
  import { people } from '../people/people.svelte';
  import PeopleModel from '../people/PeopleModel.svelte';
  import { relevant, type Key } from '../settings/definitions';
  import SettingField from '../settings/SettingField.svelte';
  import { settings } from '../settings/settings.svelte';
  import Dialog from '../ui/Dialog.svelte';
  import Tabs from '../ui/Tabs.svelte';
  import NearbyPlay from './NearbyPlay.svelte';

  let { onstart, onclose }: { onstart: () => void; onclose: () => void } = $props();

  const desk = getDesk();
  const id = $props.id();
  const CLOCK: Key[] = ['botClock', 'botMinutes', 'botIncrement'];
  const KEYS: Record<'friend' | 'nearby', Key[]> = {
    friend: [...CLOCK, 'friendBoard'],
    nearby: ['botColor', ...CLOCK],
  };

  const engine = $derived(desk.opponent);
  const hasBot = $derived(engine !== undefined || people.isInstalled);
  const isBot = $derived(desk.versus === 'bot');
  const hasRatings = $derived(engine?.available.some(({ name }) => name === 'UCI_Elo'));
  const isPerson = $derived(settings.values.botOpponent === 'person');
  const isElo = $derived(!isPerson && settings.values.botStrength === 'elo');
  const isReady = $derived(
    !isBot || (isPerson ? people.isInstalled : engine && (!isElo || hasRatings)),
  );
  const definitions = $derived(
    relevant(settings.values).filter(({ area, key }) =>
      desk.versus === 'bot' ? area === 'Bot games' : KEYS[desk.versus].includes(key),
    ),
  );
</script>

{#snippet fields()}
  {#each definitions as definition (definition.key)}<SettingField {definition} />{/each}
{/snippet}

<Dialog title={t('Play')} {onclose}>
  <Tabs
    label={t('Who to play')}
    controls={id}
    bind:value={desk.versus}
    tabs={[
      { id: 'bot', label: t('A bot') },
      { id: 'friend', label: t('Two players here') },
      { id: 'nearby', label: t('Nearby') },
    ]}
  />
  <div {id} role="tabpanel" aria-labelledby="tab-{desk.versus}">
    {#if isBot && !hasBot}
      <p>{t('A bot needs an engine.')}</p>
      <button type="button" class="primary" onclick={() => (desk.dialog = 'setup')}>
        {t('Get an engine')}
      </button>
    {:else if desk.versus === 'nearby'}
      <NearbyPlay {onstart}>{@render fields()}</NearbyPlay>
    {:else}
      {@render fields()}
      {#if isBot && isElo && !hasRatings}
        <p role="alert">
          {t('This engine cannot play at a chosen rating. Pick another strength.')}
        </p>
      {/if}
      {#if isBot && isPerson}<PeopleModel />{/if}
      <button type="button" class="primary" disabled={!isReady} onclick={onstart}>
        {t('Start game')}
      </button>
    {/if}
  </div>
  <button
    type="button"
    class="quiet"
    onclick={() => {
      onclose();
      desk.go('clock');
    }}
  >
    {t('Chess clock for a real board')}
  </button>
</Dialog>

<style>
  [role='tabpanel'] {
    display: grid;
    gap: 12px;
    padding-top: 8px;
  }

  [role='tabpanel'] > .primary {
    justify-self: start;
  }
</style>
