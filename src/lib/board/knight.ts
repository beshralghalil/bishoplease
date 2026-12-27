type Point = [number, number];

const LENGTH = Math.hypot(1, 2);

/**
 * The corners of an arrow that goes like a knight, the long way first. Nothing for other arrows.
 * In squares. Arrows stop a little before the middle of the last square.
 */
export function bend(from: Point, to: Point): Point[] | undefined {
  const [across, down] = [to[0] - from[0], to[1] - from[1]];
  const gap = LENGTH - Math.hypot(across, down);
  const [short, long] = [Math.abs(across), Math.abs(down)].sort((a, b) => a - b) as Point;
  if (Math.abs(long - 2 * short) > 0.01 || gap < -0.01 || gap > 0.5) return undefined;
  const [x, y] = [Math.sign(across), Math.sign(down)];
  return Math.abs(across) > Math.abs(down)
    ? [from, [from[0] + 2 * x, from[1]], [from[0] + 2 * x, from[1] + y * (1 - gap)]]
    : [from, [from[0], from[1] + 2 * y], [from[0] + x * (1 - gap), from[1] + 2 * y]];
}

/** The board library only draws straight arrows. */
export function bendArrows(shapes: Element) {
  for (const line of shapes.querySelectorAll('line')) {
    const [x1 = 0, y1 = 0, x2 = 0, y2 = 0] = ['x1', 'y1', 'x2', 'y2'].map((name) =>
      Number(line.getAttribute(name)),
    );
    const points = bend([x1, y1], [x2, y2]);
    if (!points) continue;
    const bent = document.createElementNS('http://www.w3.org/2000/svg', 'polyline');
    for (const { name, value } of line.attributes) bent.setAttribute(name, value);
    bent.setAttribute('points', points.join(' '));
    bent.setAttribute('fill', 'none');
    bent.setAttribute('stroke-linejoin', 'round');
    line.replaceWith(bent);
  }
}
