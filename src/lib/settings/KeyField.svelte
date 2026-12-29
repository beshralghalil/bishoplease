<script lang="ts">
  import { t } from '../language/language.svelte';
  import IconButton from '../ui/IconButton.svelte';
  import type { Command } from './shortcuts';
  import { readKey, showKey, SHORTCUTS } from './shortcuts';
  import { settings } from './settings.svelte';

  interface Props {
    id: string;
    name: string;
    label: string;
    value: string;
    onchange: (keys: string) => void;
  }

  let { id, name, label, value, onchange }: Props = $props();

  let isListening = $state(false);

  /** The first command in the list wins when two share a key. */
  const twin = $derived(
    SHORTCUTS.find(
      ({ key }) => value && key !== name && settings.values[key satisfies Command] === value,
    ),
  );

  function listen(event: KeyboardEvent) {
    if (!isListening || event.key === 'Tab') return;
    event.preventDefault();
    event.stopPropagation();
    if (event.key === 'Escape') isListening = false;
    const keys = readKey(event);
    if (!isListening || !keys) return;
    isListening = false;
    onchange(keys);
  }
</script>

{#if twin}<span class="twin">{t('Also: {label}', { label: t(twin.label) })}</span>{/if}
<button
  type="button"
  {id}
  aria-pressed={isListening}
  aria-label="{label}: {isListening ? t('press the new keys') : showKey(value) || t('no key')}"
  onclick={() => (isListening = !isListening)}
  onkeydown={listen}
  onblur={() => (isListening = false)}
>
  {isListening ? t('Press the new keys') : showKey(value) || t('None')}
</button>
{#if value}
  <IconButton
    icon="close"
    label={t('No key for {label}', { label })}
    onclick={() => onchange('')}
  />
{/if}

<style>
  button[aria-pressed='true'] {
    border-color: var(--accent);
  }

  .twin {
    font-size: 0.8125rem;
    color: var(--danger);
  }
</style>
