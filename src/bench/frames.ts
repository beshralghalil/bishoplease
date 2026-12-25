export interface FrameStats {
  fps: number;
  /** Longest of the best 95% of frames, in ms. */
  p95: number;
  worst: number;
  /** Share of frames too slow for 60 fps. */
  slow: number;
}

const SIXTY_FPS = 1000 / 60;

export function summarise(durations: number[]): FrameStats {
  const sorted = durations.toSorted((a, b) => a - b);
  const total = sorted.reduce((sum, ms) => sum + ms, 0);
  const round = (value: number) => Math.round(value * 10) / 10;
  return {
    fps: round((1000 * sorted.length) / total),
    p95: round(sorted[Math.ceil(sorted.length * 0.95) - 1] ?? 0),
    worst: round(sorted.at(-1) ?? 0),
    // 2 ms of slack for timer jitter.
    slow: round((100 * sorted.filter((ms) => ms > SIXTY_FPS + 2).length) / sorted.length) / 100,
  };
}

export const nextFrame = () => new Promise<number>(requestAnimationFrame);

/** Calls `step` with progress from 0 to 1 on every frame and times the frames. */
export async function record(seconds: number, step: (progress: number) => void) {
  const durations: number[] = [];
  const start = await nextFrame();
  for (let previous = start; previous < start + seconds * 1000;) {
    step((previous - start) / (seconds * 1000));
    const now = await nextFrame();
    durations.push(now - previous);
    previous = now;
  }
  return summarise(durations);
}
