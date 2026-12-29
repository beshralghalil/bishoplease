import { rgbaToGray, type GrayImage } from '@scoriiu/fenshot';
import * as api from '../api';
import type { SheetMove } from '../api';
import { notices } from '../ui/notices.svelte';
import { cutCells, hasInk, tidy } from './cell';
import { draw } from './load';
import { fromBox, type Corners, type Point } from './shape';

/** A page has many small rows. */
const LONGEST = 3200;
export const MOST_ROWS = 60;
export const MOST_BLOCKS = 4;

/** Two columns of moves, White and Black. A sheet often has several beside each other. */
interface Block {
  corners: Corners;
  rows: number;
}

/** The scoresheet that is read. It stays when you leave the page. */
class Sheet {
  shown = $state.raw<HTMLCanvasElement>();
  blocks = $state<Block[]>([]);
  /** What the model saw, one for each move. */
  cells = $state.raw<GrayImage[]>([]);
  moves = $state.raw<SheetMove[]>([]);
  isReading = $state(false);
  #grey: GrayImage | undefined;
  /** The moves you chose, by their place in the game. */
  #fixed: Record<number, string> = {};
  /** Only the newest reading counts. */
  #reading = 0;

  open = (bitmap: ImageBitmap) => {
    const { canvas, pixels } = draw(bitmap, LONGEST);
    const { width, height } = canvas;
    this.#grey = rgbaToGray(pixels, width, height);
    this.shown = canvas;
    this.blocks = [
      {
        corners: fromBox({
          x0: width * 0.1,
          y0: height * 0.2,
          x1: width * 0.45,
          y1: height * 0.9,
        }),
        rows: 20,
      },
    ];
    this.#forget();
  };

  /** Beside the last one, and as large. */
  addBlock = () => {
    const last = this.blocks.at(-1);
    if (!last || !this.shown) return;
    const [a, b, c, d] = last.corners;
    const { width } = this.shown;
    const beside = (from: Point, to: Point): Point => ({
      x: Math.min(to.x + (to.x - from.x) * 0.15, width * 0.9),
      y: to.y,
    });
    const next = (from: Point, to: Point): Point => ({
      x: Math.min(to.x + (to.x - from.x) * 1.15, width),
      y: to.y,
    });
    this.blocks.push({
      rows: last.rows,
      corners: [beside(a, b), next(a, b), next(d, c), beside(d, c)],
    });
  };

  removeBlock = () => void this.blocks.pop();

  read = async () => {
    const grey = this.#grey;
    if (!grey) return;
    this.#forget();
    await this.#take(async () => {
      const cells = this.blocks.flatMap(({ corners, rows }) => cutCells(grey, corners, rows));
      const written = cells.slice(0, cells.findLastIndex(hasInk) + 1).map(tidy);
      if (!written.length) throw new Error('No writing was found between the corners.');
      const bytes = Uint8Array.from(written.flatMap(({ data }) => [...data]));
      this.cells = written;
      return api.readSheet(bytes);
    });
  };

  /** The moves after it are read again, because others are possible now. */
  fix = (at: number, uci: string) => {
    this.#fixed[at] = uci;
    return this.#take(async () => {
      const moves = await api.correctSheet(this.#fixed);
      return moves.slice(0, this.moves.length);
    });
  };

  /** What is written there is no move, but a result or a name. */
  endBefore = (at: number) => {
    this.moves = this.moves.slice(0, at);
  };

  async #take(ask: () => Promise<SheetMove[]>) {
    const reading = ++this.#reading;
    this.isReading = true;
    const moves = await notices.attempt(ask);
    if (reading !== this.#reading) return;
    if (moves) this.moves = moves;
    this.isReading = false;
  }

  #forget() {
    this.#reading++;
    this.isReading = false;
    this.#fixed = {};
    this.moves = [];
    this.cells = [];
  }
}

export const sheet = new Sheet();
