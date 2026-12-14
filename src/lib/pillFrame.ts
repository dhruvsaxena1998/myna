// What the pill page reports to Rust in one `pill_frame` message: the rects of the elements it draws, measured in
// layout coordinates, and a reporter that sends at most one message per animation frame (#517).
// Knows nothing of the component it measures: it takes elements, and has no selector, no Svelte and no Tauri import.

export type Rect = [x: number, y: number, w: number, h: number];
export type Glass = { x: number; y: number; w: number; h: number; radius: number; shown: boolean };
export type Frame = { hits: Rect[]; glass: Glass[] };

/** A click rect: the element's place in the window in whole points, from its offsets summed up to the window.
 *  Never `getBoundingClientRect`: a slide moves that, and it doesn't move the offsets. */
export function rect(el: HTMLElement): Rect {
  let x = 0, y = 0;
  for (let e: HTMLElement | null = el; e; e = e.offsetParent as HTMLElement | null) (x += e.offsetLeft), (y += e.offsetTop);
  return [x, y, el.offsetWidth, el.offsetHeight];
}

/** A glass rect: the element's `getBoundingClientRect` with the `translate` that `slides` has now taken out of
 *  `x` and `y`, fractions kept. A rect in whole points leaves a line of glass beside the pill. */
export function glassRect(el: HTMLElement, slides: HTMLElement): Rect {
  const r = el.getBoundingClientRect();
  const [dx, dy] = getComputedStyle(slides).translate.split(" ").map(parseFloat); // "none" parses to NaN, taken as 0 below
  return [r.x - (dx || 0), r.y - (dy || 0), r.width, r.height];
}

/** `request()` asks for a send. The first request of an animation frame schedules one callback; in it `measure()` runs
 *  after the DOM has settled, and `send` gets the frame when it differs from the last one sent or a request asked to `force`. */
export function reporter(measure: () => Frame, send: (frame: Frame) => void) {
  let pending = false, forced = false, last = "";
  return {
    request(force = false) {
      forced ||= force;
      if (pending) return;
      pending = true;
      requestAnimationFrame(() => {
        pending = false;
        const frame = measure(), json = JSON.stringify(frame);
        if (json === last && !forced) return;
        (last = json), (forced = false);
        send(frame);
      });
    },
  };
}
