<script lang="ts">
  import type { Rules, Source, Speed } from '../api';
  import { collection } from '../games/collection.svelte';
  import Field from '../settings/Field.svelte';
  import { settings } from '../settings/settings.svelte';
  import { SPEEDS } from './rules';

  let { account, ondone }: { account: Source; ondone: () => void } = $props();

  const id = $props.id();
  const today = new Date().toLocaleDateString('sv');
  // Only the start: the form belongs to the person until it is saved.
  // svelte-ignore state_referenced_locally
  const { keep, speeds, ratedOnly, every, skipReviews } = account.rules;

  let kind = $state(keep?.kind ?? 'general');
  let count = $state<number | null>(keep?.kind === 'newest' ? keep.value : 300);
  let day = $state(keep?.kind === 'since' ? keep.value : `${today.slice(0, 4)}-01-01`);
  // No speed chosen means all of them.
  let chosen = $state<Speed[]>(speeds.length ? speeds : (Object.keys(SPEEDS) as Speed[]));
  let isRatedOnly = $state(ratedOnly);
  let often = $state<'general' | NonNullable<Rules['every']>>(every ?? 'general');
  let isReviewed = $state(!skipReviews);
  let isBusy = $state(false);

  const rules = $derived<Rules>({
    keep:
      kind === 'newest'
        ? { kind, value: count ?? 0 }
        : kind === 'since'
          ? { kind, value: day }
          : kind === 'all'
            ? { kind }
            : null,
    speeds: chosen.length === Object.keys(SPEEDS).length ? [] : chosen,
    ratedOnly: isRatedOnly,
    every: often === 'general' ? null : often,
    skipReviews: !isReviewed,
  });

  async function save(event: SubmitEvent) {
    event.preventDefault();
    isBusy = true;
    if (await collection.setRules(account.id, rules)) ondone();
    isBusy = false;
  }

  const focus = (select: HTMLSelectElement) => select.focus();
</script>

<form aria-label="Rules for {account.name}" onsubmit={save}>
  <Field id="{id}-keep" label="Games to keep">
    <select id="{id}-keep" bind:value={kind} {@attach focus}>
      <option value="general">
        {settings.values.syncFirst.toLocaleString()} to start, then all new ones
      </option>
      <option value="newest">Only the newest</option>
      <option value="since">Since a day</option>
      <option value="all">All games</option>
    </select>
  </Field>
  {#if kind === 'newest'}
    <Field id="{id}-count" label="How many">
      <input
        id="{id}-count"
        type="number"
        min="1"
        max="1000000"
        step="1"
        required
        bind:value={count}
      />
    </Field>
  {:else if kind === 'since'}
    <Field id="{id}-day" label="First day">
      <input id="{id}-day" type="date" max={today} required bind:value={day} />
    </Field>
  {/if}
  <fieldset>
    <legend>Speeds</legend>
    {#each Object.entries(SPEEDS) as [speed, name] (speed)}
      <label><input type="checkbox" value={speed} bind:group={chosen} />{name}</label>
    {/each}
  </fieldset>
  <Field id="{id}-rated" label="Only rated games">
    <input id="{id}-rated" type="checkbox" role="switch" bind:checked={isRatedOnly} />
  </Field>
  <Field id="{id}-often" label="Get new games">
    <select id="{id}-often" bind:value={often}>
      <option value="general">As in the settings</option>
      <option value="never">Only when I ask</option>
      <option value="start">When the app opens</option>
      <option value="10">Every 10 minutes</option>
      <option value="60">Every hour</option>
    </select>
  </Field>
  <Field id="{id}-review" label="Review its games in the background">
    <input id="{id}-review" type="checkbox" role="switch" bind:checked={isReviewed} />
  </Field>
  <p class="muted">Other games are hidden, not deleted. They come back when you change this.</p>
  <div class="actions">
    <button type="submit" class="primary" disabled={isBusy || !chosen.length}>Save</button>
    <button type="button" onclick={ondone}>Cancel</button>
  </div>
</form>

<style>
  form {
    padding-block: 4px 8px;
  }

  fieldset {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 14px;
    margin: 0;
    padding: 8px 0 10px;
    border: 0;
    border-block: 1px solid var(--border);
  }

  legend {
    float: left;
    width: 100%;
  }

  fieldset label {
    display: flex;
    gap: 6px;
    align-items: center;
  }

  input[type='number'] {
    width: 7rem;
  }

  p {
    padding-block: 6px 10px;
    font-size: 0.8125rem;
  }

  .actions {
    display: flex;
    gap: 8px;
  }
</style>
