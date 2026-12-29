import type { GrayImage } from '@scoriiu/fenshot';

export interface Point {
  x: number;
  y: number;
}
/** Of something flat in a picture: top left, top right, bottom right, bottom left. */
export type Corners = [Point, Point, Point, Point];

/** Where a place on something flat is in the picture. The place goes from 0 to 1 in each direction. */
export function project([a, b, c, d]: Corners): (u: number, v: number) => Point {
  const [dx1, dx2, sx] = [b.x - c.x, d.x - c.x, a.x - b.x + c.x - d.x];
  const [dy1, dy2, sy] = [b.y - c.y, d.y - c.y, a.y - b.y + c.y - d.y];
  // Without an area there is no answer, and any will do.
  const area = dx1 * dy2 - dx2 * dy1 || 1;
  const g = (sx * dy2 - dx2 * sy) / area;
  const h = (dx1 * sy - sx * dy1) / area;
  return (u, v) => {
    const far = g * u + h * v + 1;
    return {
      x: ((b.x - a.x + g * b.x) * u + (d.x - a.x + h * d.x) * v + a.x) / far,
      y: ((b.y - a.y + g * b.y) * u + (d.y - a.y + h * d.y) * v + a.y) / far,
    };
  };
}

/** The part between the corners, seen from straight above. */
export function flatten(picture: GrayImage, corners: Corners, width: number, height: number) {
  const at = project(corners);
  const [a, b, c, d] = corners;
  const long = (from: Point, to: Point) => Math.hypot(to.x - from.x, to.y - from.y);
  /** Several pixels become one, so all of them count. */
  const shrink = Math.max(long(a, b) / width, long(d, c) / width, long(a, d) / height, 1);
  const looks = Math.min(Math.ceil(shrink), 6);
  const flat = new Float32Array(width * height);
  for (let index = 0; index < flat.length; index++) {
    let sum = 0;
    for (let look = 0; look < looks * looks; look++) {
      const u = ((index % width) + ((look % looks) + 0.5) / looks) / width;
      const v = (Math.floor(index / width) + (Math.floor(look / looks) + 0.5) / looks) / height;
      sum += light(picture, at(u, v));
    }
    flat[index] = sum / (looks * looks);
  }
  return flat;
}

/** How far a piece may stand out of its square, as the model for photos learned it. */
const [BESIDE, BELOW] = [0.1, 0.05];

/** For each square, the part of a photo that shows what stands on it. A piece is taller than its square. */
export function overSquares(corners: Corners): Corners[] {
  const at = project(corners);
  return Array.from({ length: 64 }, (_, square) => {
    const [row, column] = [square >> 3, square & 7];
    const places = [0, 1, 2, 3].map((corner) =>
      at((column + (corner & 1)) / 8, (row + (corner >> 1)) / 8),
    );
    const [left, right] = [
      Math.min(...places.map(({ x }) => x)),
      Math.max(...places.map(({ x }) => x)),
    ];
    const bottom = Math.max(...places.map(({ y }) => y));
    const size = right - left;
    return fromBox({
      x0: left - size * BESIDE,
      y0: bottom - 2 * size * (1 + 2 * BESIDE),
      x1: right + size * BESIDE,
      y1: bottom + size * BELOW,
    });
  });
}

/** Between pixels it is a mix. Outside, the edge goes on. */
function light({ data, width, height }: GrayImage, { x, y }: Point): number {
  const [left, top] = [Math.floor(x - 0.5), Math.floor(y - 0.5)];
  const [right, low] = [x - 0.5 - left, y - 0.5 - top];
  const pixel = (column: number, row: number) =>
    data[
      Math.min(Math.max(row, 0), height - 1) * width + Math.min(Math.max(column, 0), width - 1)
    ]!;
  return (
    (pixel(left, top) * (1 - right) + pixel(left + 1, top) * right) * (1 - low) +
    (pixel(left, top + 1) * (1 - right) + pixel(left + 1, top + 1) * right) * low
  );
}

export function fromBox(box: { x0: number; y0: number; x1: number; y1: number }): Corners {
  return [
    { x: box.x0, y: box.y0 },
    { x: box.x1, y: box.y0 },
    { x: box.x1, y: box.y1 },
    { x: box.x0, y: box.y1 },
  ];
}

/** Where the corners wait to be dragged: around the middle. */
export function middle(width: number, height: number): Corners {
  const half = Math.min(width, height) * 0.4;
  const [x, y] = [width / 2, height / 2];
  return fromBox({ x0: x - half, y0: y - half, x1: x + half, y1: y + half });
}
