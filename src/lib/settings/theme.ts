import { MediaQuery } from 'svelte/reactivity';
import { standOut, type Rgb } from '../board/contrast';
import { drawIcons, resolveColor } from '../board/icons';
import { notices } from '../ui/notices.svelte';
import type { Values } from './definitions';

const BOARDS: Record<string, [light: string, dark: string]> = {
  green: ['#eceed8', '#6f9b5c'],
  wood: ['#f0dcbc', '#b28560'],
  blue: ['#e6ecf1', '#7296b5'],
  grey: ['#dcdddf', '#868b93'],
  plum: ['#f1e7d6', '#8d7dad'],
};

const PIECES = import.meta.glob<string>('../../assets/pieces/*/*.svg', {
  query: '?url',
  import: 'default',
  eager: true,
});

const prefersDark = new MediaQuery('(prefers-color-scheme: dark)');

/** The light and dark squares of a board theme. None means those of the colour scheme. */
export const boardColors = (theme: string, values: Values) =>
  theme === 'custom' ? [values.boardLight, values.boardDark] : (BOARDS[theme] ?? []);

/** Where the picture of a piece is, such as `wK`. */
export const pieceUrl = (set: string, piece: string) =>
  PIECES[`../../assets/pieces/${set}/${piece}.svg`];

/** The first ones change the least. */
const MARKS = ['yellow', 'red', 'blue', 'green'];

const rgbOf = (variable: string) =>
  resolveColor(variable)
    .match(/[\d.]+/g)!
    .map(Number) as Rgb;

/** Arrows and marked squares have to stand out on any board, also one with your own colours. */
function markColors(style: CSSStyleDeclaration, isColourblind: boolean) {
  const squares = ['--board-light', '--board-dark'].map(rgbOf);
  const colors = MARKS.map((name) => rgbOf(`--arrow-${name}`));
  for (const [index, color] of standOut(colors, squares, !isColourblind).entries()) {
    style.setProperty(`--mark-${MARKS[index]}`, `rgb(${color.join(' ')})`);
  }
}

/** Turns settings into CSS variables. Boards, small boards and icons all read them. */
export function applyTheme(values: Values) {
  const { style, dataset } = document.documentElement;
  dataset.appearance = values.appearance;
  dataset.scheme = values.scheme;
  style.fontSize = `${values.textSize}%`;
  style.setProperty('--accent-own', values.accent);
  const [light, dark] = boardColors(values.boardTheme, values);
  // Without a value, the board of the colour scheme shows.
  style.setProperty('--board-light', light ?? '');
  style.setProperty('--board-dark', dark ?? '');
  markColors(style, values.scheme === 'colourblind');
  const pieces: Record<string, string> = {};
  for (const [path, url] of Object.entries(PIECES)) {
    const [set, file] = path.split('/').slice(-2);
    if (set === values.pieceSet) pieces[file!.replace('.svg', '')] = url;
  }
  for (const [name, url] of Object.entries(pieces)) {
    style.setProperty(`--piece-${name}`, `url("${url}")`);
  }
  const isDark = values.appearance === 'auto' ? prefersDark.current : values.appearance === 'dark';
  void notices.attempt(() => drawIcons(pieces, isDark));
}
