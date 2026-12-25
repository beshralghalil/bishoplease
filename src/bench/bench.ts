import type { Viewport } from '@xyflow/svelte';
import { finishBench, sampleTree, viewPosition } from '../lib/api';
import { placeCards } from '../lib/map/cards';
import type { Study } from '../lib/study.svelte';
import { nextFrame, record } from './frames';

/** Out and back in `SECONDS`: a fast drag, about 2,400 px per second at its peak. */
const TRAVEL = { x: 3000, y: 1000 };
const SECONDS = 4;

/** Phase 0: is the app smooth while Stockfish runs? Takes about 30 seconds. */
export async function runBench(study: Study, setViewport: (viewport: Viewport) => void) {
  const report: Record<string, unknown> = {};
  // WebKit slows hidden windows down, which makes the numbers worthless.
  let hidden = document.hidden;
  document.addEventListener('visibilitychange', () => (hidden ||= document.hidden));

  await record(3, () => {});
  report.empty = await record(SECONDS, () => {});

  const opened = performance.now();
  await study.open(await sampleTree(2000));
  await nextFrame();
  await nextFrame();
  report.openMs = Math.round(performance.now() - opened);

  report.still = await record(SECONDS, () => {});
  await study.startEngine();
  report.stillWithEngine = await record(SECONDS, () => {});
  let steps = 0;
  report.board = await record(SECONDS, (progress) => {
    if (progress * SECONDS > steps * 0.3) {
      steps += 1;
      void study.forward();
    }
  });
  const busiest = busiestSpot(study);
  const pan = (zoom: number) => (progress: number) => {
    const distance = (1 - Math.cos(progress * 2 * Math.PI)) / 2 - 0.5;
    const x = -busiest.x * zoom - TRAVEL.x * distance;
    const y = -busiest.y * zoom - TRAVEL.y * distance;
    setViewport({ x, y, zoom });
  };
  report.mapClose = await record(SECONDS, pan(1));
  report.mapMiddle = await record(SECONDS, pan(0.5));
  report.mapOverview = await record(SECONDS, pan(0.07));
  report.mapZoom = await record(SECONDS, (progress) => {
    const zoom = 0.07 ** Math.abs(Math.cos(progress * Math.PI));
    setViewport({ x: -busiest.x * zoom, y: -busiest.y * zoom, zoom });
  });

  setViewport({ x: 0, y: 0, zoom: 1 });
  report.playMove = await playMoves(study);
  report.scoresShown = study.scores.size;
  report.error = study.error ?? null;
  report.hidden = hidden;
  report.size = [innerWidth, innerHeight, devicePixelRatio];
  await finishBench(report);
}

/** Corner of the 1000 px square with the most cards, so panning is a fair test. */
function busiestSpot(study: Study) {
  const squares = Map.groupBy(placeCards(study.nodes), ({ x, y }) =>
    [x, y].map((value) => Math.floor(value / 1000)).join(),
  );
  const [cards] = [...squares.values()].sort((a, b) => b.length - a.length);
  return cards?.[0] ?? { x: 0, y: 0 };
}

/** Time from a move to the frame that shows it, with the full map open. */
async function playMoves(study: Study) {
  const times: number[] = [];
  for (let i = 0; i < 20; i++) {
    const [from, targets] = Object.entries(study.position?.destinations ?? {})[0] ?? [];
    if (!from || !targets?.[0]) break;
    const start = performance.now();
    await study.play(from, targets[0]);
    await nextFrame();
    await nextFrame();
    times.push(performance.now() - start);
  }
  const calls = performance.now();
  for (let i = 0; i < 100; i++) await viewPosition(study.position?.fen ?? '');
  return {
    averageMs: Math.round(times.reduce((sum, ms) => sum + ms, 0) / times.length),
    worstMs: Math.round(Math.max(...times)),
    rustCallMs: (performance.now() - calls) / 100,
  };
}
