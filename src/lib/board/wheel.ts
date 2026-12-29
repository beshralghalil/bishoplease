/** A turn of the wheel has more, in pixels. A touchpad sends it in many small parts. */
const STEP = 40;
/** Some mice count lines instead. */
const LINE = 20;
/** After this pause a new turn begins, in milliseconds. */
const PAUSE = 200;

type Turn = Pick<WheelEvent, 'deltaY' | 'deltaMode' | 'timeStamp'>;

/** Makes steps out of scrolling: 1 is forward, -1 is back, 0 is not enough yet. */
export function wheelSteps(): (event: Turn) => 1 | -1 | 0 {
  let sum = 0;
  let last = -Infinity;
  return ({ deltaY, deltaMode, timeStamp }) => {
    if (timeStamp - last > PAUSE || Math.sign(deltaY) !== Math.sign(sum)) sum = 0;
    last = timeStamp;
    sum += deltaMode ? deltaY * LINE : deltaY;
    if (Math.abs(sum) < STEP) return 0;
    const step = sum > 0 ? 1 : -1;
    sum = 0;
    return step;
  };
}
