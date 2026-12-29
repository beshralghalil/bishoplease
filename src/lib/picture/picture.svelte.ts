import {
  boardToTiles,
  extractTiles,
  probsToPlacement,
  recognizeGray,
  resolveOrientation,
  rgbaToGray,
  flipPlacement,
  type GrayImage,
  type RecognitionResult,
} from '@scoriiu/fenshot';
import * as api from '../api';
import { notices } from '../ui/notices.svelte';
import { flatten, fromBox, middle, type Corners } from './shape';

/** Boards are found in smaller pictures as well, and much faster. */
const LONGEST = 1600;
/** Below this, a piece should be checked. */
const SURE = 0.7;

export interface Found {
  /** Where the pieces stand, as in FEN. */
  placement: string;
  /** Squares to check, counted from a8. */
  unsure: number[];
}

/** The picture that is read. It stays when you leave the page. */
class Picture {
  shown = $state.raw<HTMLCanvasElement>();
  corners = $state.raw<Corners>(middle(0, 0));
  found = $state.raw<Found>();
  isReading = $state(false);
  #grey: GrayImage | undefined;
  /** Only the newest reading counts. */
  #reading = 0;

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
    this.#grey = rgbaToGray(context.getImageData(0, 0, width, height).data, width, height);
    this.shown = canvas;
    this.corners = middle(width, height);
    await this.#read(async (grey) => {
      const board = await recognizeGray(grey, async (box) => judge(extractTiles(grey, box)));
      if (!board) return;
      this.corners = fromBox(board.corners);
      return understand(board);
    });
  }

  /** Reads what is between the corners. */
  read = () =>
    this.#read(async (grey) => {
      const board = flatten(grey, this.corners, 256, 256).map((light) => light / 255);
      return understand(await judge(boardToTiles(board)));
    });

  async #read(read: (grey: GrayImage) => Promise<Found | undefined>) {
    if (!this.#grey) return;
    const reading = ++this.#reading;
    this.isReading = true;
    this.found = undefined;
    const found = await notices.attempt(() => read(this.#grey!));
    if (reading !== this.#reading) return;
    this.found = found;
    this.isReading = false;
  }

  /** The picture was taken from the other side. */
  turn = () => {
    if (!this.found) return;
    const { placement, unsure } = this.found;
    this.found = {
      placement: flipPlacement(placement),
      unsure: unsure.map((square) => 63 - square),
    };
  };
}

const judge = async (tiles: Float32Array): Promise<RecognitionResult> =>
  probsToPlacement(
    Float32Array.from(await api.readSquares(Uint8Array.from(tiles, (x) => x * 255))),
  );

/** Looks at the pawns to find out which side is at the bottom. */
export function understand({ placement, confidences }: RecognitionResult): Found {
  const { placement: turned, orientation } = resolveOrientation(placement);
  const unsure = confidences.flatMap((chance, tile) => {
    if (chance >= SURE) return [];
    // Tiles are counted from a1.
    const square = (7 - (tile >> 3)) * 8 + (tile & 7);
    return orientation === 'white' ? square : 63 - square;
  });
  return { placement: turned, unsure };
}

export const picture = new Picture();
