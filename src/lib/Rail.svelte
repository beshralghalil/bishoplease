<script lang="ts">
  import logo from '../assets/logo.svg';
  import { getDesk } from './desk.svelte';
  import { t } from './language/language.svelte';
  import { link } from './link/link.svelte';
  import { settings } from './settings/settings.svelte';
  import { showKey, type Command } from './settings/shortcuts';
  import { small } from './ui/device';
  import { tasks, type Task } from './ui/tasks.svelte';
  import Icon, { type IconName } from './ui/Icon.svelte';

  const desk = getDesk();

  interface Place {
    icon: IconName;
    label: string;
    command?: Command;
    isHere: boolean;
    /** Shown as a small bar. */
    task?: Task;
    go: () => void;
  }

  const { game } = desk;
  const places = $derived<Place[]>([
    {
      icon: 'home',
      label: t('Home'),
      command: 'keyHome',
      // On a phone, the way to these starts there.
      isHere:
        desk.page === 'home' ||
        (small.current && ['accounts', 'engines', 'downloads'].includes(desk.page)),
      task: small.current ? tasks.downloads[0] : undefined,
      go: () => desk.go('home'),
    },
    {
      icon: 'play',
      label: t('Play'),
      command: 'keyPlay',
      isHere: desk.page === 'board' && game.isOpen,
      go: () => desk.play(),
    },
    {
      icon: 'map',
      label: t('Analyse'),
      command: 'keyAnalyse',
      isHere: desk.page === 'board' && !game.isOpen,
      go: () => desk.analyse(),
    },
    {
      icon: 'learn',
      label: t('Learn'),
      command: 'keyLearn',
      isHere: ['learn', 'course', 'train'].includes(desk.page),
      go: () => desk.go('learn'),
    },
    {
      icon: 'open',
      label: t('Games'),
      command: 'keyGames',
      isHere: desk.page === 'games',
      go: () => desk.go('games'),
    },
  ]);
  /** A phone has them on its home page. */
  const others = $derived<Place[]>([
    {
      icon: 'clock',
      label: t('Clock'),
      command: 'keyClock',
      isHere: desk.page === 'clock',
      go: () => desk.go('clock'),
    },
    {
      icon: 'person',
      label: t('Accounts'),
      command: 'keyAccounts',
      isHere: desk.page === 'accounts',
      go: () => desk.go('accounts'),
    },
    {
      icon: 'engine',
      label: t('Engines'),
      command: 'keyEngines',
      isHere: desk.page === 'engines',
      go: () => desk.go('engines'),
    },
    {
      icon: 'download',
      label: t('Downloads'),
      command: 'keyDownloads',
      isHere: desk.page === 'downloads',
      task: tasks.downloads[0],
      go: () => desk.go('downloads'),
    },
  ]);
  const tools = $derived<Place[]>([
    ...(link.state?.isListening
      ? [
          {
            icon: 'phone' as const,
            label: t('Phone on'),
            isHere: false,
            go: () => desk.openSettings('Phone'),
          },
        ]
      : []),
    {
      icon: 'search',
      label: t('Search'),
      command: 'keySearch',
      isHere: false,
      go: () => (desk.dialog = 'search'),
    },
    {
      icon: 'settings',
      label: t('Settings'),
      command: 'keySettings',
      isHere: false,
      go: () => desk.openSettings(),
    },
  ]);
</script>

{#snippet item({ icon, label, command, isHere, task, go }: Place)}
  <button
    type="button"
    class="quiet"
    aria-current={isHere ? 'page' : undefined}
    title={command && showKey(settings.values[command])}
    onclick={go}
  >
    <Icon name={icon} />{label}
    {#if task}<progress value={task.done} aria-label={task.title}></progress>{/if}
  </button>
{/snippet}

<nav aria-label={t('Main')}>
  <img src={logo} alt={t('Bishop, Please')} width="40" height="40" />
  {#each places as place (place.label)}{@render item(place)}{/each}
  {#if !small.current}
    {#each others as place (place.label)}{@render item(place)}{/each}
    <div class="last">
      {#each tools as tool (tool.label)}{@render item(tool)}{/each}
    </div>
  {/if}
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
    width: var(--rail);
    padding: 12px 6px;
    overflow-y: auto;
    background: var(--surface);
    border-inline-end: 1px solid var(--border);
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

  @media (max-height: 780px) {
    nav {
      padding-block: 8px;
    }

    button {
      min-height: 0;
      padding-block: 4px;
    }
  }

  @media (max-width: 720px) {
    nav {
      flex-direction: row;
      order: 1;
      width: auto;
      padding: 4px 4px calc(4px + env(safe-area-inset-bottom));
      border-top: 1px solid var(--border);
      border-inline-end: 0;
    }

    nav > button {
      flex: 1 1 0;
      min-width: 0;
      min-height: 52px;
    }

    img {
      display: none;
    }
  }
</style>
