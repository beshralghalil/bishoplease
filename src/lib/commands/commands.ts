import * as api from '../api';
import type { Desk, Page } from '../desk.svelte';
import { collection } from '../games/collection.svelte';
import { t } from '../language/language.svelte';
import { settings } from '../settings/settings.svelte';
import { isEditingKey, readKey, SHORTCUTS, type Command } from '../settings/shortcuts';
import { copyLink, saveAnimation, savePicture } from '../share/share';
import { notices } from '../ui/notices.svelte';

export type Commands = Record<Command, () => unknown>;

/** These make sense on every page. The rest need the board. */
const EVERYWHERE = new Set<Command>([
  'keySearch',
  'keyHome',
  'keyPlay',
  'keyAnalyse',
  'keyLearn',
  'keyTrain',
  'keyGames',
  'keyAccounts',
  'keyEngines',
  'keyDownloads',
  'keySettings',
  'keyNew',
  'keySetUp',
  'keyPrepare',
  'keySync',
]);
/** These still work during a bot game. */
const WHILE_PLAYING = new Set<Command>([
  'keyBack',
  'keyForward',
  'keyStart',
  'keyEnd',
  'keyFlip',
  'keyType',
  'keyCopy',
  'keyCopyPosition',
  'keyLink',
  'keyPicture',
  'keyAnimation',
  'keyExport',
]);
/** While learning an opening. */
const WHILE_LEARNING = new Set<Command>([
  'keyBack',
  'keyForward',
  'keyStart',
  'keyEnd',
  'keyFlip',
  'keyType',
]);
/** On the training page and while replaying mistakes. */
const WHILE_SOLVING = new Set<Command>(['keyFlip', 'keyType']);

const OTHER_KEYS: Record<string, Command> = { 'Ctrl+Y': 'keyRedo' };

export function commandsFor(desk: Desk): Commands {
  const { study, analysis, demo } = desk;
  const go = (page: Page) => () => desk.go(page);
  const step = (by: 1 | -1) => () => {
    if (desk.page === 'course') desk.course?.step(by);
    else if (demo.isOn) demo.step(by);
    else if (by > 0) study.forward();
    else study.back();
  };
  const copy = (text: string, action: () => Promise<unknown>) => () =>
    notices.attempt(async () => {
      if ((await action()) !== false) notices.tell(t(text));
    });
  return {
    keySearch: () => (desk.dialog = 'search'),
    keyHome: go('home'),
    keyPlay: () => desk.play(),
    keyAnalyse: () => desk.analyse(),
    keyLearn: go('learn'),
    keyTrain: () => desk.train(),
    keyGames: go('games'),
    keyAccounts: go('accounts'),
    keyEngines: go('engines'),
    keyDownloads: go('downloads'),
    keySettings: () => desk.openSettings(),
    keyNew: desk.openNew,
    keySetUp: desk.setUp,
    keyPrepare: () => desk.prepare(),
    keyUndo: () => study.undo(),
    keyRedo: () => study.redo(),
    keyBack: step(-1),
    keyForward: step(1),
    keyPrevious: () => study.toAlternative(-1),
    keyNext: () => study.toAlternative(1),
    keyStart: () => (desk.page === 'course' ? desk.course?.step(-Infinity) : study.toStart()),
    keyEnd: () => (desk.page === 'course' ? desk.course?.step(Infinity) : study.toEnd()),
    keyFlip: () => (desk.isFlipped = !desk.isFlipped),
    keyType: () => document.getElementById('typed-move')?.focus(),
    keyEngine: () => {
      settings.set('engineOn', !analysis.isRunning || !settings.values.engineOn);
      if (!analysis.isRunning) void analysis.start();
    },
    keyThreat: () => settings.set('threat', !settings.values.threat),
    keyWhy: () => desk.showWhy(),
    keyBest: () => desk.showBest(),
    keyMoment: () => desk.toNextMoment(),
    keyPromote: () => study.branch && study.promote(study.currentId),
    keyDelete: () => study.currentId && study.delete(study.currentId),
    keyMoves: () => desk.show('moves'),
    keyReport: () => desk.show('report'),
    keyOpenings: () => desk.show('openings'),
    keyView: () => settings.set('view', settings.values.view === 'pro' ? 'simple' : 'pro'),
    keyCopy: copy('Copied the game.', api.copyPgn),
    keyCopyPosition: copy('Copied the position.', () => api.copyText(study.current?.fen ?? '')),
    keyLink: copy('Copied the link.', () => copyLink(desk)),
    keyPicture: copy('Saved the picture.', () => savePicture(desk)),
    keyAnimation: copy('Saved the animation.', () => saveAnimation(desk)),
    keyExport: copy('Saved a copy.', api.exportPgn),
    keySync: () => collection.sync(),
  };
}

export function isAvailable(command: Command, { page, game, replay }: Desk): boolean {
  if (command === 'keyNew' || command === 'keySetUp') return !game.isPlaying;
  if (EVERYWHERE.has(command)) return true;
  if (page === 'train') return WHILE_SOLVING.has(command);
  if (page === 'course') return WHILE_LEARNING.has(command);
  if (page !== 'board') return false;
  if (replay.isOn) return WHILE_SOLVING.has(command);
  return !game.isOpen || WHILE_PLAYING.has(command);
}

export function runKeys(event: KeyboardEvent, desk: Desk, commands: Commands) {
  if (desk.dialog || event.defaultPrevented) return;
  const keys = readKey(event);
  if (!keys) return;
  if (keys === 'Escape' && desk.demo.isOn) return desk.demo.stop();
  if (isTyping(event) && isEditingKey(keys)) return;
  const command =
    SHORTCUTS.find(({ key }) => settings.values[key] === keys)?.key ?? OTHER_KEYS[keys];
  if (!command || !isAvailable(command, desk)) return;
  event.preventDefault();
  void commands[command]();
}

function isTyping({ target, key }: KeyboardEvent): boolean {
  if (!(target instanceof HTMLElement)) return false;
  if (!target.matches('input:not([type=checkbox]), textarea, select')) return false;
  // An empty move box has no use for these keys, so they still step through the game.
  const isEmptyMoveBox =
    target instanceof HTMLInputElement && target.id === 'typed-move' && !target.value;
  return !(isEmptyMoveBox && /^(Arrow|Home|End)/.test(key));
}
