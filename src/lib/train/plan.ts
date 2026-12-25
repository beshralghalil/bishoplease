import type { Exercise, ExerciseKind, Plan } from '../api';
import type { Values } from '../settings/definitions';

const LEVELS = { easier: -300, normal: 0, harder: 300 };

export const puzzleRating = ({ yourRating, puzzleLevel }: Values) =>
  yourRating + LEVELS[puzzleLevel];

export function planFor(values: Values, now: Date): Plan {
  const day = new Date(now.getFullYear(), now.getMonth(), now.getDate());
  return {
    day: day.getTime() / 1000,
    openings: values.dailyOpenings,
    mistakes: values.dailyMistakes,
    puzzles: values.dailyPuzzles,
    reviews: values.dailyReviews,
    fresh: values.dailyNew,
    rating: puzzleRating(values),
    wholeLines: values.openingDrill === 'lines',
  };
}

const NAMES: Record<ExerciseKind, [string, string]> = {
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
