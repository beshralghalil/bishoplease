<script lang="ts">
  import logo from '../assets/logo.svg';
  import { getDesk } from './desk.svelte';
  import { settings } from './settings/settings.svelte';
  import { showKey, type Command } from './settings/shortcuts';
  import { tasks, type Task } from './ui/tasks.svelte';
  import Icon, { type IconName } from './ui/Icon.svelte';

  const desk = getDesk();

  interface Place {
    icon: IconName;
    label: string;
    command: Command;
    isHere: boolean;
    /** Shown as a small bar. */
    task?: Task;
    go: () => void;
  }

  const { game } = desk;
  const places = $derived<Place[]>([
    {
      icon: 'home',
      label: 'Home',
      command: 'keyHome',
      isHere: desk.page === 'home',
      go: () => desk.go('home'),
    },
    {
      icon: 'play',
      label: 'Play',
      command: 'keyPlay',
      isHere: desk.page === 'board' && game.isOpen,
      go: () => desk.play(),
    },
    {
      icon: 'map',
      label: 'Analyse',
      command: 'keyAnalyse',
      isHere: desk.page === 'board' && !game.isOpen,
      go: () => desk.analyse(),
    },
    {
      icon: 'learn',
      label: 'Learn',
      command: 'keyLearn',
      isHere: ['learn', 'course', 'train'].includes(desk.page),
      go: () => desk.go('learn'),
    },
    {
      icon: 'open',
      label: 'Games',
      command: 'keyGames',
      isHere: desk.page === 'games',
      go: () => desk.go('games'),
    },
    {
      icon: 'person',
      label: 'Accounts',
      command: 'keyAccounts',
      isHere: desk.page === 'accounts',
      go: () => desk.go('accounts'),
    },
    {
      icon: 'download',
      label: 'Downloads',
      command: 'keyDownloads',
      isHere: desk.page === 'downloads',
      task: tasks.downloads[0],
      go: () => desk.go('downloads'),
    },
  ]);
</script>

{#snippet item({ icon, label, command, isHere, task, go }: Place)}
  <button
    type="button"
    class="quiet"
    aria-current={isHere ? 'page' : undefined}
    title={showKey(settings.values[command])}
    onclick={go}
  >
    <Icon name={icon} />{label}
    {#if task}<progress value={task.done} aria-label={task.title}></progress>{/if}
  </button>
{/snippet}

<nav aria-label="Main">
  <img src={logo} alt="Bishop, Please" width="40" height="40" />
  {#each places as place (place.label)}{@render item(place)}{/each}
  <div class="last">
    {@render item({
      icon: 'search',
      label: 'Search',
      command: 'keySearch',
      isHere: false,
      go: () => (desk.dialog = 'search'),
    })}
    {@render item({
      icon: 'settings',
      label: 'Settings',
      command: 'keySettings',
      isHere: false,
      go: () => desk.openSettings(),
    })}
  </div>
</nav>

<style>
  nav,
  .last {
    display: flex;
    flex-direction: column;
    gap: 4px;
    align-items: stretch;
  }

  nav {
    flex: none;
    width: 82px;
    padding: 12px 6px;
    overflow-y: auto;
    background: var(--surface);
    border-right: 1px solid var(--border);
  }

  img {
    margin: 0 auto 10px;
  }

  .last {
    margin-top: auto;
  }

  button {
    display: flex;
    flex-direction: column;
    gap: 2px;
    align-items: center;
    padding: 8px 2px;
    font-size: 0.78rem;
    color: var(--muted);
  }

  progress {
    width: 80%;
    height: 4px;
  }

  button :global(svg) {
    width: 22px;
    height: 22px;
  }

  [aria-current] {
    font-weight: 650;
    color: var(--accent);
    background: var(--accent-soft);
  }

  @media (max-width: 720px) {
    nav {
      flex-direction: row;
      order: 1;
      width: auto;
      padding: 4px;
      border-top: 1px solid var(--border);
      border-right: 0;
    }

    nav > button {
      flex: 1;
    }

    img {
      display: none;
    }

    .last {
      flex-direction: row;
      margin: 0;
    }
  }
</style>
