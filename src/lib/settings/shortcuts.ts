import { isolate, t } from '../language/language.svelte';
const shortcut = <const K extends string>(key: K, label: string, value: string) =>
  ({ key, area: 'Shortcuts', label, kind: 'shortcut', value }) as const;

/** Every command. The ones without a key are still in the search box. */
export const SHORTCUTS = [
  shortcut('keySearch', 'Search for anything', 'Ctrl+K'),
  shortcut('keyHome', 'Home', 'Ctrl+1'),
  shortcut('keyPlay', 'Play', 'Ctrl+2'),
  shortcut('keyAnalyse', 'Analyse', 'Ctrl+3'),
  shortcut('keyClock', 'Chess clock', ''),
  shortcut('keyLearn', 'Learn', 'Ctrl+4'),
  shortcut('keyTrain', 'Start the daily training', 'Ctrl+T'),
  shortcut('keyGames', 'Games', 'Ctrl+O'),
  shortcut('keyAccounts', 'Accounts', 'Ctrl+5'),
  shortcut('keyDownloads', 'Downloads', 'Ctrl+6'),
  shortcut('keyEngines', 'Engines', 'Ctrl+7'),
  shortcut('keySettings', 'Settings', 'Ctrl+,'),
  shortcut('keyNew', 'New analysis', 'Ctrl+N'),
  shortcut('keyPrepare', 'Prepare against an opponent', ''),
  shortcut('keySetUp', 'Set up a position', ''),
  shortcut('keyRead', 'Read a position from a picture', ''),
  shortcut('keyUndo', 'Undo', 'Ctrl+Z'),
  shortcut('keyRedo', 'Redo', 'Ctrl+Shift+Z'),
  shortcut('keyBack', 'Back', 'ArrowLeft'),
  shortcut('keyForward', 'Forward', 'ArrowRight'),
  shortcut('keyPrevious', 'Previous alternative', 'ArrowUp'),
  shortcut('keyNext', 'Next alternative', 'ArrowDown'),
  shortcut('keyStart', 'Go to the start', 'Home'),
  shortcut('keyEnd', 'Go to the end', 'End'),
  shortcut('keyFlip', 'Turn the board', 'F'),
  shortcut('keyType', 'Type a move', 'M'),
  shortcut('keyEngine', 'Turn the engine on or off', 'E'),
  shortcut('keyThreat', 'Show the threat', 'T'),
  shortcut('keyWhy', 'Show why the move fails', 'W'),
  shortcut('keyBest', 'Show the best line', 'B'),
  shortcut('keyMoment', 'Go to the next key move', 'N'),
  shortcut('keyPromote', 'Make this the main line', 'P'),
  shortcut('keyDelete', 'Delete from this move on', 'Delete'),
  shortcut('keyMoves', 'Show the moves', '1'),
  shortcut('keyReport', 'Show the review', '2'),
  shortcut('keyOpenings', 'Show the openings', '3'),
  shortcut('keyView', 'Switch between Simple and Pro', 'V'),
  shortcut('keyCopy', 'Copy the game', 'Ctrl+Shift+C'),
  shortcut('keyCopyPosition', 'Copy the position', ''),
  shortcut('keyLink', 'Copy a link to Lichess', ''),
  shortcut('keyPicture', 'Save a picture of the position', ''),
  shortcut('keyAnimation', 'Save an animation of the game', ''),
  shortcut('keyExport', 'Save as a PGN file', 'Ctrl+S'),
  shortcut('keySync', 'Get new games', ''),
] as const;

export type Command = (typeof SHORTCUTS)[number]['key'];

type Press = Pick<KeyboardEvent, 'key' | 'ctrlKey' | 'metaKey' | 'altKey' | 'shiftKey'>;

/** `Ctrl+Shift+Z`. Nothing while only a modifier is down. */
export function readKey({ key, ctrlKey, metaKey, altKey, shiftKey }: Press): string | undefined {
  if (/^(Control|Shift|Alt|AltGraph|Meta|CapsLock|Dead|Process|Unidentified)$/.test(key)) return;
  const isLetter = /^\p{L}$/u.test(key);
  // Shift is already part of characters such as "?".
  const hasShift = shiftKey && (isLetter || key.length > 1);
  const name = key === ' ' ? 'Space' : isLetter ? key.toUpperCase() : key;
  return [(ctrlKey || metaKey) && 'Ctrl', altKey && 'Alt', hasShift && 'Shift', name]
    .filter(Boolean)
    .join('+');
}

const ARROWS: Record<string, string> = {
  Left: 'Left arrow',
  Right: 'Right arrow',
  Up: 'Up arrow',
  Down: 'Down arrow',
};

/** `ArrowLeft` becomes `Left arrow`. */
export const showKey = (keys: string) =>
  keys && isolate(keys.replace(/Arrow(\w+)/, (all, way: string) => t(ARROWS[way] ?? all)));

/** Keys that text boxes need for themselves. */
export const isEditingKey = (keys: string) =>
  !keys.startsWith('Ctrl+') || /^Ctrl\+(Shift\+)?([ACVXYZ]|\w{2,})$/.test(keys);
