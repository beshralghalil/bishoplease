import type { Values } from './definitions';

const BOARDS: Record<string, [light: string, dark: string]> = {
  plum: ['#f1e7d6', '#8d7dad'],
  baize: ['#dfe6dd', '#6f9285'],
  wood: ['#f0d9b5', '#b58863'],
  blue: ['#dee3e6', '#8ca2ad'],
  slate: ['#c9ccd1', '#6d7480'],
};

const PIECES = import.meta.glob<string>('../../assets/pieces/*/*.svg', {
  query: '?url',
  import: 'default',
  eager: true,
});

/** Turns settings into CSS variables. Boards, small boards and icons all read them. */
export function applyTheme(values: Values) {
  const { style } = document.documentElement;
  const [light, dark] = BOARDS[values.boardTheme] ?? [values.boardLight, values.boardDark];
  style.colorScheme = values.appearance === 'auto' ? 'light dark' : values.appearance;
  style.fontSize = `${values.textSize}%`;
  style.setProperty('--accent-base', values.accent);
  style.setProperty('--board-light', light);
  style.setProperty('--board-dark', dark);
  for (const [path, url] of Object.entries(PIECES)) {
    const [set, file] = path.split('/').slice(-2);
    if (set === values.pieceSet) {
      style.setProperty(`--piece-${file?.replace('.svg', '')}`, `url("${url}")`);
    }
  }
}
