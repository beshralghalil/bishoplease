import { finishBench, openSample } from '../lib/api';
import type { Analysis } from '../lib/engine/analysis.svelte';
import { settings } from '../lib/settings/settings.svelte';
import type { Study } from '../lib/study.svelte';
import { nextFrame, record } from './frames';

const SECONDS = 4;
const POSITIONS = 2000;

/** Is the app smooth while the engine runs? Takes about 25 seconds. */
export async function runBench(study: Study, analysis: Analysis) {
  const report: Record<string, unknown> = {};
  // WebKit slows hidden windows down, which makes the numbers worthless.
  let hidden = document.hidden;
  document.addEventListener('visibilitychange', () => (hidden ||= document.hidden));

  await record(3, () => {});
  report.empty = await record(SECONDS, () => {});
  report.openMs = await timed(() => study.open(() => openSample(POSITIONS)));
  await analysis.start();
  report.engine = analysis.active?.name ?? 'none';
  report.stillWithEngine = await record(SECONDS, () => {});
  let steps = 0;
  report.stepping = await record(SECONDS, (progress) => {
    if (progress * SECONDS > steps * 0.3) {
      steps += 1;
      study.forward();
    }
  });
  report.scrollFolded = await scroll();
  // Changed in memory only: `set` would save it as the person's own choice.
  report.unfoldMs = await timed(() => settings.preview({ mapOpen: 'all' }));
  report.scrollOpen = await scroll();
  report.playMoveOpen = await playMoves(study);
  settings.preview({ mapOpen: 'current' });
  report.playMoveFolded = await playMoves(study);
  report.hidden = hidden;
  report.size = [innerWidth, innerHeight, devicePixelRatio];
  await finishBench(report);
}

/** Down and up again, as fast as a hard flick. */
function scroll() {
  const map = document.querySelector('.lines');
  const distance = Math.min(8000, (map?.scrollHeight ?? 0) - (map?.clientHeight ?? 0));
  return record(SECONDS, (progress) => {
    map?.scrollTo(0, (distance * (1 - Math.cos(progress * 2 * Math.PI))) / 2);
  });
}

async function timed(action: () => unknown): Promise<number> {
  const start = performance.now();
  await action();
  // The second frame starts once the first one is on screen.
  await nextFrame();
  await nextFrame();
  return Math.round(performance.now() - start);
}

/** Time from a move to the frame that shows it. */
async function playMoves(study: Study) {
  const times: number[] = [];
  for (let i = 0; i < 15; i++) {
    const [from, targets] = Object.entries(study.position?.destinations ?? {})[0] ?? [];
    if (!from || !targets?.[0]) break;
    times.push(await timed(() => study.play(from + targets[0])));
  }
  const total = times.reduce((sum, ms) => sum + ms, 0);
  return { averageMs: Math.round(total / times.length), worstMs: Math.max(...times) };
}
