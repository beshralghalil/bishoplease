<script lang="ts">
  import * as api from '../api';
  import type { EngineOption, InstalledEngine, Limit } from '../api';
  import { matches } from '../settings/definitions';
  import Field from '../settings/Field.svelte';
  import { notices } from '../ui/notices.svelte';
  import type { Analysis } from './analysis.svelte';

  let { analysis, query, onmore }: { analysis: Analysis; query: string; onmore: () => void } =
    $props();

  const id = $props.id();
  /** Shown first, in plain words. The rest keep the engine's own names. */
  const COMMON: Record<string, { label: string; help: string }> = {
    MultiPV: { label: 'Lines', help: 'How many candidate moves to show.' },
    Threads: { label: 'Threads', help: 'More is faster, but slows down the computer.' },
    Hash: { label: 'Memory (MB)', help: 'Helps in long analyses.' },
  };
  /** The app sets these itself. */
  const HIDDEN = ['UCI_ShowWDL', 'UCI_LimitStrength', 'UCI_Elo', 'UCI_Chess960', 'Ponder'];

  let chosen = $state<string>();
  const engines = $derived(analysis.list?.engines ?? []);
  const engine = $derived(engines.find(({ id }) => id === chosen) ?? analysis.active ?? engines[0]);
  const options = $derived.by(() => {
    const shown = (engine?.available ?? []).filter(({ name }) => !HIDDEN.includes(name));
    const common = Object.keys(COMMON);
    const rank = ({ name }: EngineOption) => common.indexOf(name) + 1 || common.length + 1;
    return shown
      .sort((a, b) => rank(a) - rank(b))
      .filter(({ name }) => matches(query, 'engine', name, COMMON[name]?.label));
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
    notices.fail(`${option.name} must be between ${option.min} and ${option.max}.`);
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

{#if engine}
  {#if !query}
    <Field id="{id}-engine" label="Engine" help={engine.program}>
      <select id="{id}-engine" bind:value={() => engine.id, (next) => (chosen = next)}>
        {#each engines as { id, name } (id)}<option value={id}>{name}</option>{/each}
      </select>
    </Field>
    <div class="actions">
      {#if engine.id === analysis.active?.id}
        <span class="muted">Used for analysis</span>
      {:else}
        <button type="button" onclick={() => run(() => api.useEngine(engine.id))}>
          Use for analysis
        </button>
        <label title="Shows its best lines too. Two engines share the threads.">
          <input
            type="checkbox"
            checked={engine.id === analysis.second?.active?.id}
            onchange={({ currentTarget: { checked } }) =>
              run(() => api.useSecondEngine(checked ? engine.id : null))}
          />
          Second engine
        </label>
      {/if}
      <button
        type="button"
        disabled={!Object.keys(engine.options).length && engine.limit.kind === 'never'}
        onclick={() => run(() => api.configureEngine(engine.id, {}, { kind: 'never' }))}
      >
        Reset this engine
      </button>
    </div>
  {/if}

  {#if matches(query, 'engine stop thinking time depth')}
    {const { limit } = $derived(engine)}
    <Field
      id="{id}-limit"
      label="Stop thinking"
      onreset={limit.kind === 'never' ? undefined : () => setLimit(engine, LIMITS.never)}
    >
      {#if limit.kind !== 'never'}
        <input
          type="number"
          min="1"
          aria-label={limit.kind === 'depth' ? 'Depth' : 'Seconds'}
          value={limit.kind === 'depth' ? limit.value : limit.value / 1000}
          onchange={(event) => setLimitValue(engine, event.currentTarget)}
        />
      {/if}
      <select
        id="{id}-limit"
        bind:value={() => limit.kind, (kind) => void setLimit(engine, LIMITS[kind])}
      >
        <option value="never">Never</option>
        <option value="depth">At a depth</option>
        <option value="milliseconds">After some seconds</option>
      </select>
    </Field>
  {/if}

  {#each options as option (engine.id + option.name)}
    {const { name } = $derived(option)}
    {const field = $derived(`${id}-${name}`)}
    {const value = $derived(valueOf(engine, option))}
    {const isAutomatic = $derived(!(name in engine.options) && name in engine.automatic)}
    <Field
      id={field}
      label={COMMON[name]?.label ?? name}
      help={[COMMON[name]?.help, isAutomatic && 'Set automatically.'].filter(Boolean).join(' ')}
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
{/if}

{#if matches(query, 'install add engine download')}
  <button type="button" class="more" onclick={onmore}>Add or remove engines</button>
{/if}

<style>
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    align-items: center;
    padding-block: 4px 12px;
  }

  label {
    display: flex;
    gap: 6px;
    align-items: center;
  }

  input[type='number'] {
    width: 6rem;
    padding: 5px 8px;
    background: var(--raised);
    border: 1px solid var(--border);
    border-radius: 6px;
  }

  .more {
    margin-top: 16px;
  }
</style>
