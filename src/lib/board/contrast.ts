export type Rgb = [number, number, number];
type Lab = [lightness: number, red: number, yellow: number];

/** How far apart two colours must be to tell them apart at a glance. Black and white are 1 apart. */
const FROM_BOARD = 0.16;
const FROM_EACH_OTHER = 0.12;
const LIGHTNESS = [
  0, -0.05, 0.05, -0.1, 0.1, -0.15, 0.15, -0.2, 0.2, -0.25, 0.25, -0.3, 0.3, -0.35,
];
const TURNS = [0, -10, 10, -20, 20, -30, 30];

const toLinear = (value: number) =>
  value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
const fromLinear = (value: number) =>
  value <= 0.0031308 ? value * 12.92 : 1.055 * value ** (1 / 2.4) - 0.055;

/** Oklab: distances in it are close to what people see. https://bottosson.github.io/posts/oklab */
export function toLab(color: Rgb): Lab {
  const [r, g, b] = color.map((value) => toLinear(value / 255)) as Rgb;
  const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b);
  const m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);
  const s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
  return [
    0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s,
    1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s,
    0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s,
  ];
}

/** Nothing for a colour that screens cannot show. */
function toRgb([lightness, red, yellow]: Lab): Rgb | undefined {
  const l = (lightness + 0.3963377774 * red + 0.2158037573 * yellow) ** 3;
  const m = (lightness - 0.1055613458 * red - 0.0638541728 * yellow) ** 3;
  const s = (lightness - 0.0894841775 * red - 1.291485548 * yellow) ** 3;
  const linear = [
    4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
    -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
    -0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s,
  ];
  if (linear.some((value) => value < -0.001 || value > 1.001)) return undefined;
  return linear.map((value) =>
    Math.round(255 * fromLinear(Math.min(1, Math.max(0, value)))),
  ) as Rgb;
}

/** Colour-blind people hardly see the difference between red and green. */
const distance = (one: Lab, other: Lab, seesRed: boolean) =>
  Math.hypot(one[0] - other[0], seesRed ? one[1] - other[1] : 0, one[2] - other[2]);

/**
 * The colours, each changed as little as possible until it stands out from the squares and from
 * the colours before it. If nothing does, the one that stands out most.
 */
export function standOut(colors: Rgb[], squares: Rgb[], seesRed = true): Rgb[] {
  const board = squares.map(toLab);
  const chosen: Lab[] = [];
  return colors.map((color) => {
    const [lightness, red, yellow] = toLab(color);
    let best = { room: -Infinity, change: 0, lab: toLab(color), rgb: color };
    for (const lighter of LIGHTNESS) {
      for (const turn of TURNS) {
        for (const strength of [1, 0.8, 0.6]) {
          const [cos, sin] = [Math.cos((turn * Math.PI) / 180), Math.sin((turn * Math.PI) / 180)];
          const lab: Lab = [
            lightness + lighter,
            strength * (red * cos - yellow * sin),
            strength * (red * sin + yellow * cos),
          ];
          const rgb = toRgb(lab);
          if (!rgb) continue;
          const room = Math.min(
            0,
            ...board.map((square) => distance(lab, square, seesRed) - FROM_BOARD),
            ...chosen.map((other) => distance(lab, other, seesRed) - FROM_EACH_OTHER),
          );
          const change = distance(lab, toLab(color), true) + Math.abs(turn) / 200;
          if (room > best.room || (room === best.room && change < best.change)) {
            best = { room, change, lab, rgb };
          }
        }
      }
    }
    chosen.push(best.lab);
    return best.rgb;
  });
}
