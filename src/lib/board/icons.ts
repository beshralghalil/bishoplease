/** In pixels. Sharp up to twice the size of the text. */
const SIZE = 64;

/** Which icons are drawn, or being drawn. */
let latest = '';

/**
 * Draws small pictures of the pieces for use in text, as `--icon-wK` and so on. Lists with
 * hundreds of them scroll badly when each one is drawn from its SVG. Black pieces become a flat
 * shape, because their lines and details disappear on a dark background.
 */
export async function drawIcons(pieces: Record<string, string>, isDark: boolean) {
  const wanted = JSON.stringify([pieces, isDark]);
  if (wanted === latest) return;
  latest = wanted;
  const { documentElement: root } = document;
  const black = resolveColor('--black-piece');
  await Promise.all(
    Object.entries(pieces).map(async ([name, url]) => {
      const picture = await draw(url, name.startsWith('b') ? black : undefined);
      if (picture && wanted === latest) root.style.setProperty(`--icon-${name}`, picture);
    }),
  );
}

async function draw(url: string, color?: string): Promise<string | undefined> {
  const image = new Image(SIZE, SIZE);
  image.src = url;
  await image.decode();
  const canvas = document.createElement('canvas');
  canvas.width = canvas.height = SIZE;
  const context = canvas.getContext('2d');
  if (!context) return;
  context.drawImage(image, 0, 0, SIZE, SIZE);
  if (color) {
    context.globalCompositeOperation = 'source-in';
    context.fillStyle = color;
    context.fillRect(0, 0, SIZE, SIZE);
  }
  return `url("${canvas.toDataURL()}")`;
}

/** A variable can depend on the theme, so only an element knows its colour. */
export function resolveColor(variable: string): string {
  const probe = document.createElement('i');
  probe.style.color = `var(${variable})`;
  document.body.append(probe);
  const { color } = getComputedStyle(probe);
  probe.remove();
  return color;
}
