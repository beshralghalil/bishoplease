import type { Day, Exercise, ExerciseKind, Plan } from '../api';
import type { Values } from '../settings/definitions';

const LEVELS = { easier: -300, normal: 0, harder: 300 };

export const puzzleRating = ({ yourRating, puzzleLevel }: Values) =>
  yourRating + LEVELS[puzzleLevel];

/** When today began, in seconds since 1970. */
export const startOfDay = (now: Date) =>
  new Date(now.getFullYear(), now.getMonth(), now.getDate()).getTime() / 1000;

/** Days in a row with training. Today still counts as open. */
export function streak(days: Day[]): number {
  const worked = days.map(({ right, wrong }) => right + wrong > 0);
  if (!worked.at(-1)) worked.pop();
  return worked.length - 1 - worked.lastIndexOf(false);
}

export function planFor(values: Values, now: Date): Plan {
  return {
    day: startOfDay(now),
    openings: values.dailyOpenings,
    mistakes: values.dailyMistakes,
    puzzles: values.dailyPuzzles,
    reviews: values.dailyReviews,
    fresh: values.dailyNew,
    rating: puzzleRating(values),
    wholeLines: values.openingDrill === 'lines',
  };
}

/** What the board shows when it is your turn for the first time. */
export const firstFen = ({ fen, steps, from }: Exercise) => steps[from - 1]?.fen ?? fen;

const NAMES: Record<Exclude<ExerciseKind, 'master' | 'endgame'>, [string, string]> = {
  opening: ['opening', 'openings'],
  mistake: ['mistake of yours', 'mistakes of yours'],
  puzzle: ['puzzle', 'puzzles'],
};

/** `3 openings and 1 puzzle`. */
export function describe(exercises: Exercise[]): string {
  const parts = (['opening', 'mistake', 'puzzle'] as const).flatMap((kind) => {
    const count = exercises.filter((exercise) => exercise.kind === kind).length;
    return count ? `${count} ${NAMES[kind][count === 1 ? 0 : 1]}` : [];
  });
  return new Intl.ListFormat('en').format(parts);
}
