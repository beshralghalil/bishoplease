import type { CloudId } from '../api';

/** Engines on the internet. They know the positions that were analysed there before. */
export const CLOUDS = [
  {
    id: 'lichess',
    setting: 'cloudEval',
    name: 'Lichess Cloud',
    about:
      'Deep analyses that people on Lichess already made. Best for openings and famous games. Every position you stay at is sent to lichess.org, without your name.',
  },
  {
    id: 'chessdb',
    setting: 'chessdb',
    name: 'ChessDB',
    about:
      'A huge collection of openings and endgames, with a score for each move. Every position you stay at is sent to chessdb.cn, without your name.',
  },
] as const satisfies { id: CloudId; setting: string; name: string; about: string }[];
