import * as api from '../api';
import { resolveColor } from '../board/icons';
import type { Desk } from '../desk.svelte';
import { lineThrough } from '../map/lines';
import { pieceUrl } from '../settings/theme';
import { settings } from '../settings/settings.svelte';
import { tasks } from '../ui/tasks.svelte';
import { lichessLink, placed } from './position';

/** In pixels. The animation is smaller, because every frame adds to the file. */
const PICTURE = 1024;
const ANIMATION = 480;
const FRAME = 800;
const LAST_FRAME = 3000;
/** Longer games make files nobody can send. */
const FRAMES = 400;

type Draw = (context: CanvasRenderingContext2D, fen: string, move?: string) => void;

/** Draws the board the way it looks in the app. */
async function painter(isTurned: boolean): Promise<Draw> {
  const [light, dark, last] = ['--board-light', '--board-dark', '--last-move'].map(resolveColor);
  const names = [...'KQRBNP'].flatMap((role) => [`w${role}`, `b${role}`]);
  const images = new Map(
    await Promise.all(
      names.map(async (name) => {
        const image = new Image();
        image.src = pieceUrl(settings.values.pieceSet, name)!;
        await image.decode();
        return [name, image] as const;
      }),
    ),
  );
  return (context, fen, move) => {
    const size = context.canvas.width / 8;
    const spot = (file: number, row: number) =>
      [(isTurned ? 7 - file : file) * size, (isTurned ? 7 - row : row) * size, size, size] as const;
    for (let index = 0; index < 64; index++) {
      const [file, row] = [index % 8, index >> 3];
      context.fillStyle = (file + row) % 2 ? dark! : light!;
      context.fillRect(...spot(file, row));
    }
    context.fillStyle = last!;
    for (const square of move ? [move.slice(0, 2), move.slice(2, 4)] : []) {
      context.fillRect(...spot(square.charCodeAt(0) - 97, 8 - Number(square[1])));
    }
    for (const { piece, file, row } of placed(fen)) {
      context.drawImage(images.get(piece)!, ...spot(file, row));
    }
  };
}

function paper(size: number): CanvasRenderingContext2D {
  const canvas = document.createElement('canvas');
  canvas.width = canvas.height = size;
  const context = canvas.getContext('2d', { willReadFrequently: true });
  if (!context) throw new Error('This computer cannot draw the picture.');
  return context;
}

const nameOf = (desk: Desk) =>
  desk.study.name?.split('/').at(-1) ?? `${desk.nameOf('white')} – ${desk.nameOf('black')}`;

export async function savePicture(desk: Desk): Promise<boolean> {
  const node = desk.study.current;
  if (!node) return false;
  const context = paper(PICTURE);
  const draw = await painter(desk.orientation === 'black');
  draw(context, node.fen, node.uci);
  const blob = await new Promise<Blob | null>((done) => context.canvas.toBlob(done));
  if (!blob) return false;
  return api.savePicture(`${nameOf(desk)}.png`, new Uint8Array(await blob.arrayBuffer()));
}

/** The line you are in, from the start. */
export async function saveAnimation(desk: Desk): Promise<boolean> {
  const { study } = desk;
  const start = study.nodes.get(0);
  if (!start) return false;
  const line = [start, ...lineThrough(study.nodes, study.currentId)].slice(0, FRAMES);
  const { applyPalette, GIFEncoder, quantize } = await import('gifenc');
  const context = paper(ANIMATION);
  const draw = await painter(desk.orientation === 'black');
  const pixels = () => context.getImageData(0, 0, ANIMATION, ANIMATION).data;
  // Every frame has the same colours, and the second also has those of the last move.
  const sample = line[1] ?? start;
  draw(context, sample.fen, sample.uci);
  const palette = quantize(pixels(), 256);

  const gif = GIFEncoder();
  const isDone = await tasks.run('animation', 'Animation', async (report) => {
    for (const [index, { fen, uci }] of line.entries()) {
      draw(context, fen, uci);
      const delay = index === line.length - 1 ? LAST_FRAME : FRAME;
      const colors = index === 0 ? { palette, delay } : { delay };
      gif.writeFrame(applyPalette(pixels(), palette), ANIMATION, ANIMATION, colors);
      report((index + 1) / line.length);
      // Lets the app answer in between.
      await new Promise((done) => setTimeout(done));
    }
    return true;
  });
  if (!isDone) return false;
  gif.finish();
  return api.savePicture(`${nameOf(desk)}.gif`, gif.bytes());
}

/** The line you are in, on the analysis board of Lichess. Nothing is sent until it is opened. */
export async function copyLink({ study }: Desk) {
  const start = study.nodes.get(0);
  if (!start || !study.current) return false;
  const line = lineThrough(study.nodes, study.currentId);
  const at = line.findIndex(({ id }) => id === study.currentId) + 1;
  await api.copyText(lichessLink(start.fen, line, at));
}
