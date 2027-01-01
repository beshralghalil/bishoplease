import type { Color, MissedWin } from '../api';
import { turnOf } from '../moves/notation';

/** A position to play out. You are the side to move. */
export interface Drill {
  /** Kept with your results, so never change it. */
  id: string;
  name: string;
  goal: 'win' | 'draw';
  fen: string;
  /** The idea, in one sentence. */
  tip: string;
  /** From one of your games, so you play against somebody like you, not the engine at its best. */
  isYours?: boolean;
}

/** The results were checked with the Lichess tablebase. */
export const DRILLS: { group: string; drills: Drill[] }[] = [
  {
    group: 'Checkmates',
    drills: [
      {
        id: 'queen',
        name: 'Queen',
        goal: 'win',
        fen: '8/8/8/4k3/8/8/8/3QK3 w - - 0 1',
        tip: 'Push the king to the edge with the queen a knight’s move away, then bring your king.',
      },
      {
        id: 'two-rooks',
        name: 'Two rooks',
        goal: 'win',
        fen: '8/8/8/4k3/8/8/8/R3K2R w - - 0 1',
        tip: 'One rook holds a rank, the other gives check on the next one.',
      },
      {
        id: 'rook',
        name: 'Rook',
        goal: 'win',
        fen: '8/8/8/4k3/8/8/8/R3K3 w - - 0 1',
        tip: 'Cut the king off with the rook, and give check when the kings face each other.',
      },
      {
        id: 'two-bishops',
        name: 'Two bishops',
        goal: 'win',
        fen: '8/8/8/4k3/8/8/8/2B1KB2 w - - 0 1',
        tip: 'Bishops side by side build a wall. Drive the king into a corner.',
      },
      {
        id: 'bishop-knight',
        name: 'Bishop and knight',
        goal: 'win',
        fen: '8/8/8/4k3/8/8/8/2B1K1N1 w - - 0 1',
        tip: 'Mate only works in a corner of the bishop’s colour.',
      },
    ],
  },
  {
    group: 'Pawns',
    drills: [
      {
        id: 'king-first',
        name: 'King before the pawn',
        goal: 'win',
        fen: '4k3/8/8/8/4K3/4P3/8/8 w - - 0 1',
        tip: 'Lead with the king, and take the opposition: face the other king with one square between.',
      },
      {
        id: 'opposition',
        name: 'Hold with the opposition',
        goal: 'draw',
        fen: '8/8/8/4k3/4P3/4K3/8/8 b - - 0 1',
        tip: 'Stay in front of the pawn, and step straight back.',
      },
      {
        id: 'rook-pawn',
        name: 'Pawn on the edge',
        goal: 'draw',
        fen: '2k5/8/K7/P7/8/8/8/8 b - - 0 1',
        tip: 'Reach the corner in front of the pawn.',
      },
      {
        id: 'reti',
        name: 'Two threats at once',
        goal: 'draw',
        fen: '7K/8/k1P5/7p/8/8/8/8 w - - 0 1',
        tip: 'A king on the diagonal goes for both pawns.',
      },
      {
        id: 'breakthrough',
        name: 'Breakthrough',
        goal: 'win',
        fen: '8/ppp5/8/PPP5/6k1/8/8/6K1 w - - 0 1',
        tip: 'Give up two pawns to get the third one through.',
      },
    ],
  },
  {
    group: 'Rooks',
    drills: [
      {
        id: 'lucena',
        name: 'Build a bridge',
        goal: 'win',
        fen: '1K1k4/1P6/8/8/8/8/r7/2R5 w - - 0 1',
        tip: 'Put the rook on the fourth rank, to block the checks later.',
      },
      {
        id: 'philidor',
        name: 'Third-rank defence',
        goal: 'draw',
        fen: '4k3/R7/7r/3KP3/8/8/8/8 b - - 0 1',
        tip: 'Keep the king off your third rank. When the pawn gets there, check from behind.',
      },
      {
        id: 'side-checks',
        name: 'Checks from the side',
        goal: 'draw',
        fen: 'R7/6k1/P4r2/8/8/2K5/8/8 b - - 0 1',
        tip: 'Keep the rook on the pawn’s rank, and the king on g7 or h7.',
      },
      {
        id: 'rook-pawn-race',
        name: 'Rook against a pawn',
        goal: 'win',
        fen: '8/8/8/8/3kp3/8/8/R3K3 w - - 0 1',
        tip: 'Your king has to stop the pawn too.',
      },
      {
        id: 'rook-bishop',
        name: 'Bishop against a rook',
        goal: 'draw',
        fen: '6bk/8/6K1/8/8/8/8/R7 b - - 0 1',
        tip: 'The corner that is not the bishop’s colour is safe.',
      },
    ],
  },
  {
    group: 'Queens and bishops',
    drills: [
      {
        id: 'queen-pawn',
        name: 'Queen against a pawn',
        goal: 'win',
        fen: '8/8/8/8/8/1K6/3pk3/7Q w - - 0 1',
        tip: 'Checks and pins force the king in front of its pawn. Then your king comes closer.',
      },
      {
        id: 'bishop-pawn',
        name: 'Pawn against a queen',
        goal: 'draw',
        fen: '8/8/8/8/8/1Q6/2pk4/6K1 b - - 0 1',
        tip: 'Run to the corner. Taking the pawn there is stalemate.',
      },
      {
        id: 'opposite-bishops',
        name: 'Opposite bishops',
        goal: 'draw',
        fen: '8/8/3k4/8/2bPP3/4K3/3B4/8 b - - 0 1',
        tip: 'Block the pawns on squares of your bishop’s colour.',
      },
    ],
  },
];

export const ENDGAMES = DRILLS.flatMap(({ drills }) => drills);

export const sideOf = ({ fen }: Drill): Color => turnOf(fen);

export const missedDrill = ({ fen }: MissedWin): Drill => ({
  id: fen,
  name: 'Win your won games',
  goal: 'win',
  fen,
  tip: 'You were winning here. Before each move, ask what they want to do.',
  isYours: true,
});

/** Winning also solves a drill that asks for a draw. */
export const isSolved = (drill: Drill, winner: Color | 'draw') =>
  winner === sideOf(drill) || (winner === 'draw' && drill.goal === 'draw');

/** The next one you have not solved, or simply the next. Missing if there is only one. */
export function nextDrill(
  drill: Drill,
  drills: Drill[],
  solved: ReadonlySet<string>,
): Drill | undefined {
  const at = drills.indexOf(drill);
  const others = [...drills.slice(at + 1), ...drills.slice(0, at)];
  return others.find(({ id }) => !solved.has(id)) ?? others[0];
}
