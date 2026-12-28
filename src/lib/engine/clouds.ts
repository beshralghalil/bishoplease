import type { CloudId } from '../api';

/** Engines on the internet. They know the positions that were analysed there before. */
export const CLOUDS = [
  {
    id: 'lichess',
    setting: 'cloudEval',
    name: 'Lichess Cloud',
    about: 'Deep analyses from Lichess. Sees each position you stay at.',
  },
  {
    id: 'chessdb',
    setting: 'chessdb',
    name: 'ChessDB',
    about: 'Scores for openings and endgames. Sees each position you stay at.',
  },
] as const satisfies { id: CloudId; setting: string; name: string; about: string }[];
