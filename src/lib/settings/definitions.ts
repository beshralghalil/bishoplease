/** Every setting the app has. The settings screen is built from this list. */

import type { LayoutKey } from '../layout/layout';
import { ALL_LABELS, LABELS, type Label } from '../review/judge';
import { isPhone } from '../ui/device';
import { SHORTCUTS } from './shortcuts';

export type Preview = 'board' | 'pieces' | 'scheme';

interface Base {
  key: string;
  area: string;
  label: string;
  help?: string;
  /** Drawn before the name. */
  badge?: Label;
  /** Hidden unless another setting is shown and has this value, or another one. */
  onlyIf?: { key: string; value: string | boolean } | { key: string; not: string };
}
export type Definition = Base &
  (
    | { kind: 'toggle'; value: boolean }
    | {
        kind: 'choice';
        value: string;
        options: readonly { value: string; label: string }[];
        /** Shows every option as a picture. */
        preview?: Preview;
      }
    | {
        kind: 'range';
        value: number;
        min: number;
        max: number;
        step: number;
        unit: string;
      }
    | { kind: 'color'; value: string }
    /** Written by the panels themselves. Empty means the way they come. */
    | { kind: 'layout'; key: LayoutKey; value: '' }
    /** `person`, the id of an engine, or empty for the one that analyses. */
    | { kind: 'opponent'; value: string }
    /** Empty means no key. */
    | { kind: 'shortcut'; value: string }
  );

const option = <const T extends string>(value: T, label: string) => ({ value, label });

/** One switch for each label. */
type LabelSwitch = {
  [L in Label]: Base & { key: `label-${L}`; kind: 'toggle'; value: true; badge: L };
}[Label];
const LABEL_SWITCHES = ALL_LABELS.map((badge) => ({
  key: `label-${badge}`,
  area: 'Move labels',
  label: LABELS[badge].name,
  kind: 'toggle',
  value: true,
  badge,
})) as LabelSwitch[];

export const DEFINITIONS = [
  {
    key: 'boardTheme',
    area: 'Board',
    label: 'Square colours',
    kind: 'choice',
    preview: 'board',
    value: 'scheme',
    options: [
      option('scheme', 'Same as the app'),
      option('green', 'Green'),
      option('wood', 'Wood'),
      option('blue', 'Blue'),
      option('grey', 'Grey'),
      option('plum', 'Plum'),
      option('custom', 'My own'),
    ],
  },
  {
    key: 'boardLight',
    area: 'Board',
    label: 'My light squares',
    kind: 'color',
    value: '#eceed8',
    onlyIf: { key: 'boardTheme', value: 'custom' },
  },
  {
    key: 'boardDark',
    area: 'Board',
    label: 'My dark squares',
    kind: 'color',
    value: '#6f9b5c',
    onlyIf: { key: 'boardTheme', value: 'custom' },
  },
  {
    key: 'boardSize',
    area: 'Board',
    label: 'Size',
    kind: 'range',
    value: 100,
    min: 50,
    max: 100,
    step: 5,
    unit: '%',
  },
  { key: 'coordinates', area: 'Board', label: 'Coordinates', kind: 'toggle', value: true },
  {
    key: 'bottom',
    area: 'Board',
    label: 'Side at the bottom',
    help: 'In your own games you are always at the bottom.',
    kind: 'choice',
    value: 'white',
    options: [option('white', 'White'), option('black', 'Black')],
  },
  {
    key: 'scrollSteps',
    area: 'Board',
    label: 'Scroll on the board to go through the moves',
    kind: 'toggle',
    value: true,
  },
  { key: 'legalDots', area: 'Board', label: 'Show legal moves', kind: 'toggle', value: true },
  {
    key: 'lastMove',
    area: 'Board',
    label: 'Highlight the last move',
    kind: 'toggle',
    value: true,
  },
  {
    key: 'moveBy',
    area: 'Board',
    label: 'Move pieces by',
    kind: 'choice',
    value: 'both',
    options: [
      option('both', 'Dragging or clicking'),
      option('drag', 'Dragging'),
      option('click', 'Clicking'),
    ],
  },
  {
    key: 'premoves',
    area: 'Board',
    label: 'Allow premoves',
    kind: 'toggle',
    value: false,
  },
  {
    key: 'autoQueen',
    area: 'Board',
    label: 'Always promote to a queen',
    kind: 'toggle',
    value: false,
  },
  {
    key: 'animation',
    area: 'Board',
    label: 'Animation',
    kind: 'range',
    value: 200,
    min: 0,
    max: 500,
    step: 50,
    unit: ' ms',
  },
  {
    key: 'sideLineCue',
    area: 'Board',
    label: 'Mark the board in side lines',
    kind: 'toggle',
    value: true,
  },
  {
    key: 'lineLook',
    area: 'Board',
    label: 'Mark lines with',
    kind: 'choice',
    value: 'border',
    options: [
      option('border', 'A dashed border'),
      option('light', 'Lighter squares'),
      option('color', 'Another colour'),
    ],
  },

  {
    key: 'pieceSet',
    area: 'Pieces',
    label: 'Piece set',
    kind: 'choice',
    preview: 'pieces',
    value: 'cburnett',
    options: [
      option('cburnett', 'Classic'),
      option('merida', 'Merida'),
      option('chessnut', 'Chessnut'),
      option('fantasy', 'Fantasy'),
      option('celtic', 'Celtic'),
      option('spatial', 'Spatial'),
      option('rhosgfx', 'Rounded'),
    ],
  },
  { key: 'captured', area: 'Pieces', label: 'Show captured pieces', kind: 'toggle', value: true },
  {
    key: 'notation',
    area: 'Pieces',
    label: 'Pieces in the move list',
    kind: 'choice',
    value: 'symbols',
    options: [option('symbols', 'Icons (♞f3)'), option('letters', 'Letters (Nf3)')],
  },

  {
    key: 'engineOn',
    area: 'Analysis',
    label: 'Analyse the open position',
    kind: 'toggle',
    value: true,
  },
  // The Engines page has the switches for these.
  { key: 'cloudEval', area: 'Engines', label: 'Lichess Cloud', kind: 'toggle', value: false },
  { key: 'chessdb', area: 'Engines', label: 'ChessDB', kind: 'toggle', value: false },
  { key: 'evalBar', area: 'Analysis', label: 'Evaluation bar', kind: 'toggle', value: true },
  {
    key: 'evalStyle',
    area: 'Analysis',
    label: 'Show evaluations as',
    kind: 'choice',
    value: 'score',
    options: [option('score', 'Score'), option('chances', 'Win, draw and loss chances')],
  },
  {
    key: 'engineArrows',
    area: 'Analysis',
    label: 'Arrow for the best move',
    kind: 'toggle',
    value: false,
  },
  {
    key: 'linePreview',
    area: 'Analysis',
    label: 'Show an engine move on the board when pointing at it',
    kind: 'toggle',
    value: true,
  },
  {
    key: 'plan',
    area: 'Analysis',
    label: 'Arrows for the plan',
    kind: 'toggle',
    value: false,
  },
  {
    key: 'threat',
    area: 'Analysis',
    label: 'Show the threat',
    kind: 'toggle',
    value: false,
  },
  {
    key: 'feedback',
    area: 'Analysis',
    label: 'Rate each move',
    kind: 'toggle',
    value: true,
  },
  {
    key: 'boardLabels',
    area: 'Analysis',
    label: 'Rate the last move on the board',
    kind: 'toggle',
    value: true,
  },
  {
    key: 'moveTimes',
    area: 'Analysis',
    label: 'Show how long each move took',
    kind: 'toggle',
    value: true,
  },
  {
    key: 'people',
    area: 'Analysis',
    label: 'Say what people find, and how often they win',
    help: 'At your rating. Needs the model of people, which you can get in Engines.',
    kind: 'toggle',
    value: true,
  },
  {
    key: 'explorerScope',
    area: 'Analysis',
    label: 'Opening statistics from',
    kind: 'choice',
    value: 'all',
    options: [
      option('all', 'All games'),
      option('accounts', 'My games'),
      option('databases', 'Databases'),
    ],
  },
  {
    key: 'tablebase',
    area: 'Analysis',
    label: 'Look up endgames online',
    help: 'With seven pieces or fewer. Sends the position to Lichess.',
    kind: 'toggle',
    value: true,
  },

  {
    key: 'layoutPro',
    area: 'Analysis',
    label: 'Panels in the pro view',
    help: 'Drag a panel by its name to move it.',
    kind: 'layout',
    value: '',
  },
  {
    key: 'layoutNarrow',
    area: 'Analysis',
    label: 'Panels in a narrow window',
    kind: 'layout',
    value: '',
  },
  {
    key: 'layoutSimple',
    area: 'Analysis',
    label: 'Panels in the simple view',
    kind: 'layout',
    value: '',
  },
  {
    key: 'layoutPlay',
    area: 'Analysis',
    label: 'Panels while you play',
    kind: 'layout',
    value: '',
  },
  {
    key: 'layoutPlayNarrow',
    area: 'Analysis',
    label: 'Panels while you play in a narrow window',
    kind: 'layout',
    value: '',
  },

  {
    key: 'mapOpen',
    area: 'Analysis map',
    label: 'Open branches',
    kind: 'choice',
    value: 'current',
    options: [option('current', 'Short ones, and the one I am in'), option('all', 'All of them')],
  },
  {
    key: 'mapSpacing',
    area: 'Analysis map',
    label: 'Spacing',
    kind: 'choice',
    value: 'normal',
    options: [option('tight', 'Tight'), option('normal', 'Normal'), option('wide', 'Wide')],
  },
  {
    key: 'mapBest',
    area: 'Analysis map',
    label: 'Suggest a better move at each mistake',
    help: 'As a dashed branch. Click it to try the move.',
    kind: 'toggle',
    value: true,
  },
  {
    key: 'mapGrow',
    area: 'Analysis map',
    label: 'Moves to add when exploring',
    help: 'The engine takes the thinking time of a review for each of them.',
    kind: 'range',
    value: 30,
    min: 10,
    max: 100,
    step: 10,
    unit: '',
  },
  { key: 'mapScores', area: 'Analysis map', label: 'Show scores', kind: 'toggle', value: true },
  {
    key: 'mapComments',
    area: 'Analysis map',
    label: 'Mark moves with comments',
    kind: 'toggle',
    value: true,
  },
  {
    key: 'mapPreview',
    area: 'Analysis map',
    label: 'Small board when pointing at a move',
    kind: 'toggle',
    value: true,
  },
  {
    key: 'branchColours',
    area: 'Analysis map',
    label: 'Colour scores by who is better',
    kind: 'toggle',
    value: true,
  },
  {
    key: 'joinLines',
    area: 'Analysis map',
    label: 'Join lines that reach the same position',
    kind: 'toggle',
    value: true,
  },
  {
    key: 'mapFollow',
    area: 'Analysis map',
    label: 'Follow the current move',
    kind: 'toggle',
    value: true,
  },

  {
    key: 'botOpponent',
    area: 'Bot games',
    label: 'Opponent',
    kind: 'opponent',
    value: '',
  },
  {
    key: 'botStrength',
    area: 'Bot games',
    label: 'Strength',
    onlyIf: { key: 'botOpponent', not: 'person' },
    kind: 'choice',
    value: 'beginner1',
    options: [
      option('beginner0', 'New to chess'),
      option('beginner1', 'Beginner'),
      option('beginner2', 'Casual'),
      option('beginner3', 'Improving'),
      option('elo', 'Choose a rating'),
      option('full', 'Full strength'),
    ],
  },
  {
    key: 'botPerson',
    area: 'Bot games',
    label: 'Rating',
    help: 'Makes the mistakes people with this rating make.',
    onlyIf: { key: 'botOpponent', value: 'person' },
    kind: 'range',
    value: 1500,
    min: 600,
    max: 2600,
    step: 50,
    unit: '',
  },
  {
    key: 'botElo',
    area: 'Bot games',
    label: 'Rating',
    onlyIf: { key: 'botStrength', value: 'elo' },
    kind: 'range',
    value: 1500,
    min: 1320,
    max: 3190,
    step: 10,
    unit: '',
  },
  {
    key: 'botColor',
    area: 'Bot games',
    label: 'You play',
    kind: 'choice',
    value: 'white',
    options: [option('white', 'White'), option('black', 'Black'), option('random', 'Either')],
  },
  {
    key: 'botClock',
    area: 'Bot games',
    label: 'Clock',
    kind: 'choice',
    value: 'none',
    options: [
      option('none', 'No clock'),
      option('3+2', '3 minutes + 2 seconds'),
      option('5+3', '5 minutes + 3 seconds'),
      option('10+5', '10 minutes + 5 seconds'),
      option('15+10', '15 minutes + 10 seconds'),
      option('30+20', '30 minutes + 20 seconds'),
      option('custom', 'My own'),
    ],
  },
  {
    key: 'botMinutes',
    area: 'Bot games',
    label: 'Minutes for each side',
    onlyIf: { key: 'botClock', value: 'custom' },
    kind: 'range',
    value: 20,
    min: 1,
    max: 120,
    step: 1,
    unit: ' min',
  },
  {
    key: 'botIncrement',
    area: 'Bot games',
    label: 'Extra time for each move',
    onlyIf: { key: 'botClock', value: 'custom' },
    kind: 'range',
    value: 10,
    min: 0,
    max: 60,
    step: 1,
    unit: ' s',
  },
  { key: 'takebacks', area: 'Bot games', label: 'Allow takebacks', kind: 'toggle', value: true },
  {
    key: 'friendBoard',
    area: 'Board',
    label: 'Board for two players',
    kind: 'choice',
    value: 'turn',
    options: [
      option('turn', 'Turns after each move'),
      option('table', 'Top pieces upside down'),
      option('stay', 'Never turns'),
    ],
  },
  {
    key: 'botEvalBar',
    area: 'Bot games',
    label: 'Evaluation bar during the game',
    kind: 'toggle',
    value: false,
  },

  {
    key: 'clockMinutes',
    area: 'Chess clock',
    label: 'Minutes for each player',
    kind: 'range',
    value: 10,
    min: 1,
    max: 120,
    step: 1,
    unit: ' min',
  },
  {
    key: 'clockSeconds',
    area: 'Chess clock',
    label: 'Seconds for each move',
    kind: 'range',
    value: 5,
    min: 0,
    max: 60,
    step: 1,
    unit: ' s',
  },
  {
    key: 'clockMode',
    area: 'Chess clock',
    label: 'What the seconds do',
    kind: 'choice',
    value: 'increment',
    options: [
      option('increment', 'Are added after each move'),
      option('delay', 'Pass before the clock runs'),
    ],
  },
  {
    key: 'clockUneven',
    area: 'Chess clock',
    label: 'Less or more time for one player',
    help: 'For the one on the left, or at the top.',
    kind: 'toggle',
    value: false,
  },
  {
    key: 'clockOtherMinutes',
    area: 'Chess clock',
    label: 'Minutes for that player',
    onlyIf: { key: 'clockUneven', value: true },
    kind: 'range',
    value: 5,
    min: 1,
    max: 120,
    step: 1,
    unit: ' min',
  },

  {
    key: 'yourRating',
    area: 'Training',
    label: 'Your rating',
    help: 'For puzzles, and for what players at your level would do.',
    kind: 'range',
    value: 1500,
    min: 600,
    max: 2600,
    step: 50,
    unit: '',
  },
  {
    key: 'dailyOpenings',
    area: 'Training',
    label: 'Openings in the daily training',
    kind: 'toggle',
    value: true,
  },
  {
    key: 'dailyMistakes',
    area: 'Training',
    label: 'Your mistakes in the daily training',
    kind: 'toggle',
    value: true,
  },
  {
    key: 'dailyPuzzles',
    area: 'Training',
    label: 'New puzzles per day',
    kind: 'range',
    value: 10,
    min: 0,
    max: 50,
    step: 5,
    unit: '',
  },
  {
    key: 'dailyNew',
    area: 'Training',
    label: 'New openings and mistakes per day',
    kind: 'range',
    value: 10,
    min: 0,
    max: 50,
    step: 5,
    unit: '',
  },
  {
    key: 'dailyReviews',
    area: 'Training',
    label: 'Reviews per day, at most',
    kind: 'range',
    value: 60,
    min: 10,
    max: 300,
    step: 10,
    unit: '',
  },
  {
    key: 'retention',
    area: 'Training',
    label: 'How much to remember',
    help: 'Higher means more reviews.',
    kind: 'range',
    value: 90,
    min: 75,
    max: 97,
    step: 1,
    unit: '%',
  },
  {
    key: 'openingDrill',
    area: 'Training',
    label: 'Ask openings as',
    kind: 'choice',
    value: 'moves',
    options: [option('moves', 'Single moves'), option('lines', 'Whole lines')],
  },
  {
    key: 'puzzleLevel',
    area: 'Training',
    label: 'Puzzle difficulty',
    kind: 'choice',
    value: 'normal',
    options: [
      option('easier', 'Easier than my rating'),
      option('normal', 'At my rating'),
      option('harder', 'Harder than my rating'),
    ],
  },
  {
    key: 'analyseTries',
    area: 'Training',
    label: 'Always analyse the moves you try',
    kind: 'toggle',
    value: false,
  },
  {
    key: 'reviewAuto',
    area: 'Training',
    label: 'Review your games before you open them',
    help: 'In the background, with one processor core. The newest games come first.',
    kind: 'choice',
    value: 'recent',
    options: [
      option('off', 'Never'),
      option('recent', 'The newest 30'),
      option('all', 'All of them'),
    ],
  },
  {
    key: 'reviewTime',
    area: 'Training',
    label: 'Thinking time per move in the background',
    kind: 'range',
    value: 200,
    min: 50,
    max: 1000,
    step: 50,
    unit: ' ms',
  },

  {
    key: 'syncEvery',
    area: 'Your games',
    label: 'Get new games',
    help: 'An account can have its own rules, on the Accounts page.',
    kind: 'choice',
    value: 'start',
    options: [
      option('never', 'Only when I ask'),
      option('start', 'When the app opens'),
      option('10', 'Every 10 minutes'),
      option('60', 'Every hour'),
    ],
  },
  {
    key: 'syncFirst',
    area: 'Your games',
    label: 'Newest games to get from a new account',
    kind: 'range',
    value: 1000,
    min: 100,
    max: 10_000,
    step: 100,
    unit: '',
  },
  {
    key: 'reportTime',
    area: 'Your games',
    label: 'Thinking time per move in a review',
    kind: 'range',
    value: 300,
    min: 100,
    max: 5000,
    step: 100,
    unit: ' ms',
  },
  {
    key: 'keepReviews',
    area: 'Your games',
    label: 'Keep reviews',
    help: 'After you last opened the game. A kept review opens at once.',
    kind: 'choice',
    value: '365',
    options: [
      option('0', 'Never'),
      option('30', '30 days'),
      option('90', '90 days'),
      option('365', 'A year'),
      option('36500', 'Always'),
    ],
  },
  {
    key: 'keepReviewsSize',
    area: 'Your games',
    label: 'Most space for reviews',
    help: 'About 25 MB for 1,000 games. The ones you have not used for longest go first.',
    kind: 'range',
    value: 250,
    min: 50,
    max: 2000,
    step: 50,
    unit: ' MB',
  },

  {
    key: 'startPage',
    area: 'General',
    label: 'When the app opens',
    kind: 'choice',
    value: 'home',
    options: [option('home', 'Show Home'), option('board', 'Show the last game')],
  },
  {
    key: 'view',
    area: 'General',
    label: 'Detail while analysing',
    help: 'Simple leaves out the map, the notes and the numbers.',
    kind: 'choice',
    value: 'pro',
    options: [option('simple', 'Simple'), option('pro', 'Pro')],
  },
  {
    key: 'appearance',
    area: 'General',
    label: 'Appearance',
    kind: 'choice',
    value: 'auto',
    options: [option('auto', 'Same as system'), option('light', 'Light'), option('dark', 'Dark')],
  },
  {
    key: 'scheme',
    area: 'General',
    label: 'Colour scheme',
    kind: 'choice',
    preview: 'scheme',
    value: 'green',
    options: [
      option('green', 'Green'),
      option('walnut', 'Walnut'),
      option('ocean', 'Ocean'),
      option('graphite', 'Graphite'),
      option('colourblind', 'Colour-blind friendly'),
      option('custom', 'My own accent'),
    ],
  },
  {
    key: 'accent',
    area: 'General',
    label: 'My accent colour',
    kind: 'color',
    value: '#346a27',
    onlyIf: { key: 'scheme', value: 'custom' },
  },
  {
    key: 'textSize',
    area: 'General',
    label: 'Text size',
    kind: 'range',
    value: 100,
    min: 80,
    max: 150,
    step: 5,
    unit: '%',
  },
  { key: 'sounds', area: 'General', label: 'Sounds', kind: 'toggle', value: true },
  {
    key: 'language',
    area: 'General',
    label: 'Language',
    kind: 'choice',
    value: 'auto',
    options: [option('auto', 'Same as system'), option('en', 'English'), option('ar', 'العربية')],
  },
  {
    key: 'linkStart',
    area: isPhone ? 'Computer' : 'Phone',
    label: isPhone ? 'Sync when the app opens' : 'Start with the app',
    kind: 'toggle',
    value: false,
  },
  {
    key: 'updates',
    area: 'General',
    label: 'Look for new versions',
    help: 'Asks GitHub.',
    kind: 'choice',
    value: 'start',
    options: [
      option('never', 'Only when I ask'),
      option('start', 'When the app opens'),
      option('1', 'Every day'),
      option('7', 'Every week'),
    ],
  },

  ...LABEL_SWITCHES,
  ...SHORTCUTS,
] as const satisfies readonly Definition[];

type Entry = (typeof DEFINITIONS)[number];
export type Key = Entry['key'];
type ValueOf<T> = T extends { kind: 'choice'; options: readonly { value: infer V }[] }
  ? V
  : T extends { kind: 'toggle' }
    ? boolean
    : T extends { kind: 'range' }
      ? number
      : string;
export type Values = { [K in Key]: ValueOf<Extract<Entry, { key: K }>> };

export const DEFAULTS = Object.fromEntries(
  DEFINITIONS.map(({ key, value }) => [key, value]),
) as Values;

/** Keeps the saved values that still make sense. The rest go back to the default. */
export function readValues(saved: unknown): Partial<Values> {
  if (typeof saved !== 'object' || saved === null) return {};
  const values = new Map(Object.entries(saved));
  const valid = DEFINITIONS.filter((definition: Definition) => {
    const value = values.get(definition.key);
    if (typeof value !== typeof definition.value) return false;
    switch (definition.kind) {
      case 'choice':
        return definition.options.some((option) => option.value === value);
      case 'range':
        return value >= definition.min && value <= definition.max;
      case 'color':
        return /^#[0-9a-f]{6}$/i.test(value);
      case 'shortcut':
        return value.length <= 30;
      case 'opponent':
        return value.length <= 200;
      case 'layout':
        return value.length <= 2000;
      case 'toggle':
        return true;
    }
  });
  return Object.fromEntries(valid.map(({ key }) => [key, values.get(key)]));
}

/** The settings that matter with these values. */
export function relevant(values: Values): (typeof DEFINITIONS)[number][] {
  const isShown = ({ onlyIf }: Definition): boolean => {
    if (!onlyIf) return true;
    const value = values[onlyIf.key as Key];
    const parent = DEFINITIONS.find(({ key }) => key === onlyIf.key);
    const fits = 'not' in onlyIf ? value !== onlyIf.not : value === onlyIf.value;
    return fits && parent !== undefined && isShown(parent);
  };
  return DEFINITIONS.filter(isShown);
}

/** Whether every word of a search is in the text. */
export function matches(query: string, ...texts: (string | undefined)[]): boolean {
  const text = texts.join(' ').toLowerCase();
  return query
    .toLowerCase()
    .split(/\s+/)
    .every((word) => text.includes(word));
}
