import {
  boardToTiles,
  extractTiles,
  probsToPlacement,
  recognizeGray,
  resolveOrientation,
  rgbaToGray,
  type GrayImage,
  type RecognitionResult,
} from '@scoriiu/fenshot';
import * as api from '../api';
import type { ReadBoard } from '../api';
import { notices } from '../ui/notices.svelte';
import { flatten, fromBox, middle, overSquares, type Corners } from './shape';

/** Boards are found in smaller pictures as well, and much faster. */
const LONGEST = 1600;
/** Below this, a piece should be checked. */
const SURE = 0.7;

export type PictureKind = 'screen' | 'photo';

/** The picture that is read. It stays when you leave the page. */
class Picture {
  shown = $state.raw<HTMLCanvasElement>();
  corners = $state.raw<Corners>(middle(0, 0));
  found = $state.raw<ReadBoard>();
  #kind = $state<PictureKind>('screen');
  isReading = $state(false);
  #grey: GrayImage | undefined;
  /** Red, green and blue. */
  #colours: GrayImage[] = [];
  /** Only the newest reading counts. */
  #reading = 0;

  get kind() {
    return this.#kind;
  }

  set kind(kind: PictureKind) {
    this.#kind = kind;
    this.found = undefined;
    if (kind === 'screen') void this.#find();
  }

  openFile = (file: Blob) =>
    notices.attempt(async () => {
      const bitmap = await createImageBitmap(file).catch(() => {
        throw new Error('This file is not a picture the app can read.');
      });
      await this.#open(bitmap);
    });

  paste = () => notices.attempt(async () => this.#open(await api.pastePicture()));

  async #open(bitmap: ImageBitmap) {
    const scale = Math.min(1, LONGEST / Math.max(bitmap.width, bitmap.height));
    const canvas = document.createElement('canvas');
    canvas.width = Math.max(1, Math.round(bitmap.width * scale));
    canvas.height = Math.max(1, Math.round(bitmap.height * scale));
    const { width, height } = canvas;
    const context = canvas.getContext('2d', { willReadFrequently: true });
    if (!context) return;
    context.drawImage(bitmap, 0, 0, width, height);
    bitmap.close();
    const { data } = context.getImageData(0, 0, width, height);
    this.#grey = rgbaToGray(data, width, height);
    this.#colours = [0, 1, 2].map((colour) => ({
      data: Float32Array.from({ length: width * height }, (_, at) => data[at * 4 + colour]!),
      width,
      height,
    }));
    this.shown = canvas;
    this.corners = middle(width, height);
    this.found = undefined;
    if (this.kind === 'screen') await this.#find();
  }

  /** Only drawn boards are found. In a photo you show where the board is. */
  #find = () =>
    this.#read(async (grey) => {
      const board = await recognizeGray(grey, async (box) => judge(extractTiles(grey, box)));
      if (!board) return;
      this.corners = fromBox(board.corners);
      return understand(board);
    });

  /** Reads what is between the corners. */
  read = () =>
    this.#read(async (grey) => {
      if (this.kind === 'photo') return this.#readPhoto(grey);
      const board = flatten(grey, this.corners, 256, 256).map((light) => light / 255);
      return understand(await judge(boardToTiles(board)));
    });

  #readPhoto(grey: GrayImage) {
    const pieces = overSquares(this.corners).flatMap((part) => {
      const colours = this.#colours.map((colour) => flatten(colour, part, 32, 64));
      return Array.from({ length: 32 * 64 * 3 }, (_, at) => colours[at % 3]![Math.floor(at / 3)]!);
    });
    return api.readPhoto(
      Uint8Array.from(pieces),
      Uint8Array.from(flatten(grey, this.corners, 8, 8)),
    );
  }

  async #read(read: (grey: GrayImage) => Promise<ReadBoard | undefined>) {
    if (!this.#grey) return;
    const reading = ++this.#reading;
    this.isReading = true;
    this.found = undefined;
    const found = await notices.attempt(() => read(this.#grey!));
    if (reading !== this.#reading) return;
    this.found = found;
    this.isReading = false;
  }

  /** The picture was taken from another side. A photo can be from any of the four. */
  turn = () => {
    if (!this.found) return;
    const turned = turnLeft(this.found);
    this.found = this.kind === 'photo' ? turned : turnLeft(turned);
  };
}

const judge = async (tiles: Float32Array): Promise<RecognitionResult> =>
  probsToPlacement(
    Float32Array.from(await api.readSquares(Uint8Array.from(tiles, (x) => x * 255))),
  );

/** Looks at the pawns to find out which side is at the bottom. */
export function understand({ placement, confidences }: RecognitionResult): ReadBoard {
  const { placement: turned, orientation } = resolveOrientation(placement);
  const unsure = confidences.flatMap((chance, tile) => {
    if (chance >= SURE) return [];
    // Tiles are counted from a1.
    const square = (7 - (tile >> 3)) * 8 + (tile & 7);
    return orientation === 'white' ? square : 63 - square;
  });
  return { placement: turned, unsure };
}

/** A quarter turn. */
export function turnLeft({ placement, unsure }: ReadBoard): ReadBoard {
  const squares = [...placement.replace(/\d/g, (count) => '1'.repeat(Number(count)))].filter(
    (square) => square !== '/',
  );
  const rows = Array.from({ length: 8 }, (_, row) =>
    Array.from({ length: 8 }, (_, column) => squares[column * 8 + 7 - row]).join(''),
  );
  return {
    placement: rows.join('/').replace(/1+/g, (empty) => String(empty.length)),
    unsure: unsure.map((square) => (7 - (square & 7)) * 8 + (square >> 3)),
  };
}

export const picture = new Picture();
