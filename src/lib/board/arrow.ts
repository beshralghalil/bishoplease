type Point = [number, number];

/** In squares. */
const START = 0.36;
const WIDTH = 0.21;
const HEAD = { length: 0.36, width: 0.52 };

const along = ([x, y]: Point, [dx, dy]: Point, by: number): Point => [x + dx * by, y + dy * by];

/** The outline of an arrow between the middles of two squares. A knight's goes the long way first. */
export function outline(from: Point, to: Point): Point[] {
  const [across, down] = [to[0] - from[0], to[1] - from[1]];
  const isKnight = Math.abs(across * down) === 2;
  const corner: Point = Math.abs(across) > Math.abs(down) ? [to[0], from[1]] : [from[0], to[1]];
  const first = direction(from, isKnight ? corner : to);
  const last = isKnight ? direction(corner, to) : first;
  const [start, neck] = [along(from, first, START), along(to, last, -HEAD.length)];
  const side = (half: 1 | -1): Point[] => {
    const [out, turned] = [aside(first), aside(last)];
    const shaft = (half * WIDTH) / 2;
    return [
      along(start, out, shaft),
      ...(isKnight ? [along(along(corner, out, shaft), turned, shaft)] : []),
      along(neck, turned, shaft),
      along(neck, turned, (half * HEAD.width) / 2),
    ];
  };
  return [...side(1), to, ...side(-1).reverse()];
}

function direction(from: Point, to: Point): Point {
  const [x, y] = [to[0] - from[0], to[1] - from[1]];
  return [x / Math.hypot(x, y), y / Math.hypot(x, y)];
}

const aside = ([x, y]: Point): Point => [-y, x];

/** The middle of the square a point is in. The board goes from -4 to 4. */
const middle = (value: number) => Math.floor(value) + 0.5;

/** The board library draws lines that start on the piece and end a little too early. */
export function drawArrows(shapes: Element) {
  for (const line of shapes.querySelectorAll('line')) {
    const at = (name: string) => middle(Number(line.getAttribute(name)));
    const arrow = document.createElementNS('http://www.w3.org/2000/svg', 'polygon');
    arrow.setAttribute('points', outline([at('x1'), at('y1')], [at('x2'), at('y2')]).join(' '));
    arrow.setAttribute('fill', line.getAttribute('stroke') ?? '');
    arrow.setAttribute('opacity', line.getAttribute('opacity') ?? '');
    line.replaceWith(arrow);
  }
}
