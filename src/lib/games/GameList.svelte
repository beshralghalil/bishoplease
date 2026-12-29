<script lang="ts">
  import { t } from '../language/language.svelte';
  import type { Snippet } from 'svelte';
  import type { FoundGame } from '../api';
  import { nameSpeed } from '../accounts/rules';
  import { outcomeOf, showDay, titleOf } from './found';

  interface Props {
    games: FoundGame[];
    onopen: (game: FoundGame) => void;
    /** Buttons at the end of a row. */
    actions?: Snippet<[FoundGame]>;
  }

  let { games, onopen, actions }: Props = $props();
</script>

<ul>
  {#each games as game (game.id)}
    {const outcome = $derived(outcomeOf(game.result, game.you))}
    <li>
      <button type="button" onclick={() => onopen(game)}>
        <span class={['outcome', outcome.toLowerCase()]}>{t(outcome)}</span>
        <span class="about">
          <span class="title" dir="auto">{titleOf(game)}</span>
          <span class="muted" dir="auto">
            {[game.opening, game.event, game.speed && nameSpeed(game.speed).toLowerCase()]
              .filter(Boolean)
              .slice(0, 2)
              .join(', ')}
          </span>
        </span>
        {#if game.accuracy !== null}
          <span class="accuracy numbers" title={t('Your accuracy')}>
            {Math.round(game.accuracy)}% <span class="visually-hidden">{t('accuracy')}</span>
          </span>
        {/if}
        <span class="muted day">{showDay(game.played)}</span>
      </button>
      {@render actions?.(game)}
    </li>
  {/each}
</ul>

<style>
  li {
    display: flex;
    gap: 8px;
    align-items: center;
    border-bottom: 1px solid var(--border);
  }

  li > button:first-child {
    /* Holds the hidden text. */
    position: relative;
    display: flex;
    flex: 1;
    gap: 12px;
    align-items: center;
    min-width: 0;
    padding: 8px 10px;
    text-align: start;
    background: none;
    border-color: transparent;
  }

  li > button:first-child:hover {
    background: var(--accent-soft);
  }

  .outcome {
    flex: none;
    width: 3.25rem;
    font-weight: 650;
  }

  .won {
    color: var(--accent);
  }

  .lost {
    color: var(--danger);
  }

  .about {
    display: grid;
    flex: 1;
    min-width: 0;
  }

  .about > span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .muted {
    font-size: 0.875rem;
  }

  .accuracy {
    flex: none;
    padding: 1px 8px;
    font-size: 0.875rem;
    font-weight: 650;
    background: var(--accent-soft);
    border-radius: 999px;
  }

  .day {
    flex: none;
  }

  /* On a phone the names matter more than the day. */
  @media (max-width: 720px) {
    li > button:first-child {
      gap: 8px;
      padding-inline: 4px;
    }

    .outcome {
      width: 2.75rem;
    }

    li:has(> :global(button + button)) .day {
      display: none;
    }
  }
</style>
