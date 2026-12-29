<script lang="ts">
  import * as api from '../api';
  import type { EngineOption, InstalledEngine, Limit } from '../api';
  import { t } from '../language/language.svelte';
  import Field from '../settings/Field.svelte';
  import { notices } from '../ui/notices.svelte';
  import type { Analysis } from './analysis.svelte';

  interface Props {
    analysis: Analysis;
    engine: InstalledEngine;
    /** Only when to stop, and how many lines to show. */
    isBrief?: boolean;
  }

  let { analysis, engine, isBrief = false }: Props = $props();

  const id = $props.id();
  /** Shown first, in plain words. The rest keep the engine's own names. */
  const COMMON: Record<string, { label: string; help: string }> = {
    MultiPV: { label: t('Lines'), help: t('How many candidate moves to show.') },
    Threads: { label: t('Threads'), help: t('More is faster, but slows down the computer.') },
    Hash: { label: t('Memory (MB)'), help: t('Helps in long analyses.') },
  };
  /** The app sets these itself. */
  const HIDDEN = ['UCI_ShowWDL', 'UCI_LimitStrength', 'UCI_Elo', 'UCI_Chess960', 'Ponder'];

  const options = $derived.by(() => {
    const shown = engine.available.filter(({ name }) =>
      isBrief ? name === 'MultiPV' : !HIDDEN.includes(name),
    );
    const common = Object.keys(COMMON);
    const rank = ({ name }: EngineOption) => common.indexOf(name) + 1 || common.length + 1;
    return shown.sort((a, b) => rank(a) - rank(b));
  });

  const valueOf = ({ options, automatic }: InstalledEngine, option: EngineOption) =>
    options[option.name] ?? automatic[option.name] ?? String(option.default);

  /** Saves and restarts, so a change shows in the analysis at once. */
  async function run(action: () => Promise<unknown>) {
    await notices.attempt(action);
    await analysis.start();
  }

  function set(target: InstalledEngine, name: string, value: string | undefined) {
    const options = { ...target.options };
    if (value === undefined) delete options[name];
    else options[name] = value;
    return run(() => api.configureEngine(target.id, options, target.limit));
  }

  function setNumber(target: InstalledEngine, option: EngineOption, input: HTMLInputElement) {
    if (option.kind !== 'spin') return;
    const value = Math.round(input.valueAsNumber);
    if (value >= option.min && value <= option.max) {
      return set(target, option.name, String(value));
    }
    input.value = valueOf(target, option);
    notices.fail(
      t('{name} must be between {min} and {max}.', {
        name: option.name,
        min: option.min,
        max: option.max,
      }),
    );
  }

  function setLimit(target: InstalledEngine, limit: Limit) {
    return run(() => api.configureEngine(target.id, target.options, limit));
  }

  const LIMITS: Record<Limit['kind'], Limit> = {
    never: { kind: 'never' },
    depth: { kind: 'depth', value: 24 },
    milliseconds: { kind: 'milliseconds', value: 10_000 },
  };

  function setLimitValue(target: InstalledEngine, input: HTMLInputElement) {
    const { limit } = target;
    if (limit.kind === 'never' || !(input.valueAsNumber >= 1)) return;
    const value = Math.round(input.valueAsNumber * (limit.kind === 'depth' ? 1 : 1000));
    return setLimit(target, { ...limit, value });
  }
</script>

{#if !isBrief && engine.id !== analysis.active?.id}
  <Field
    id="{id}-second"
    label={t('Second engine')}
    help={t('Shows its lines too. Both share the threads.')}
  >
    <input
      id="{id}-second"
      type="checkbox"
      role="switch"
      checked={engine.id === analysis.second?.active?.id}
      onchange={({ currentTarget: { checked } }) =>
        run(() => api.useSecondEngine(checked ? engine.id : null))}
    />
  </Field>
{/if}

{const { limit } = $derived(engine)}
<Field
  id="{id}-limit"
  label={t('Stop thinking')}
  onreset={limit.kind === 'never' ? undefined : () => setLimit(engine, LIMITS.never)}
>
  {#if limit.kind !== 'never'}
    <input
      type="number"
      min="1"
      aria-label={limit.kind === 'depth' ? t('Depth') : t('Seconds')}
      value={limit.kind === 'depth' ? limit.value : limit.value / 1000}
      onchange={(event) => setLimitValue(engine, event.currentTarget)}
    />
  {/if}
  <select
    id="{id}-limit"
    bind:value={() => limit.kind, (kind) => void setLimit(engine, LIMITS[kind])}
  >
    <option value="never">{t('Never')}</option>
    <option value="depth">{t('At a depth')}</option>
    <option value="milliseconds">{t('After some seconds')}</option>
  </select>
</Field>

{#each options as option (engine.id + option.name)}
  {const { name } = $derived(option)}
  {const field = $derived(`${id}-${name}`)}
  {const value = $derived(valueOf(engine, option))}
  {const isAutomatic = $derived(!(name in engine.options) && name in engine.automatic)}
  <Field
    id={field}
    label={COMMON[name]?.label ?? name}
    help={[COMMON[name]?.help, isAutomatic && t('Set automatically.')].filter(Boolean).join(' ')}
    onreset={name in engine.options ? () => set(engine, name, undefined) : undefined}
  >
    {#if option.kind === 'check'}
      <input
        id={field}
        type="checkbox"
        role="switch"
        checked={value === 'true'}
        onchange={(event) => set(engine, name, String(event.currentTarget.checked))}
      />
    {:else if option.kind === 'spin'}
      <input
        id={field}
        type="number"
        min={option.min}
        max={option.max}
        {value}
        onchange={(event) => setNumber(engine, option, event.currentTarget)}
      />
    {:else if option.kind === 'combo'}
      <select id={field} bind:value={() => value, (next) => void set(engine, name, next)}>
        {#each option.choices as choice (choice)}<option>{choice}</option>{/each}
      </select>
    {:else}
      <input
        id={field}
        type="text"
        {value}
        onchange={(event) => set(engine, name, event.currentTarget.value)}
      />
    {/if}
  </Field>
{/each}

{#if !isBrief}
  <button
    type="button"
    class="reset"
    disabled={!Object.keys(engine.options).length && engine.limit.kind === 'never'}
    onclick={() => run(() => api.configureEngine(engine.id, {}, { kind: 'never' }))}
  >
    {t('Reset this engine')}
  </button>
{/if}

<style>
  input[type='number'] {
    width: 6rem;
    padding: 5px 8px;
    background: var(--raised);
    border: 1px solid var(--border);
    border-radius: 6px;
  }

  .reset {
    margin-top: 16px;
  }
</style>
