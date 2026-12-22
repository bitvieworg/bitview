// @ts-check
// Every line on its string, hung from Bitcoin's price: the closer it stayed, the shorter. A finger slides across them, or
// takes the grip under them; the string it is on is the line lit in the chart.
import { fullName } from "./study.js";
import { SMALL, drawnIn, el, grip, ord } from "./parts.js";

/** @param {HTMLElement} box @param {{ placed: { row: any, rank: number }[], known: string[], choose: (k: number, keep?: boolean) => void }} o */
export function stringsIn(box, { placed, known, choose }) {
  const N = placed.length, thumb = grip("The line lit in the chart, closest first"), deepest = Math.sqrt(placed[N - 1].row.score), GUTTER = 20, TOP = SMALL + 10;
  let lit = 0, lane = 1, on = /** @type {Element | null} */ (null), svg = /** @type {Element | null} */ (null), Y = (/** @type {number} */ _s) => 0;
  /** The names written on the picture, each a way to its string. */
  let names = /** @type {{ k: number, x0: number, x1: number, y: number }[]} */ ([]);
  thumb.setAttribute("aria-valuemin", "1"), thumb.setAttribute("aria-valuemax", String(N));
  box.append(thumb);
  const FOOT = thumb.offsetHeight + 14;
  const X = (/** @type {number} */ k) => (k + 0.5) * lane;
  const string = (/** @type {number} */ k, /** @type {number} */ width, /** @type {number} */ r, cls = "") => { const g = el("g", { class: cls }), x = X(k), y = Y(placed[k].row.score); g.append(el("line", { x1: x, x2: x, y1: TOP, y2: y, "stroke-width": width }), el("circle", { cx: x, cy: y, r })); return g; };
  function light(/** @type {number} */ k) {
    lit = Math.max(0, k);
    on?.remove();
    if (lit) {
      on = string(lit, Math.min(5, Math.max(3, lane * 0.4)), Math.min(8, lane * 1.1), "on");
      svg?.append(on);
    }
    const words = ord(placed[lit].rank);
    if (thumb.firstChild) thumb.firstChild.textContent = words;
    thumb.setAttribute("aria-valuenow", String(lit + 1)), thumb.setAttribute("aria-valuetext", `${words}, ${fullName(placed[lit].row)}`);
    const half = thumb.offsetWidth / 2;
    thumb.style.transform = `translateX(${Math.round(Math.min(Math.max(X(lit) - half, 0), box.clientWidth - 8 - 2 * half))}px)`;
  }
  drawnIn(box, () => {
    const W = box.clientWidth, H = box.clientHeight - FOOT;
    if (!W || H < 40) return;
    (lane = (W - GUTTER) / N), (Y = (s) => TOP + (Math.sqrt(s) / deepest) * (H - TOP - 8));
    const next = el("svg", { viewBox: `0 0 ${W} ${box.clientHeight}`, "aria-hidden": "true" }), right = N * lane;
    placed.forEach((_, k) => next.append(string(k, Math.max(1, Math.min(2.5, lane * 0.22)), Math.min(5, lane * 0.4), known.includes(placed[k].row.id) ? "known" : "")));
    next.append(string(0, Math.min(5, Math.max(3, lane * 0.4)), Math.min(8, lane * 1.1), "first"));
    // The names people come with, level, each under its string, in the room the shorter strings leave.
    names = [];
    let floor = 0;
    placed.forEach(({ row, rank }, k) => {
      if (!known.includes(row.id)) return;
      const x = X(k), text = `${fullName(row)}, ${ord(rank)}`, w = text.length * 0.55 * SMALL, y = (floor = Math.max(floor + SMALL + 10, Y(row.score) + 34));
      if (y > H) return;
      const x1 = Math.max(x - 6, w);
      next.append(el("line", { class: "lead", x1: x, x2: x, y1: Y(row.score) + 5, y2: x1 > x ? y - 13 : y }), el("text", { x: x1, y, "text-anchor": "end", class: "t-ink name" }, text));
      names.push({ k, x0: x1 - w, x1, y });
    });
    next.append(el("line", { class: "price", x1: 0, x2: right, y1: TOP, y2: TOP, "stroke-width": 3 }), el("text", { x: 0, y: SMALL - 1, class: "t-ink" }, "Bitcoin's price"), el("text", { x: right, y: SMALL - 1, "text-anchor": "end" }, "Shorter is closer"));
    svg?.remove(), (svg = next), box.prepend(next), light(lit);
  });

  const at = (/** @type {PointerEvent} */ e) => { const r = box.getBoundingClientRect(), x = e.clientX - r.left, y = e.clientY - r.top, name = names.find((n) => x >= n.x0 && x <= n.x1 && Math.abs(y - n.y + 4) < 11); return name?.k ?? Math.max(0, Math.min(N - 1, Math.floor(x / lane))); };
  // (A finger that sets off down the page scrolls it, so a press picks once it slides or lifts; a pointer picks where it is.)
  let down = false, slid = false;
  box.addEventListener("pointerdown", (e) => { if (!e.button) (down = true), (slid = thumb.contains(/** @type {Node} */ (e.target))), box.setPointerCapture(e.pointerId); });
  box.addEventListener("pointermove", (e) => { if (down) (slid = true), choose(Math.max(0, Math.min(N - 1, Math.floor((e.clientX - box.getBoundingClientRect().left) / lane))), false); });
  box.addEventListener("pointerup", (e) => { if (down) choose(slid ? lit : at(e)); down = false; });
  box.addEventListener("pointercancel", () => ((down = false), choose(lit)));
  thumb.addEventListener("keydown", (e) => { const to = { ArrowRight: lit + 1, ArrowUp: lit + 1, ArrowLeft: lit - 1, ArrowDown: lit - 1, Home: 0, End: N - 1, PageUp: lit + 10, PageDown: lit - 10 }[e.key]; if (to !== undefined) e.preventDefault(), choose(Math.max(0, Math.min(N - 1, to))); });
  return { light };
}
