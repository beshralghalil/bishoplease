<script lang="ts">
  import AddPerson from '../accounts/AddPerson.svelte';
  import * as api from '../api';
  import type { Color, Habit } from '../api';
  import { getDesk } from '../desk.svelte';
  import { collection } from '../games/collection.svelte';
  import { showFrom } from '../moves/notation';
  import { settings } from '../settings/settings.svelte';
  import { Lookup } from '../ui/lookup.svelte';
  import ShareBar from '../ui/ShareBar.svelte';
  import TaskBar from '../ui/TaskBar.svelte';

  const desk = getDesk();
  const SIDES = ['white', 'black'] as const;

  let isAdding = $state(false);
  /** Yours. The opponent has the other one. */
  let side = $state<Color>('white');
  const rivals = $derived(collection.people.filter(({ active }) => !active));
  const rival = $derived(rivals.find(({ id }) => id === desk.rival) ?? rivals.at(-1));

  const found = new Lookup(
    () => {
      void collection.version;
      return rival && { person: rival.id, side };
    },
    ({ person, side }) => api.prepare(person, side === 'white' ? 'black' : 'white'),
  );

  const count = ({ won, drawn, lost }: Habit) => won + drawn + lost;

  function added() {
    isAdding = false;
    desk.rival = undefined;
  }
</script>

{#snippet list(title: string, habits: Habit[], empty: string)}
  <section class="panel">
    <h2>{title}</h2>
    <ul>
      {#each habits as habit (habit.uci.join(' '))}
        <li>
          <button
            type="button"
            class="line"
            onclick={() => desk.follow(rival!.id, side, habit.uci)}
          >
            {const moves = $derived(
              showFrom(habit.moves, 0, settings.values.notation === 'symbols'),
            )}
            <b>{habit.opening ?? moves}</b>
            {#if habit.opening}<span class="muted">{moves}</span>{/if}
          </button>
          <button
            type="button"
            class="link numbers"
            onclick={() => desk.findGames({ scope: { person: rival!.id }, fen: habit.fen })}
          >
            {count(habit)} games
          </button>
          <ShareBar
            parts={[habit.won, habit.drawn, habit.lost]}
            labels={['They won', 'Draw', 'They lost']}
          />
        </li>
      {:else}
        <li class="muted">{empty}</li>
      {/each}
    </ul>
  </section>
{/snippet}

<main class="page">
  <h1>Prepare against an opponent</h1>
  {#if !collection.person}
    <p>Link your own account first.</p>
    <AddPerson />
  {:else if isAdding || !rival}
    <section class="panel add" aria-label="Add an opponent">
      <AddPerson isRival ondone={added} />
    </section>
  {:else}
    <div class="choices">
      <select aria-label="Opponent" bind:value={() => rival.id, (id: number) => (desk.rival = id)}>
        {#each rivals as { id, name } (id)}<option value={id}>{name}</option>{/each}
      </select>
      <button type="button" onclick={() => (isAdding = true)}>Add an opponent</button>
      <div class="sides" role="group" aria-label="Your side">
        {#each SIDES as option (option)}
          <button type="button" aria-pressed={side === option} onclick={() => (side = option)}>
            You play {option === 'white' ? 'White' : 'Black'}
          </button>
        {/each}
      </div>
    </div>
    {#if collection.syncing}<TaskBar task={collection.syncing} isTitled />{/if}
    {#if found.problem}
      <p role="alert">{found.problem}</p>
    {:else if found.answer}
      {const { games, weak, usual } = $derived(found.answer)}
      <p class="muted numbers">
        From {rival.name}’s last {games.toLocaleString()} games as {side === 'white'
          ? 'Black'
          : 'White'}: won, drawn, lost
      </p>
      <div class="lists">
        {@render list('Where they struggle', weak, 'Nothing stands out.')}
        {@render list('What they usually play', usual, 'Too few games.')}
      </div>
    {/if}
  {/if}
</main>

<style>
  .add {
    justify-self: start;
    align-self: start;
    width: min(100%, 26rem);
    padding: 16px;
  }

  .choices,
  .sides {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  .sides {
    margin-left: auto;
  }

  .sides button[aria-pressed='true'] {
    color: var(--accent);
    background: var(--accent-soft);
    border-color: var(--accent);
  }

  .lists {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 420px), 1fr));
    gap: 20px;
    align-items: start;
  }

  .lists section {
    padding: 14px 16px;
  }

  li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    gap: 4px 12px;
    align-items: start;
    padding: 10px 0;
    border-top: 1px solid var(--border);
  }

  li:first-child {
    border-top: 0;
  }

  li > :global(.bar) {
    grid-column: 1 / -1;
  }

  .line {
    display: grid;
    padding: 0;
    text-align: left;
    background: none;
    border: 0;
  }

  .line:hover b {
    color: var(--accent);
  }

  @media (max-width: 720px) {
    .sides {
      width: 100%;
      margin: 0;
    }

    .sides button {
      flex: 1;
      min-height: 44px;
    }
  }
</style>
