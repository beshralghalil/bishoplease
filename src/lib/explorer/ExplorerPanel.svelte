<script lang="ts">
  import * as api from '../api';
  import type { Color, ExplorerMove, MoveNode, Scope } from '../api';
  import { getDesk } from '../desk.svelte';
  import { collection } from '../games/collection.svelte';
  import { lineThrough } from '../map/lines';
  import { moveNumber, readPieces, turnOf } from '../moves/notation';
  import San from '../moves/San.svelte';
  import { settings } from '../settings/settings.svelte';
  import { Lookup } from '../ui/lookup.svelte';
  import ShareBar from '../ui/ShareBar.svelte';
  import Endgames from './Endgames.svelte';

  let { node }: { node: MoveNode } = $props();

  const desk = getDesk();
  const { study } = desk;
  /** Stepping quickly through a game should not ask about every position. */
  const PAUSE = 120;

  /** Somebody else here, such as an opponent. */
  const others = $derived(collection.people.filter(({ active }) => !active));
  const other = $derived(others.find(({ id }) => id === desk.explored));
  const scope = $derived<Scope>(other ? { person: other.id } : settings.values.explorerScope);
  /** Counting can take a while, so going back and forth counts nothing twice. */
  const known = $derived.by(() => {
    void collection.version;
    return new Map<string, ExplorerMove[]>();
  });
  const found = new Lookup(
    () => (collection.sources.length ? { fen: node.fen, scope, known } : undefined),
    async ({ fen, scope, known }) => {
      const key = `${JSON.stringify(scope)} ${fen}`;
      const moves = known.get(key) ?? (await api.explore(fen, scope));
      known.set(key, moves);
      return moves;
    },
    PAUSE,
  );
  /** Text, so notes and side lines do not ask again. */
  const mainLine = $derived(
    lineThrough(study.nodes, 0)
      .map(({ uci }) => uci)
      .join(' '),
  );
  const novelty = new Lookup(
    () =>
      collection.sources.length && mainLine && !desk.repertoire
        ? JSON.stringify([study.name, mainLine, scope, collection.version])
        : undefined,
    () => api.firstNewMove(scope),
    PAUSE,
  );
  const newMove = $derived(study.nodes.get(novelty.answer?.node ?? -1));

  const isEndgame = $derived(settings.values.tablebase && readPieces(node.fen).length <= 7);
  async function makeRepertoire(side: Color) {
    await study.edit([{ kind: 'header', name: 'Repertoire', value: side }], false);
    desk.show('repertoire');
  }

  const count = ({ white, draws, black }: ExplorerMove) => white + draws + black;
</script>

<section aria-label="Openings">
  {#if isEndgame}<Endgames fen={node.fen} onplay={(san) => study.type(san)} />{/if}

  {#if !collection.sources.length}
    <p>See what people play here, and how it went. It needs games to count.</p>
    <div>
      <button type="button" class="primary" onclick={() => desk.download('databases')}>
        Add a database
      </button>
      <button type="button" onclick={() => desk.go('games')}>Link an account</button>
    </div>
  {:else}
    <label>
      Games from
      <select
        value={other ? String(other.id) : settings.values.explorerScope}
        onchange={({ currentTarget: { value } }) => {
          desk.explored = Number(value) || undefined;
          if (!desk.explored) settings.set('explorerScope', value as 'all');
        }}
      >
        <option value="all">Everywhere</option>
        <option value="accounts">My accounts</option>
        <option value="databases">Databases</option>
        {#each others as { id, name } (id)}<option value={String(id)}>{name}</option>{/each}
      </select>
    </label>
    {#if newMove && novelty.answer}
      {const { number, color } = $derived(moveNumber(newMove.fen))}
      <button type="button" class="new" onclick={() => study.select(newMove.id)}>
        <span>First new move</span>
        <b>{number}{color === 'white' ? '.' : '…'} <San san={newMove.san} {color} /></b>
        <span class="muted numbers">
          {novelty.answer.games.toLocaleString()}
          {novelty.answer.games === 1 ? 'game' : 'games'} before
        </span>
      </button>
    {/if}
    {#if found.problem}
      <p role="alert">{found.problem}</p>
    {:else if found.answer?.length}
      <ul>
        {#each found.answer as move (move.san)}
          <li>
            <button type="button" onclick={() => study.type(move.san)}>
              <b><San san={move.san} color={turnOf(node.fen)} /></b>
              <span class="numbers count">{count(move).toLocaleString()}</span>
              <ShareBar
                parts={[move.white, move.draws, move.black]}
                labels={['White wins', 'Draw', 'Black wins']}
              />
            </button>
          </li>
        {/each}
      </ul>
      <button type="button" onclick={() => desk.findGames({ scope, fen: node.fen })}>
        Show these games
      </button>
    {:else if found.answer}
      <p class="muted">No game reached this position.</p>
    {/if}
  {/if}

  {#if !desk.repertoire && study.nodes.size > 1}
    <div>
      Use these moves as a repertoire for
      {#each ['white', 'black'] as const as side (side)}
        <button type="button" onclick={() => makeRepertoire(side)}>
          {side === 'white' ? 'White' : 'Black'}
        </button>
      {/each}
    </div>
  {/if}
</section>

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 14px 16px 16px;
  }

  div,
  label {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    align-items: center;
  }

  li button {
    display: grid;
    grid-template-columns: 4rem 4rem 1fr;
    gap: 8px;
    align-items: center;
    width: 100%;
    padding: 4px 6px;
    text-align: left;
    background: none;
    border-color: transparent;
  }

  li button:hover {
    background: var(--accent-soft);
  }

  .new {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 10px;
    align-items: baseline;
    text-align: left;
  }

  .count {
    text-align: right;
  }
</style>
