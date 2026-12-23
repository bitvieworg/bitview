// @ts-check
// A finger drawn sideways across a picture; up and down stays the page's own scroll (the picture's `touch-action: pan-y`). A tap is a tap.

/** @param {HTMLElement} el @param {{ slide: (x: number, first: boolean) => void, tap: (x: number, y: number) => void }} on places in the element */
export function finger(el, { slide, tap }) {
  /** @type {{ id: number, x: number, y: number, sliding: boolean } | null} */ let down = null;
  const place = (/** @type {PointerEvent} */ e) => { const r = el.getBoundingClientRect(); return [e.clientX - r.left, e.clientY - r.top]; };
  el.onpointerdown = (e) => { if (!down && e.button === 0) { const [x, y] = place(e); down = { id: e.pointerId, x, y, sliding: false }; } };
  el.onpointermove = (e) => {
    if (down?.id !== e.pointerId) return;
    if (!e.buttons) return void (down = null); // let go outside the picture
    const [x, y] = place(e), first = !down.sliding;
    if (first) { if (Math.abs(x - down.x) < 5 || Math.abs(x - down.x) < Math.abs(y - down.y)) return; down.sliding = true; el.setPointerCapture(e.pointerId); }
    slide(x, first);
  };
  el.onpointerup = (e) => {
    if (down?.id !== e.pointerId) return;
    const { sliding, x, y } = down; down = null;
    const [px, py] = place(e); if (!sliding && Math.hypot(px - x, py - y) < 10) tap(px, py);
  };
  el.onpointercancel = (e) => { if (down?.id === e.pointerId) down = null; };
}
