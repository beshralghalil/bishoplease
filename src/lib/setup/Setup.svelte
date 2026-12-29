<script lang="ts">
  import logo from '../../assets/logo.svg';
  import AddPerson from '../accounts/AddPerson.svelte';
  import type { Analysis } from '../engine/analysis.svelte';
  import Installer from '../engine/Installer.svelte';
  import { collection } from '../games/collection.svelte';
  import { t } from '../language/language.svelte';
  import { DEFINITIONS, relevant, type Key } from '../settings/definitions';
  import SettingField from '../settings/SettingField.svelte';
  import { settings } from '../settings/settings.svelte';
  import Dialog from '../ui/Dialog.svelte';

  interface Props {
    analysis: Analysis;
    /** The first start, which also asks how the app should look and work. */
    isWelcome?: boolean;
    onclose: () => void;
  }

  let { analysis, isWelcome = false, onclose }: Props = $props();

  const TITLES = {
    look: 'Choose a look',
    habits: 'Make it yours',
    engine: 'Get an engine',
    accounts: 'Link your accounts',
  };
  type Step = keyof typeof TITLES;
  const ASKED: Partial<Record<Step, Key[]>> = {
    look: ['language', 'appearance', 'scheme', 'accent', 'pieceSet'],
    habits: ['yourRating', 'view', 'moveBy', 'reviewAuto', 'sounds'],
  };

  /** Not worked out again, or a step would disappear while it is done. */
  function missing(): Step[] {
    const steps: Step[] = isWelcome ? ['look', 'habits'] : [];
    if (!analysis.active) steps.push('engine');
    if (!collection.people.length) steps.push('accounts');
    return steps;
  }
  const steps = missing();
  let at = $state(0);
  const step = $derived(steps[at]);
  const isLast = $derived(at === steps.length - 1);
  const asked = $derived(
    (step && ASKED[step])?.flatMap((key) => {
      const shown = new Set(relevant(settings.values).map(({ key }) => key));
      return DEFINITIONS.filter((definition) => definition.key === key && shown.has(key));
    }),
  );

  const next = () => (isLast ? onclose() : (at += 1));
</script>

<Dialog
  title={isWelcome && at === 0 ? t('Welcome to Bishop, Please') : step ? t(TITLES[step]) : ''}
  width="600px"
  onback={at ? () => (at -= 1) : undefined}
  {onclose}
>
  {#if isWelcome}
    <div class="top">
      <img src={logo} alt="" width="48" height="48" />
      <progress
        max={steps.length}
        value={at + 1}
        aria-label={t('Step {at} of {total}', { at: at + 1, total: steps.length })}
      ></progress>
    </div>
  {/if}
  {#if asked}
    <div class="fields">
      {#each asked as definition (definition.key)}<SettingField {definition} />{/each}
    </div>
    <button type="button" class="primary" onclick={next}>{isLast ? t('Done') : t('Next')}</button>
  {:else if step === 'engine'}
    <p>
      {t(
        'Install an engine to analyse games and play against. It runs on your computer, so it also works offline.',
      )}
    </p>
    <Installer {analysis} onlyBest ondone={next} />
    <button type="button" onclick={next}>{t('Continue without an engine')}</button>
  {:else}
    <AddPerson ondone={onclose} />
    <button type="button" onclick={onclose}>{t('Skip, I can do this later')}</button>
  {/if}
</Dialog>

<style>
  .top {
    display: flex;
    gap: 16px;
    align-items: center;
  }

  progress {
    flex: 1;
    height: 6px;
    accent-color: var(--accent);
  }

  /* Always in reach, also under a long list of pictures. */
  .primary {
    position: sticky;
    bottom: 12px;
    box-shadow: 0 0 0 16px var(--surface);
    flex: none;
  }
</style>
