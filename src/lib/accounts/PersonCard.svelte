<script lang="ts">
  import * as api from '../api';
  import type { Person } from '../api';
  import { collection, SITES } from '../games/collection.svelte';
  import { getDesk } from '../desk.svelte';
  import { t } from '../language/language.svelte';
  import IconButton from '../ui/IconButton.svelte';
  import TaskBar from '../ui/TaskBar.svelte';
  import AccountRules from './AccountRules.svelte';
  import LinkAccount from './LinkAccount.svelte';
  import { describeRules, nameSpeed } from './rules';

  let { person }: { person: Person } = $props();

  const desk = getDesk();

  let isRenaming = $state(false);
  let isLinking = $state(false);
  /** The account whose rules are open. */
  let ruling = $state<number>();
  /** What waits for a second click: an account, or 0 for the person. */
  let removing = $state<number>();
  const accounts = $derived(collection.accountsOf(person));

  function rename(event: SubmitEvent) {
    event.preventDefault();
    const name = String(new FormData(event.currentTarget as HTMLFormElement).get('name'));
    isRenaming = false;
    if (name.trim() !== person.name) {
      void collection.change(() => api.renamePerson(person.id, name));
    }
  }

  const select = (input: HTMLInputElement) => input.select();
</script>

<article class={['panel', { active: person.active }]} aria-label={person.name}>
  <header>
    {#if isRenaming}
      <form onsubmit={rename}>
        <input
          type="text"
          name="name"
          aria-label={t('Name')}
          maxlength="60"
          required
          value={person.name}
          onkeydown={(event) => event.key === 'Escape' && (isRenaming = false)}
          {@attach select}
        />
        <button type="submit" class="primary">{t('Save')}</button>
      </form>
    {:else}
      <h2>{person.name}</h2>
      <IconButton
        icon="edit"
        label={t('Rename {name}', { name: person.name })}
        onclick={() => ((isRenaming = true), (removing = undefined))}
      />
      {#if removing === 0}
        <button
          type="button"
          class="danger"
          onclick={() => collection.change(() => api.removePerson(person.id))}
        >
          {t('Remove with all games')}
        </button>
      {:else}
        <IconButton
          icon="trash"
          label={t('Remove {name} and their games', { name: person.name })}
          onclick={() => (removing = 0)}
        />
      {/if}
    {/if}
  </header>

  <ul>
    {#each accounts as account (account.id)}
      {const { id, name, kind, games, hidden, ratings, rules } = $derived(account)}
      {const wishes = $derived(describeRules(rules))}
      <li>
        <div class="account">
          <b>{name}</b>
          <span class="muted">{kind === 'database' ? '' : SITES[kind]}</span>
          {#if games || !collection.syncing}
            <button
              type="button"
              class="link numbers"
              onclick={() => desk.findGames({ scope: 'all', source: id })}
            >
              {t('{n} games', { n: games })}
            </button>
          {/if}
          <IconButton
            icon="settings"
            label={t('What to keep from {name}', { name })}
            aria-expanded={ruling === id}
            onclick={() => (ruling = ruling === id ? undefined : id)}
          />
          {#if removing === id}
            <button type="button" class="danger" onclick={() => collection.remove(id)}>
              {t('Unlink')}
            </button>
          {:else}
            <IconButton
              icon="close"
              label={t('Unlink {name} and remove its games', { name })}
              onclick={() => (removing = id)}
            />
          {/if}
        </div>
        {#if collection.syncing && collection.reading === id}
          <TaskBar task={collection.syncing} />
        {:else if collection.syncing && !games}
          <p class="muted">{t('Waiting for its turn…')}</p>
        {/if}
        {#if ruling === id}
          <AccountRules {account} ondone={() => (ruling = undefined)} />
        {:else if wishes}
          <p class="muted">
            {wishes}{#if hidden}{wishes ? '. ' : ''}{t('{n} others hidden', { n: hidden })}{/if}
          </p>
        {/if}
        {#if ratings.length}
          <dl class="numbers">
            {#each ratings as { speed, rating } (speed)}
              <div>
                <dt>{nameSpeed(speed)}</dt>
                <dd>{rating}</dd>
              </div>
            {/each}
          </dl>
        {/if}
      </li>
    {:else}
      <li class="muted">{t('No account linked.')}</li>
    {/each}
  </ul>

  {#if isLinking}
    <LinkAccount person={person.id} ondone={() => (isLinking = false)} />
  {:else}
    <footer>
      <button type="button" class="link" onclick={() => (isLinking = true)}>
        {t('Link an account')}
      </button>
      {#if person.active}
        <span class="used">{t('In use')}</span>
      {:else}
        <button type="button" onclick={() => desk.prepare(person.id)}>{t('Prepare')}</button>
        <button type="button" onclick={() => collection.change(() => api.usePerson(person.id))}>
          {t('Switch to {name}', { name: person.name })}
        </button>
      {/if}
    </footer>
  {/if}
</article>

<style>
  article {
    display: grid;
    gap: 10px;
    padding: 12px 16px 14px;
    border-inline-start-width: 5px;
  }

  .active {
    border-inline-start-color: var(--accent);
  }

  header,
  header form,
  .account,
  footer {
    display: flex;
    gap: 8px;
    align-items: center;
  }

  h2 {
    flex: 1;
    min-width: 0;
    overflow-wrap: anywhere;
    font-size: 1.125rem;
  }

  header form,
  header input {
    flex: 1;
    min-width: 0;
  }

  li {
    padding-block: 6px;
    border-top: 1px solid var(--border);
  }

  .account b + .muted {
    margin-inline-end: auto;
  }

  dl {
    display: flex;
    flex-wrap: wrap;
    gap: 2px 18px;
    margin: 0;
  }

  dl div {
    display: flex;
    gap: 6px;
  }

  dt {
    color: var(--muted);
  }

  dt::first-letter {
    text-transform: uppercase;
  }

  dd {
    margin: 0;
    font-weight: 650;
  }

  footer {
    flex-wrap: wrap;
    min-height: 34px;
  }

  footer .link {
    margin-inline-end: auto;
  }

  .used {
    font-weight: 650;
    color: var(--accent);
  }

  .danger {
    padding: 3px 10px;
    color: var(--danger);
  }
</style>
