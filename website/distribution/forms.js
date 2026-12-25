// @ts-check
// The pictures of one day. At the right the slab, as everywhere: all bitcoin, its pieces from the floor up. Left of it, as tall, the same pieces seen another way.
import { grip } from "./grip.js";
import { AXIS, TOP, below, edge, laid, make, placed, put, slabWords, write } from "./look.js";
import { amount, dollars, eras, long, parts, tiles } from "./words.js";

/** @typedef {import("./data.js").Edges} Edges @typedef {import("./cuts.js").Cut} Cut @typedef {import("./look.js").View} View @typedef {import("./look.js").Moment} Moment */
/** What is drawn, back to front, and which piece a press on it means. @typedef {{ d: string, fill: string, j?: number, box?: number[] }} Shape */
/** `end`: it ends at `x` instead of starting there. @typedef {{ text: string, x: number, y: number, fill?: string, bold?: boolean, end?: boolean, middle?: boolean }} Label */
/** @typedef {{ cut: Cut, edges: Edges, price: number, now: boolean, view: View, w: number, h: number, edge: number, pieces: ReturnType<typeof parts>, year: number, under: number }} Given the picture's own room is `w` by `h` */

const GAP = 3, RED = "light-dark(#d5342d, #df463e)", GREEN = "light-dark(#2fa866, #3bb571)", GROUND = "var(--ground)", INK = "var(--ink)", MARK = "var(--mark)";
const box = (/** @type {number} */ x0, /** @type {number} */ y0, /** @type {number} */ x1, /** @type {number} */ y1) => x1 > x0 && y1 > y0 ? `M${x0} ${y0}H${x1}V${y1}H${x0}Z` : "";
const line = (/** @type {number[][]} */ points) => `M${points.map((p) => p.map((v) => v.toFixed(1)).join(" ")).join("L")}Z`;

/** Each draws in a room of its own, `w` by `h`, from its top left. Labels under the floor stand in the row of the years. @type {Record<string, (given: Given) => { shapes: Shape[], labels: Label[] }>} */
const FORMS = {
  /** As many tiles as there are addresses for each that holds a bitcoin or more. */
  tiles({ cut, edges: { few }, w, h, year }) {
    const n = few[4] ? tiles(few) : 0, all = few[4] || 1, shapes = /** @type {Shape[]} */ ([]); if (!n) return { shapes, labels: [] };
    const each = Math.sqrt(w * h / n), columns = Math.max(1, Math.round(w / each)), rows = Math.ceil(n / columns), a = w / columns, b = h / rows;
    const ends = few.slice(0, 3).map((v) => Math.round(v / all * n)); // (The last tile is the one that holds a bitcoin; the others from the smallest up, as in the slab.)
    for (let k = 0; k < n; k++) {
      const before = ends.findIndex((end) => k < end), j = k === n - 1 ? 4 : before < 0 ? 3 : before, x = k % columns * a, y = (rows - 1 - Math.floor(k / columns)) * b;
      shapes.push({ d: box(x + (x ? GAP / 2 : 0), y + (y ? GAP / 2 : 0), x + a - GAP / 2, y + b - (k < columns ? 0 : GAP / 2)), fill: cut.parts[j].color, j, box: [x, y, x + a, y + b] });
    }
    const [x, y] = /** @type {number[]} */ (shapes[n - 1].box); if (n > 1) shapes.push({ d: `${box(x + GAP / 2 - 2, y + GAP / 2 - 2, x + a - GAP / 2 + 2, y + b - GAP / 2 + 2)}${box(x + GAP / 2 + 1, y + GAP / 2 + 1, x + a - GAP / 2 - 1, y + b - GAP / 2 - 1)}`, fill: INK });
    return { shapes, labels: w - x - a > year * 4.3 ? [{ text: "1 bitcoin or more", x: x + a + 8, y: y + b / 2 + 5, fill: INK, bold: true }] : [] };
  },

  /** All there will ever be, 21 million: every four years make half of what is left. */
  halves({ cut, edges: { come }, w, h, year }) {
    const made = eras(come[0]), shapes = /** @type {Shape[]} */ ([]), labels = /** @type {Label[]} */ ([]), rest = cut.parts[cut.parts.length - 1].color; let [x0, y0, x1, y1] = [0, 0, w, h];
    for (let k = 0; k < 9; k++) {
      const aside = k % 2 === 0, [a, b, c, d] = aside ? [x0, y0, (x0 + x1) / 2, y1] : [x0, (y0 + y1) / 2, x1, y1], filled = Math.min(1, (made[k] ?? 0) / (105e5 / 2 ** k)), near = aside ? c : b;
      const s = [a + (x0 > 0 ? GAP / 2 : 0), b + (aside ? (y0 > 0 ? 0 : 0) : GAP / 2), c - (aside ? GAP / 2 : 0), d - (y1 < h ? GAP / 2 : 0)], full = s[3] - s[1], top = s[3] - full * filled;
      shapes.push({ d: box(s[0], s[1], s[2], s[3]), fill: rest, j: made.length, box: s }); if (filled) shapes.push({ d: box(s[0], top, s[2], s[3]), fill: cut.parts[k].color, j: k, box: [s[0], top, s[2], s[3]] });
      if (s[2] - s[0] > year * 2.2 && full > 44 && filled > .5) labels.push({ text: `${50 / 2 ** k} a block`, x: s[0] + 10, y: top + 22, fill: cut.parts[k].ink, bold: true });
      if (aside) x0 = near; else y1 = near;
    }
    shapes.push({ d: box(x0 + GAP / 2, y0, x1, y1 - GAP / 2), fill: rest, j: made.length });
    return { shapes, labels };
  },

  /** Each row as tall as its bitcoin, colored as far as its part goes, which it says where it is high enough. */
  rows({ cut, w, h, edge, pieces, year, under }) {
    const { on, off, left, right, says, ink, rest = INK } = /** @type {import("./cuts.js").Rows} */ (cut.rows), shapes = /** @type {Shape[]} */ ([]), labels = /** @type {Label[]} */ ([]), wide = (/** @type {string} */ s) => s.length * year / 3.6; let low = h;
    pieces.forEach(({ high: at, part }, j) => {
      const high = h - at * h, y0 = high + (j < pieces.length - 1 ? GAP / 2 : 0), y1 = low - (j ? GAP / 2 : 0), x = (part?.n ?? 0) / 100 * w; low = high; if (y1 <= y0) return;
      shapes.push({ d: box(0, y0, x, y1), fill: on, j, box: [0, y0, w, y1] }, { d: box(x, y0, w, y1), fill: off, j });
      const text = `${part?.share} ${says}`, inside = x > edge + wide(text) + 6; if (y1 - y0 > 17) labels.push({ text, x: inside ? edge : Math.max(edge, x + 8), y: Math.min(y0 + 21, (y0 + y1) / 2 + 5), fill: inside ? ink : rest, bold: true }); // (On its part, or beside a short one.)
    });
    return { shapes, labels: [...labels, { text: left, x: edge, y: h + 31 }, ...(edge + (left.length + right.length) * year / 4 + 12 < under ? [{ text: right, x: Math.min(w - 10, under), y: h + 31, end: true }] : [])] };
  },

  /** A hundred squares, one for each percent, from the floor up. */
  squares({ cut, w, h, pieces }) {
    const of = pieces.flatMap(({ n }, j) => Array(n).fill(j)), a = w / 10, b = h / 10;
    return { labels: [], shapes: of.map((j, k) => { const x = k % 10 * a, y = (9 - Math.floor(k / 10)) * b; return { d: box(x + (x ? GAP / 2 : 0), y + (y ? GAP / 2 : 0), x + a - GAP / 2, y + b - (k < 10 ? 0 : GAP / 2)), fill: cut.parts[j].color, j, box: [x, y, x + a, y + b] }; }) };
  },

  /** A bar for each step of loss, under today's price, and of gain, above it. */
  bars({ cut, edges: { steps }, price, now, w, h }) {
    const own = steps.map((v, k) => v - (steps[k - 1] ?? 0)), most = Math.max(...own) || 1, b = h / own.length, line = h - 10 * b;
    return { shapes: [...own.map((v, k) => ({ d: box(0, h - (k + 1) * b + 1, v / most * w * .94, h - k * b - 1), fill: cut.bands[k].color, j: cut.parts.findIndex(({ end }) => k <= end), box: [0, h - (k + 1) * b, w, h - k * b] })), { d: box(0, line - 1, w, line + 1), fill: INK }],
      labels: [{ text: `${dollars(price)} ${now ? "today" : "that day"}`, x: w - 8, y: Math.max(own[8], own[9]) < Math.max(own[10], own[11]) ? line + 18 : line - 7, end: true, fill: INK, bold: true }] }; // (On the side where the bars are shorter.)
  },

  /** Two sides, each as wide as its bitcoin, each cut at how much of it is at a loss. */
  square({ cut, edges: { both: [a, b, c, d] }, w, h, edge, year }) {
    const x = b / (d || 1) * w, shapes = /** @type {Shape[]} */ ([]), labels = /** @type {Label[]} */ ([]);
    for (const [x0, x1, loss, all, j, name] of /** @type {[number, number, number, number, number, string][]} */ ([[0, x, a, b, 0, "Long term"], [x, w, c - b, d - b, 2, "Short term"]])) {
      if (x1 - x0 < 2) continue; const share = loss / all, y = h - share * h, l = x0 ? x0 + GAP / 2 : 0, r = x1 < w ? x1 - GAP / 2 : x1, at = x0 ? l + 10 : edge;
      shapes.push({ d: box(l, y, r, h), fill: cut.parts[j].color, j, box: [x0, y, x1, h] }, { d: box(l, 0, r, y - GAP), fill: cut.parts[j + 1].color, j: j + 1, box: [x0, 0, x1, y] });
      if (r - l > 44) { if (h - y > 30) labels.push({ text: `${Math.round(share * 100)}%`, x: at, y: Math.max(y + 22, 42), fill: cut.parts[j].ink, bold: true }); if (y > 50) labels.push({ text: `${100 - Math.round(share * 100)}%`, x: at, y: 42, fill: cut.parts[j + 1].ink, bold: true }); }
      if (r - l > year * 2 + 10) labels.push({ text: name, x: at, y: 22, fill: cut.parts[y > 20 ? j + 1 : j].ink });
    }
    return { shapes, labels };
  },

  /** All bitcoin from the cheapest up, each reaching as far as its price when it last moved. */
  costs({ edges: { prices }, price, now, w, h, edge, year, under }) {
    if (!price) return { shapes: [], labels: [] };
    const top = Math.max(price, prices[20]), n = prices.length - 1, X = (/** @type {number} */ v) => v / top * w, Y = (/** @type {number} */ k) => h - k / n * h, x = X(price); let cross = n;
    for (let k = 1; k <= n; k++) if (prices[k] > price && cross === n && prices[k - 1] <= price) cross = k - 1 + (price - prices[k - 1]) / (prices[k] - prices[k - 1]);
    const side = (/** @type {number} */ from, /** @type {number} */ to) => { const at = prices.map((v, k) => [X(v), Y(k), k]).filter(([, , k]) => k > from && k < to), edgeOf = (/** @type {number} */ k) => k === cross && cross < n ? x : X(prices[k]); return line([[0, Y(from)], [edgeOf(from), Y(from)], ...at.map(([a, b]) => [a, b]), [edgeOf(to), Y(to)], [0, Y(to)]]); };
    const beside = (/** @type {string} */ text) => x + text.length * year / 4 + 8 < w, full = `${dollars(price)} ${now ? "today" : "that day"}`, words = beside(full) ? full : dollars(price), right = beside(words); const step = [1, 2, 5].map((s) => s * 10 ** Math.floor(Math.log10(top))).findLast((s) => top / s >= 1 && s / top * w > year * 2.4) ?? 0;
    const marks = []; for (let v = 0; step && v <= top; v += step) if (X(v) + year * 1.2 < Math.min(w, under)) marks.push(v);
    return { shapes: [{ d: side(0, cross), fill: GREEN }, ...(cross < n ? [{ d: side(cross, n), fill: RED }] : []), { d: box(x - 1, -14, x + 1, h), fill: INK }, ...marks.map((v) => ({ d: box(Math.round(X(v)), h + 6, Math.round(X(v)) + 1, h + 12), fill: MARK }))],
      labels: [{ text: words, x: right ? x + 7 : x - 7, y: h - 12, end: !right, fill: INK, bold: true }, ...marks.map((v) => ({ text: v ? dollars(v).replace(".00", "") : "$0", x: v ? X(v) : edge, y: h + 31, middle: !!v }))] };
  },

  /** How many pieces there are of each size, and how much of all bitcoin lies in them. */
  flows({ cut, edges: { pieces: counts }, w, h, edge, pieces, year, under }) {
    const all = counts[4] || 1, a = w * .42, shapes = /** @type {Shape[]} */ ([]), labels = /** @type {Label[]} */ ([]); let l = h, r = h;
    cut.parts.forEach(({ color, ink }, j) => { const L = h - counts[j] / all * h, R = h - pieces[j].high * h, share = Math.round((counts[j] - (counts[j - 1] ?? 0)) / all * 100);
      shapes.push({ d: line([[0, L], [a, L], [w, R], [w, r + .5], [a, l + .5], [0, l + .5]]), fill: color, j, box: [0, L, a, l] });
      if (l - L > 26) labels.push({ text: `${share}%`, x: edge, y: Math.min(L + 24, (L + l) / 2 + 6), fill: ink, bold: true }); l = L; r = R; });
    const n = long(all, "bitcoin"), text = [`${n} pieces`, n].find((s) => edge + s.length * year / 4 < under); return { shapes, labels: text ? [...labels, { text, x: edge, y: h + 31 }] : labels };
  },
};

/**
 * @param {HTMLElement} el
 * @param {Cut} cut
 * @param {import("./data.js").History} history
 * @param {import("./days.js").Days} days
 * @param {(piece: number) => void} pressed
 */
export function form(el, cut, history, days, pressed) {
  const under = /** @type {Element} */ (el.querySelector("svg.under")), over = /** @type {Element} */ (el.querySelector("svg.over")), slab = /** @type {HTMLElement} */ (el.querySelector(".slab")), pieces = slabWords(el), control = grip(el, days);
  const back = make("g", under, { transform: `translate(0 ${TOP})` }), front = make("g", over, { transform: `translate(0 ${TOP})` }), stack = make("g", under);
  let size = placed(el), W = 0, H = 0; /** @type {Shape[]} */ let drawn = [];
  slab.removeAttribute("role"); slab.removeAttribute("tabindex"); slab.removeAttribute("aria-label");
  /** @param {Element} group @param {string} tag @param {number} n */
  const fill = (group, tag, n) => { while (group.children.length < n) make(tag, group, { "fill-rule": "evenodd" }); while (group.children.length > n) group.lastElementChild?.remove(); return [...group.children]; };

  /** @param {number} _ @param {Moment} moment */
  function draw(_, moment) {
    if (!H) return false;
    const view = moment.t < .5 ? moment.from : moment.to, shown = days.shown, reading = history.at(cut.table, view.m, shown), F = size.slab, w = W - F, h = H - AXIS - TOP, floor = H - AXIS, now = shown === days.last; if (!reading) return false; // (Until that day's figures are here it stays whole on the one it shows.)
    slab.style.translate = `${w + GAP}px 0`; slab.style.width = `${F - GAP}px`; const free = control.draw(w + F / 2, W, 1, TOP + 4 - H), under = (free.today?.[0] ?? free.from) - 12; // (Up to where the row under the picture is free.)
    const { edges, price } = reading, own = parts(cut, edges), none = !edges.all[0] || cut.priced && !price || !edges[cut.table].at(-1);
    const { shapes, labels } = none ? { shapes: [], labels: [] } : FORMS[/** @type {string} */ (cut.form)]({ cut, edges, price, now, view, w, h, edge: size.wide ? 32 : 16, pieces: own, year: size.year, under }); drawn = shapes;
    fill(back, "path", shapes.length).forEach((e, k) => { put(e, { d: shapes[k].d }); /** @type {SVGElement} */ (e).style.fill = shapes[k].fill; });
    fill(front, "text", labels.length).forEach((e, k) => { const { text, x, y, fill = MARK, bold, end, middle } = labels[k]; put(e, { x, y, "text-anchor": end ? "end" : middle ? "middle" : "start", class: bold ? "bold" : "" }); /** @type {SVGElement} */ (e).style.fill = fill; write(e, text); });
    const last = own.length - 1, faces = none ? [] : own.map(({ name, share, value, high }, j) => { const p = cut.form === "halves" && j === last ? cut.parts[cut.parts.length - 1] : cut.parts[j]; return { name: name ?? p.name, share, amount: cut.form === "costs" ? /** @type {[string, string]} */ (["", ""]) : amount(value, view.m), ink: p.ink, color: p.color, there: value > 0, low: floor - (j ? own[j - 1].high : 0) * h, high: floor - high * h }; });
    const stood = laid(faces, size, floor), lined = cut.form === "rows" || cut.form === "costs", x = w + GAP, shapesOf = faces.toReversed().flatMap(({ high, color }, k) => [{ d: below(x, W, high, stood.to(high), floor), fill: color, line: "none" }, ...(lined && k ? [{ d: edge(x, W, high, stood.to(high)), fill: "none", line: GROUND }] : [])]); // (One gray for all: only a line of ground tells its pieces apart.)
    fill(stack, "path", shapesOf.length).forEach((e, k) => { const { d, fill, line } = shapesOf[k]; put(e, { d, "stroke-width": GAP }); /** @type {SVGElement} */ (e).style.cssText = `fill: ${fill}; stroke: ${line}`; });
    if (none) pieces.none(cut.priced && edges.all[0] ? "No price yet" : "None yet", floor); else pieces.letter(stood);
    pieces.frame(moment.piece, w + GAP, W);
    return false;
  }
  el.addEventListener("click", (e) => {
    if (/** @type {Element} */ (e.target).closest(".grip, .today")) return;
    const at = el.getBoundingClientRect(), x = e.clientX - at.left, y = e.clientY - at.top;
    const j = x > W - size.slab ? pieces.at(y) : drawn.findLast(({ box }) => box && x >= box[0] && x <= box[2] && y - TOP >= box[1] && y - TOP <= box[3])?.j ?? -1;
    if (j >= 0) pressed(j);
  });
  return {
    draw, worst() {},
    room() { const was = `${W} ${H}`; size = placed(el); W = size.W; H = size.H; return was !== `${W} ${H}`; },
    /** @param {string} text */ describe(text) { el.role = "group"; el.ariaLabel = text; },
  };
}
