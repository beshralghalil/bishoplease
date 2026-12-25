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

/** Turns settings into CSS variables. Boards, small boards and icons all read them. */
export function applyTheme(values: Values) {
  const { style, dataset } = document.documentElement;
  dataset.appearance = values.appearance;
  dataset.scheme = values.scheme;
  style.fontSize = `${values.textSize}%`;
  style.setProperty('--accent-own', values.accent);
  const own = [values.boardLight, values.boardDark];
  const [light, dark] = values.boardTheme === 'custom' ? own : (BOARDS[values.boardTheme] ?? []);
  // Without a value, the board of the colour scheme shows.
  style.setProperty('--board-light', light ?? '');
  style.setProperty('--board-dark', dark ?? '');
  for (const [path, url] of Object.entries(PIECES)) {
    const [set, file] = path.split('/').slice(-2);
    if (set === values.pieceSet) {
      style.setProperty(`--piece-${file?.replace('.svg', '')}`, `url("${url}")`);
    }
  }
}
