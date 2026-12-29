import type { GrayImage } from '@scoriiu/fenshot';
import { flatten, fromBox, project, type Corners } from './shape';

/** What the model for handwriting takes. */
export const WIDTH = 256;
export const HEIGHT = 64;

/** The cells of the moves, White and Black by turns. The corners are around both columns. */
export function cutCells(picture: GrayImage, corners: Corners, rows: number): GrayImage[] {
  const at = project(corners);
  const [a, b, , d] = corners;
  const shape = Math.hypot(b.x - a.x, b.y - a.y) / 2 / (Math.hypot(d.x - a.x, d.y - a.y) / rows);
  const width = Math.min(Math.max(Math.round(HEIGHT * shape), HEIGHT), HEIGHT * 12) || HEIGHT;
  return Array.from({ length: rows * 2 }, (_, cell) => {
    const [row, column] = [cell >> 1, cell & 1];
    const part: Corners = [
      at(column / 2, row / rows),
      at((column + 1) / 2, row / rows),
      at((column + 1) / 2, (row + 1) / rows),
      at(column / 2, (row + 1) / rows),
    ];
    return { data: flatten(picture, part, width, HEIGHT), width, height: HEIGHT };
  });
}

/** Whether something is written in the middle, where no lines are. */
export function hasInk(cell: GrayImage): boolean {
  const { data } = crop(cell, 0.05, 0.2);
  const paper = data.toSorted()[data.length >> 1]!;
  return data.filter((light) => light < paper * 0.85).length > data.length * 0.004;
}

/** Only the writing, in the middle of a white picture. The model learned it like this. */
export function tidy(cell: GrayImage): GrayImage {
  const inside = crop(cell, 0.02, 0.05);
  const dark = darkness(inside.data);
  const columns = Array.from({ length: inside.width }, (_, x) => {
    let count = 0;
    for (let y = 0; y < inside.height; y++)
      count += Number(dark(inside.data[y * inside.width + x]!));
    return count;
  });
  // A single dark column is a speck.
  const isWritten = (x: number) =>
    ((columns[x - 1] ?? 0) + columns[x]! + (columns[x + 1] ?? 0)) / 3 > inside.height * 0.03;
  const written = [...columns.keys()].filter(isWritten);
  const [first, last] = [written[0] ?? 0, written.at(-1) ?? inside.width - 1];
  const space = Math.max(4, Math.floor((last - first) * 0.05));
  const left = Math.max(0, first - space);
  const right = Math.min(inside.width, last + space + 1);
  const box = fromBox({ x0: left, y0: 0, x1: right, y1: inside.height });
  const width = Math.min(Math.round((HEIGHT * (right - left)) / inside.height), WIDTH) || 1;
  const writing = flatten(inside, box, width, HEIGHT);
  const [darkest, lightest] = [Math.min(...writing), Math.max(...writing)];
  const data = new Float32Array(WIDTH * HEIGHT).fill(255);
  const start = (WIDTH - width) >> 1;
  for (const [at, light] of writing.entries()) {
    data[Math.floor(at / width) * WIDTH + start + (at % width)] =
      ((light - darkest) / (lightest - darkest || 1)) * 255;
  }
  return { data, width: WIDTH, height: HEIGHT };
}

/** Takes away a share at each side. */
function crop({ data, width, height }: GrayImage, sides: number, ends: number): GrayImage {
  const [x, y] = [Math.floor(width * sides), Math.floor(height * ends)];
  const size = { width: width - 2 * x, height: height - 2 * y };
  return {
    data: Float32Array.from(
      { length: size.width * size.height },
      (_, at) => data[(y + Math.floor(at / size.width)) * width + x + (at % size.width)]!,
    ),
    ...size,
  };
}

/** Tells ink from paper, where the two differ most (the method of Otsu). */
function darkness(data: Float32Array): (light: number) => boolean {
  const counts = Array<number>(256).fill(0);
  for (const light of data) counts[Math.floor(light)]!++;
  const total = counts.reduce((sum, count, light) => sum + count * light, 0);
  let [best, limit, count, sum] = [-1, 0, 0, 0];
  for (const [light, more] of counts.entries()) {
    count += more;
    sum += more * light;
    const rest = data.length - count;
    if (!count || !rest) continue;
    const between = count * rest * (sum / count - (total - sum) / rest) ** 2;
    if (between > best) [best, limit] = [between, light];
  }
  return (light) => Math.floor(light) <= limit;
}
