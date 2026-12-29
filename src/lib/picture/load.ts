import type { GrayImage } from '@scoriiu/fenshot';

export async function fromFile(file: Blob): Promise<ImageBitmap> {
  return createImageBitmap(file).catch(() => {
    throw new Error('This file is not a picture the app can read.');
  });
}

/** Draws a picture, not larger than `longest`, and gives its pixels. */
export function draw(bitmap: ImageBitmap, longest: number) {
  const scale = Math.min(1, longest / Math.max(bitmap.width, bitmap.height));
  const canvas = document.createElement('canvas');
  canvas.width = Math.max(1, Math.round(bitmap.width * scale));
  canvas.height = Math.max(1, Math.round(bitmap.height * scale));
  const context = canvas.getContext('2d', { willReadFrequently: true });
  if (!context) throw new Error('This picture cannot be shown here.');
  context.drawImage(bitmap, 0, 0, canvas.width, canvas.height);
  bitmap.close();
  return { canvas, pixels: context.getImageData(0, 0, canvas.width, canvas.height).data };
}

/** Puts a picture that is already drawn into the page. */
export const show = (canvas: HTMLCanvasElement) => (frame: HTMLElement) => {
  frame.prepend(canvas);
  return () => canvas.remove();
};

/** Dark on light, as large as it is. */
export const paint =
  ({ data, width, height }: GrayImage) =>
  (canvas: HTMLCanvasElement) => {
    canvas.width = width;
    canvas.height = height;
    const pixels = new Uint8ClampedArray(width * height * 4);
    for (const [at, light] of data.entries()) pixels.set([light, light, light, 255], at * 4);
    canvas.getContext('2d')?.putImageData(new ImageData(pixels, width), 0, 0);
  };
