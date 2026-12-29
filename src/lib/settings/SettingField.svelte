<script lang="ts">
  import { showNumber, t } from '../language/language.svelte';
  import type { Definition, Key } from './definitions';
  import Field from './Field.svelte';
  import KeyField from './KeyField.svelte';
  import OpponentPicker from '../play/OpponentPicker.svelte';
  import PictureChoice from './PictureChoice.svelte';
  import { settings } from './settings.svelte';

  let { definition }: { definition: Definition & { key: Key } } = $props();

  const id = $props.id();
  const { key } = $derived(definition);
  const value = $derived(settings.values[key]);
  const described = $derived(definition.help ? `${id}-help` : undefined);

  // The list of definitions guarantees that the value fits the key.
  const set = (next: unknown) => settings.set(key, next as never);
</script>

<Field
  {id}
  label={t(definition.label)}
  help={definition.help && t(definition.help)}
  badge={definition.badge}
  stacked={definition.kind === 'choice' && !!definition.preview}
  onreset={settings.isChanged(key) ? () => settings.reset([key]) : undefined}
>
  {#if definition.kind === 'toggle'}
    <input
      {id}
      type="checkbox"
      role="switch"
      aria-describedby={described}
      checked={value === true}
      onchange={(event) => set(event.currentTarget.checked)}
    />
  {:else if definition.kind === 'choice' && definition.preview}
    <PictureChoice
      {id}
      preview={definition.preview}
      options={definition.options}
      value={String(value)}
      onchange={set}
    />
  {:else if definition.kind === 'choice'}
    <select {id} aria-describedby={described} bind:value={() => value, set}>
      {#each definition.options as option (option.value)}
        <option value={option.value}>{t(option.label)}</option>
      {/each}
    </select>
  {:else if definition.kind === 'range'}
    <output for={id} class="numbers">{showNumber(Number(value))}{t(definition.unit)}</output>
    <input
      {id}
      type="range"
      aria-describedby={described}
      min={definition.min}
      max={definition.max}
      step={definition.step}
      bind:value={() => value, set}
    />
  {:else if definition.kind === 'shortcut'}
    <KeyField {id} name={key} label={t(definition.label)} value={String(value)} onchange={set} />
  {:else if definition.kind === 'opponent'}
    <OpponentPicker {id} value={String(value)} onchange={set} />
  {:else if definition.kind === 'layout'}
    <output {id} class="muted">{value ? t('Arranged by you') : t('Default')}</output>
  {:else}
    <input
      {id}
      type="color"
      aria-describedby={described}
      value={String(value)}
      oninput={(event) => set(event.currentTarget.value)}
    />
  {/if}
</Field>
