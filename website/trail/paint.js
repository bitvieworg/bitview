// @ts-check
// Paints the land: the years behind, the day in front of them, its outline and the price.
import { PRICE, PRICE_UNDER, ageColor, inks, landColor } from "./inks.js";
import { FIRST, binOf, place } from "./land.js";
import { clamp } from "./words.js";

/** @typedef {import("./land.js").Frame} Frame */
/** @typedef {import("./land.js").Layout} Layout */
/** @typedef {import("./land.js").Row} Row */
/** @typedef {CanvasRenderingContext2D} Pen */
/** @typedef {{ x: number, y: number }} Point */
/** @typedef {Point & { height: number }} Corner */

/** How far the past fades, seen flat and in depth. */
const FADE = { "2d": 0.5, "3d": 0.75 };
/** The weeks of the past kept as one picture: large ones, few enough for a phone, then small ones, so a frame draws few weeks of its own. */
const LARGE = 64, SMALL = 8;

/** What the land was last painted from. @type {unknown[]} */
let painted = [];
/** Paints the land where it has changed: the price and what is asked of it lie over it, on the lettering's own canvas. */
export function paint(/** @type {Pen} */ pen, /** @type {Frame} */ frame) {
  const { layout, row, all, day, reach, past, from, choice, together = [] } = frame;
  const its = [lookOf(frame), pen.canvas.width, pen.canvas.height, day, row, row.drawnFor, all, reach, from, past.length, choice.past, ...together.map(({ coins }) => coins)];
  if (its.length === painted.length && its.every((value, i) => value === painted[i])) return;
  painted = its;
  pen.clearRect(0, 0, pen.canvas.width, pen.canvas.height);
  if (layout.flat) standPosts(pen, layout), choice.past === "on" && flatPast(pen, frame);
  else deepPast(pen, frame);
  // (A day whose coins aren't here yet stands where it is, on the nearest week's.)
  wall(pen, layout, day, row, layout.flat ? 1 : 0.82);
  if (frame.together) parts(pen, frame);
  if (all) outline(pen, frame, all, inks.reference, 3, 1.1, 0.82);
  outline(pen, frame, row, inks.line, 3.6, 1.4);
}

// ── The day ──

/** Lit from above: a face's colours from its top down. */
function faceFill(/** @type {Pen} */ pen, /** @type {number} */ tint, /** @type {number} */ light, /** @type {number} */ top, /** @type {number} */ foot, below = false, fade = 1) {
  const dim = Math.max(0.55, light * 0.62);
  if (Math.abs(foot - top) < 0.35) return landColor(tint, dim, fade, below);
  const fill = pen.createLinearGradient(0, top, 0, foot);
  fill.addColorStop(0, landColor(tint, light, fade, below));
  fill.addColorStop(0.32, landColor(tint, light + (dim - light) * 0.28, fade, below));
  fill.addColorStop(1, landColor(tint, dim, fade, below));
  return fill;
}
/** A day's face, a block a step, from the dearest: each covers the edge of the one behind it. */
function wall(/** @type {Pen} */ pen, /** @type {Layout} */ layout, /** @type {number} */ day, /** @type {Row} */ { heights, tints }, /** @type {number} */ light, fade = 1) {
  for (let bin = layout.bins - 1; bin >= 0; bin--) {
    const height = heights[bin];
    if (!height) continue;
    const a = place(layout, day, bin), b = place(layout, day, bin + 1), up = height * layout.tall, middle = (a.y + b.y) / 2;
    pen.beginPath();
    pen.moveTo(a.x, a.y - up);
    pen.lineTo(b.x, b.y - up);
    pen.lineTo(b.x, b.y);
    pen.lineTo(a.x, a.y);
    pen.closePath();
    pen.fillStyle = faceFill(pen, tints[bin], light, middle - up, middle, height < 0, fade);
    pen.fill();
  }
}
/** The steps along the top of a day's face. */
function steps(/** @type {Pen | Path2D} */ pen, /** @type {Layout} */ layout, /** @type {number} */ day, /** @type {Row} */ { heights }, from = 0, to = layout.bins) {
  for (let bin = from; bin < to; bin++) {
    const a = place(layout, day, bin, heights[bin]), b = place(layout, day, bin + 1, heights[bin]);
    pen.lineTo(a.x, a.y);
    pen.lineTo(b.x, b.y);
  }
}
/** Strokes the path twice: its edge first, then itself. */
function stroke(/** @type {Pen} */ pen, /** @type {string} */ edge, /** @type {number} */ wide, /** @type {string} */ color, /** @type {number} */ width) {
  pen.strokeStyle = edge;
  pen.lineWidth = wide;
  pen.stroke();
  pen.strokeStyle = color;
  pen.lineWidth = width;
  pen.stroke();
}
function outline(/** @type {Pen} */ pen, /** @type {Frame} */ { layout, day, reach }, /** @type {Row} */ row, /** @type {string} */ color, /** @type {number} */ wide, /** @type {number} */ width, alpha = 1) {
  pen.save();
  pen.lineJoin = pen.lineCap = "round";
  pen.globalAlpha = alpha;
  pen.beginPath();
  steps(pen, layout, day, row, 0, reach);
  stroke(pen, inks.halo, wide * layout.fine, color, width * layout.fine);
  pen.restore();
}
/** The ages shown together: at each price, the day's height shared among them, the newest at the foot. */
function parts(/** @type {Pen} */ pen, /** @type {Frame} */ { layout, day, row, choice, together }) {
  const { bins } = layout, amounts = /** @type {NonNullable<typeof together>} */ (together).map(({ coins }) => Float32Array.from({ length: bins }, (_, bin) => Math.abs(coins[choice.data][bin + 1] ?? 0)));
  const all = Float32Array.from({ length: bins }, (_, bin) => amounts.reduce((total, part) => total + part[bin], 0)), under = new Float32Array(bins);
  const at = (/** @type {number} */ bin, /** @type {number} */ edge) => place(layout, day, edge, all[bin] ? (row.heights[bin] * under[bin]) / all[bin] : 0);
  amounts.forEach((part, i) => {
    pen.beginPath();
    for (let bin = bins - 1; bin >= 0; bin--) for (const edge of [bin + 1, bin]) { const { x, y } = at(bin, edge); pen.lineTo(x, y); }
    for (let bin = 0; bin < bins; bin++) under[bin] += part[bin];
    for (let bin = 0; bin < bins; bin++) for (const edge of [bin, bin + 1]) { const { x, y } = at(bin, edge); pen.lineTo(x, y); }
    pen.closePath();
    pen.fillStyle = ageColor(/** @type {NonNullable<typeof together>} */ (together)[i].age);
    pen.fill();
  });
}
/** The price on the day: dashes up the face, a dot over it. */
export function priceMark(/** @type {Pen} */ pen, /** @type {Frame} */ { layout, day, row, price }) {
  const bin = binOf(price), { fine } = layout;
  if (bin < 0 || bin > layout.bins) return;
  const top = place(layout, day, bin, row.heights[Math.min(layout.bins - 1, Math.floor(bin))]), foot = place(layout, day, bin), lift = 6 * fine;
  pen.save();
  pen.lineCap = "round";
  pen.setLineDash([6 * fine, 4 * fine]);
  pen.beginPath();
  pen.moveTo(foot.x, layout.flat ? layout.floor : foot.y + 8 * fine);
  pen.lineTo(top.x, top.y);
  stroke(pen, inks.halo, 2.7 * fine, PRICE, 0.9 * fine);
  pen.setLineDash([]);
  pen.beginPath();
  pen.moveTo(top.x, top.y);
  pen.lineTo(top.x, top.y - lift);
  pen.globalAlpha = 0.52;
  pen.lineWidth = fine;
  pen.stroke();
  pen.globalAlpha = 1;
  pen.beginPath();
  pen.arc(top.x, top.y - lift, 4.3 * fine, 0, 7);
  pen.fillStyle = PRICE;
  pen.fill();
  pen.strokeStyle = inks.halo;
  pen.lineWidth = 1.35 * fine;
  pen.stroke();
  pen.restore();
}
/** Washes the ground between two steps of price, on the day's face. */
export function wash(/** @type {Pen} */ pen, /** @type {Frame} */ { layout, day, row }, /** @type {number} */ lo, /** @type {number} */ hi) {
  const from = clamp(lo - 1, 0, layout.bins), to = clamp(hi - 1, from, layout.bins);
  if (from === to) return;
  const a = place(layout, day, from), b = place(layout, day, to);
  pen.save();
  pen.lineJoin = "round";
  const shape = (/** @type {Pen | Path2D} */ on) => {
    on.moveTo(a.x, a.y);
    steps(on, layout, day, row, from, to);
    on.lineTo(b.x, b.y);
    on.closePath();
  };
  pen.beginPath();
  shape(pen);
  pen.fillStyle = inks.wash;
  pen.fill();
  // (Its outline stands round it: drawn over it, a narrow hill on a phone would keep nothing of its own colour.)
  const around = new Path2D();
  around.rect(-1e4, -1e4, 3e4, 3e4);
  shape(around);
  pen.clip(around, "evenodd");
  stroke(pen, inks.halo, 5.4 * layout.fine, inks.line, 1.8 * layout.fine);
  pen.restore();
}

// ── The years behind, in depth ──

/** A later day's side of the ground is darker the more it falls, and the further back it is. */
const light = (/** @type {number} */ from, /** @type {number} */ to, /** @type {number} */ depth) => clamp((0.96 + (to - from) * 0.38) * depth, 0.74, 1.14);
const depthOf = (/** @type {Layout} */ { last }, /** @type {number} */ day) => 0.86 + (0.14 * (day - FIRST)) / Math.max(1, last - FIRST);

/** Everything of the past but how far back it goes: pictures and shapes made for one stand while it does. */
const lookOf = (/** @type {Frame} */ { choice, most, layout }) => [choice.data, choice.mode, choice.weight, choice.cohort, most, inks.line, ...Object.values(layout)].join();

/** Pictures of the past, each at its place (the small ones' in the large one they are part of), and the shapes of the ground from one day to the next, by both. */
let made = { look: "", pictures: /** @type {Map<string, Picture>} */ (new Map()), ground: /** @type {WeakMap<Row, { next: Row, shapes: [fill: string, path: Path2D][] }>} */ (new WeakMap()) };
/** What it shows, in the screen's own pixels, from its canvas's corner. @typedef {{ week: number, canvas: HTMLCanvasElement, x: number, y: number, width: number, height: number, ratio: number }} Picture */

function deepPast(/** @type {Pen} */ pen, /** @type {Frame} */ frame) {
  const { layout, past, from, day } = frame, look = lookOf(frame);
  if (made.look !== look) made = { look, pictures: new Map(), ground: new WeakMap() };
  footprint(pen, layout, day);
  if (!past.length) return;
  wall(pen, layout, past[0].day, past[0], 0.7, FADE["3d"]);
  const rows = [...past, frame.row], last = past.length;
  for (let i = 0; i < last; ) {
    const week = from + i;
    const size = [LARGE, SMALL].find((size) => week % size === 0 && i + size < last), to = i + (size ?? 1);
    if (size) {
      const at = size === LARGE ? `${week}` : `small ${week % LARGE}`;
      let picture = made.pictures.get(at);
      if (picture?.week !== week) made.pictures.set(at, (picture = { week, ...pictureOf(pen, layout, rows[i].day, rows[to].day, picture?.canvas, (its) => strips(its, frame, rows, i, to)) }));
      const { canvas, x, y, width, height, ratio } = picture;
      pen.drawImage(canvas, 0, 0, width, height, x / ratio, y / ratio, width / ratio, height / ratio);
    } else strips(pen, frame, rows, i, to);
    i = to;
  }
}
/** The ground the land has covered by the day. */
function footprint(/** @type {Pen} */ pen, /** @type {Layout} */ layout, /** @type {number} */ day) {
  pen.save();
  pen.strokeStyle = inks.axis;
  pen.lineWidth = 1.1 * layout.fine;
  pen.lineJoin = "round";
  pen.beginPath();
  for (const { x, y } of [place(layout, FIRST, 0), place(layout, FIRST, layout.bins), place(layout, day, layout.bins), place(layout, day, 0)]) pen.lineTo(x, y);
  pen.closePath();
  pen.stroke();
  pen.restore();
}
/** Paints a stretch of days once, at the screen's own pixels, on the canvas of the picture it replaces: a new one for each would fill a phone's memory in one drag. */
function pictureOf(/** @type {Pen} */ pen, /** @type {Layout} */ layout, /** @type {number} */ from, /** @type {number} */ to, canvas = document.createElement("canvas"), /** @type {(pen: Pen) => void} */ draw) {
  const ratio = pen.getTransform().a, corners = [from - 7, to + 21].flatMap((day) => [0, layout.bins].flatMap((bin) => [-1.14, 1.14].map((height) => place(layout, day, bin, height)))), xs = corners.map(({ x }) => x), ys = corners.map(({ y }) => y);
  const left = Math.max(0, Math.floor((Math.min(...xs) - 6) * ratio)), top = Math.max(0, Math.floor((Math.min(...ys) - 6) * ratio)), right = Math.min(pen.canvas.width, Math.ceil((Math.max(...xs) + 6) * ratio)), foot = Math.min(pen.canvas.height, Math.ceil((Math.max(...ys) + 6) * ratio));
  const its = /** @type {Pen} */ (canvas.getContext("2d")), width = Math.max(1, right - left), height = Math.max(1, foot - top);
  clean(canvas, Math.max(canvas.width, width), Math.max(canvas.height, height));
  its.setTransform(ratio, 0, 0, ratio, -left, -top);
  draw(its);
  return { canvas, x: left, y: top, width, height, ratio };
}
/** A canvas of a size, with nothing on it: its pixels kept where it has that size. */
function clean(/** @type {HTMLCanvasElement} */ canvas, /** @type {number} */ width, /** @type {number} */ height) {
  if (canvas.width !== width || canvas.height !== height) (canvas.width = width), (canvas.height = height);
  const pen = /** @type {Pen} */ (canvas.getContext("2d"));
  pen.resetTransform();
  pen.clearRect(0, 0, width, height);
}

/** The land from day to day, oldest first: the ground between each two, its near side, a mesh over it and the price's trail. */
function strips(/** @type {Pen} */ pen, /** @type {Frame} */ frame, /** @type {Row[]} */ rows, /** @type {number} */ from, /** @type {number} */ to) {
  const { layout } = frame, { fine } = layout, week = (Math.hypot(layout.dayX, layout.dayY) * 7) / fine;
  // (Each runs a little into the next, or hairlines of sky show between them.)
  const over = clamp(0.72 / Math.max(week, 0.01), 0.6, 2.4) * 7;
  for (let i = from; i < to; i++) {
    const a = rows[i], b = rows[i + 1], dayB = i + 1 === rows.length - 1 ? frame.day : b.day, depth = depthOf(layout, a.day), kept = made.ground.get(a);
    let shapes = kept?.next === b && b.day === dayB ? kept.shapes : undefined;
    if (!shapes) {
      shapes = groundOf(frame, a, b, a.day, dayB + over, depth);
      if (b.day === dayB) made.ground.set(a, { next: b, shapes });
    }
    for (const [fill, path] of shapes) {
      pen.fillStyle = fill;
      pen.fill(path);
    }
    if (frame.choice.mode !== "value") water(pen, layout, a, b, a.day, dayB + over);
    nearSide(pen, layout, a, b, a.day, dayB + over, light(a.heights[0], b.heights[0], depth));
    mesh(pen, layout, a, b, a.day, dayB + over, frame.from + i, week);
    trail(pen, layout, a, b, a.day, dayB);
  }
}

/** A height at 1 and the next as the corners of one face, cut where the land meets the water: the part above, or `below`. @param {Corner[]} corners */
function cut(corners, /** @type {boolean} */ below) {
  const inside = (/** @type {Corner} */ { height }) => (below ? height <= 0 : height >= 0);
  return corners.flatMap((corner, i) => {
    const before = corners.at(i - 1) ?? corner, met = [];
    if (inside(before) !== inside(corner)) {
      const part = before.height / (before.height - corner.height);
      met.push({ x: before.x + (corner.x - before.x) * part, y: before.y + (corner.y - before.y) * part, height: 0 });
    }
    return inside(corner) ? [...met, corner] : met;
  });
}
/** The ground between two days, as one shape a colour: its tops, then its sides from each price to the next. @returns {[fill: string, path: Path2D][]} */
function groundOf(/** @type {Frame} */ { layout, choice }, /** @type {Row} */ a, /** @type {Row} */ b, /** @type {number} */ dayA, /** @type {number} */ dayB, /** @type {number} */ depth) {
  /** @type {Map<string, Path2D>} */
  const shapes = new Map(), signed = choice.mode !== "value", fade = FADE["3d"], { bins } = layout;
  const add = (/** @type {string} */ fill, /** @type {Point[]} */ corners) => {
    let path = shapes.get(fill);
    if (!path) shapes.set(fill, (path = new Path2D()));
    corners.forEach(({ x, y }, i) => (i ? path.lineTo(x, y) : path.moveTo(x, y)));
    path.closePath();
  };
  const on = (/** @type {number} */ day, /** @type {number} */ bin, /** @type {number} */ height) => ({ ...place(layout, day, bin, height), height });
  for (let bin = bins - 1; bin >= 0; bin--) {
    const from = a.heights[bin], to = b.heights[bin];
    if (!from && !to) continue;
    if (from * to < 0) {
      // (From above the water to below it, or back: two pieces, each its own side's.)
      const met = dayA + ((dayB - dayA) * from) / (from - to);
      add(landColor(a.tints[bin] / 2, light(from, 0, depth), fade, from < 0), [on(dayA, bin, from), on(dayA, bin + 1, from), on(met, bin + 1, 0), on(met, bin, 0)]);
      add(landColor(b.tints[bin] / 2, light(0, to, depth), fade, to < 0), [on(met, bin, 0), on(met, bin + 1, 0), on(dayB, bin + 1, to), on(dayB, bin, to)]);
    } else add(landColor((a.tints[bin] + b.tints[bin]) / 2, light(from, to, depth), fade, (from || to) < 0), [on(dayA, bin, from), on(dayA, bin + 1, from), on(dayB, bin + 1, to), on(dayB, bin, to)]);
  }
  for (let edge = 1; edge < bins; edge++) {
    const near = edge - 1, from = a.heights[edge], to = b.heights[edge];
    if (from === a.heights[near] && to === b.heights[near]) continue;
    const side = [on(dayA, edge, from), on(dayB, edge, to), on(dayB, edge, b.heights[near]), on(dayA, edge, a.heights[near])], shade = light(from, to, depth) * 0.82;
    for (const below of signed ? [false, true] : [false]) {
      const corners = signed ? cut(side, below) : side;
      if (corners.length < 3) continue;
      const tint = (/** @type {Row} */ { heights, tints }) => Math.max(...[edge, near].map((bin) => (heights[bin] < 0 === below ? tints[bin] : 0)));
      add(landColor((tint(a) + tint(b)) / 2, shade, fade, below), corners);
    }
  }
  return [...shapes];
}
/** Where a change fell, the water over the ground that left. */
function water(/** @type {Pen} */ pen, /** @type {Layout} */ layout, /** @type {Row} */ a, /** @type {Row} */ b, /** @type {number} */ dayA, /** @type {number} */ dayB) {
  pen.beginPath();
  for (let bin = 0; bin < layout.bins; bin++) {
    const from = a.heights[bin], to = b.heights[bin];
    if (from >= 0 && to >= 0) continue;
    const met = from * to < 0 ? dayA + ((dayB - dayA) * from) / (from - to) : undefined, start = from > 0 ? /** @type {number} */ (met) : dayA, end = to > 0 ? /** @type {number} */ (met) : dayB;
    const corners = [place(layout, start, bin), place(layout, start, bin + 1), place(layout, end, bin + 1), place(layout, end, bin)];
    corners.forEach(({ x, y }, i) => (i ? pen.lineTo(x, y) : pen.moveTo(x, y)));
    pen.closePath();
  }
  pen.fillStyle = inks["water-cap"];
  pen.fill();
}
/** The land's side at its cheapest price, from one day to the next. */
function nearSide(/** @type {Pen} */ pen, /** @type {Layout} */ layout, /** @type {Row} */ a, /** @type {Row} */ b, /** @type {number} */ dayA, /** @type {number} */ dayB, /** @type {number} */ lit) {
  const from = a.heights[0], to = b.heights[0];
  if (!from && !to) return;
  const on = (/** @type {number} */ day, /** @type {number} */ height) => ({ ...place(layout, day, 0, height), height }), side = [on(dayA, from), on(dayB, to), on(dayB, 0), on(dayA, 0)], middle = (side[2].y + side[3].y) / 2;
  for (const below of [false, true]) {
    if (below ? from >= 0 && to >= 0 : from < 0 && to < 0) continue;
    const corners = cut(side, below), tint = ((from < 0 === below ? a.tints[0] : 0) + (to < 0 === below ? b.tints[0] : 0)) / 2;
    pen.beginPath();
    for (const { x, y } of corners) pen.lineTo(x, y);
    pen.closePath();
    pen.fillStyle = faceFill(pen, tint, lit, middle - ((from + to) / 2) * layout.tall, middle, below, FADE["3d"]);
    pen.fill();
  }
}
/** Hairlines over the ground: along the prices every few weeks, along the years at every few prices. */
function mesh(/** @type {Pen} */ pen, /** @type {Layout} */ layout, /** @type {Row} */ a, /** @type {Row} */ b, /** @type {number} */ dayA, /** @type {number} */ dayB, /** @type {number} */ index, /** @type {number} */ week) {
  const { bins, fine } = layout, along = index % Math.max(1, Math.ceil(0.9 / Math.max(week, 0.01))) === 0, across = index % Math.max(1, Math.round(9 / week)) === 0;
  if (!along && !across) return;
  pen.save();
  pen.strokeStyle = inks.mesh;
  pen.lineWidth = 0.45 * fine;
  if (along) {
    pen.globalAlpha = 0.11;
    pen.beginPath();
    for (let edge = Math.max(1, Math.round(bins / 34)), step = edge; edge < bins; edge += step) {
      const from = place(layout, dayA, edge, a.heights[edge]), to = place(layout, dayB, edge, b.heights[edge]);
      pen.moveTo(from.x, from.y);
      pen.lineTo(to.x, to.y);
    }
    pen.stroke();
  }
  if (across) {
    pen.globalAlpha = 0.13;
    pen.beginPath();
    steps(pen, layout, dayA, a);
    pen.stroke();
  }
  pen.restore();
}

// ── The price's trail ──

/** The way the price walked from one day to the next, over the ground between them: up and down each step it crossed. @returns {Point[]} */
function walked(/** @type {Layout} */ layout, /** @type {Row} */ a, /** @type {Row} */ b, /** @type {number} */ dayA, /** @type {number} */ dayB) {
  const from = binOf(a.now.close), to = binOf(b.now.close), { bins } = layout;
  if (from < 0 || to < 0 || from > bins || to > bins) return [];
  const at = (/** @type {number} */ bin, /** @type {number} */ part, /** @type {number} */ step) => place(layout, dayA + (dayB - dayA) * part, bin, a.heights[step] + (b.heights[step] - a.heights[step]) * part);
  const stepOf = (/** @type {number} */ bin) => Math.min(bins - 1, Math.floor(bin)), up = to > from, points = [at(from, 0, stepOf(from))];
  for (let edge = up ? stepOf(from) + 1 : stepOf(from); up ? edge <= stepOf(to) : edge > stepOf(to); edge += up ? 1 : -1) {
    const part = clamp((edge - from) / (to - from), 0, 1);
    points.push(at(edge, part, up ? edge - 1 : edge), at(edge, part, up ? edge : edge - 1));
  }
  points.push(at(to, 1, stepOf(to)));
  return points;
}
function trail(/** @type {Pen} */ pen, /** @type {Layout} */ layout, /** @type {Row} */ a, /** @type {Row} */ b, /** @type {number} */ dayA, /** @type {number} */ dayB) {
  const points = walked(layout, a, b, dayA, dayB), { fine } = layout;
  if (!points.length) return;
  const trace = (/** @type {number} */ lift) => {
    pen.beginPath();
    pen.moveTo(points[0].x, points[0].y - lift);
    for (let i = 1; i < points.length - 1; i++) {
      // (Each corner is rounded, by at most half of the shorter side it joins.)
      const [was, at, next] = [points[i - 1], points[i], points[i + 1]], before = Math.hypot(at.x - was.x, at.y - was.y), after = Math.hypot(next.x - at.x, next.y - at.y), round = Math.min(6 * fine, before / 2, after / 2);
      if (!round) continue;
      pen.lineTo(at.x - ((at.x - was.x) / before) * round, at.y - lift - ((at.y - was.y) / before) * round);
      pen.quadraticCurveTo(at.x, at.y - lift, at.x + ((next.x - at.x) / after) * round, at.y - lift + ((next.y - at.y) / after) * round);
    }
    const end = /** @type {Point} */ (points.at(-1));
    pen.lineTo(end.x, end.y - lift);
  };
  pen.save();
  pen.lineCap = pen.lineJoin = "round";
  trace(0);
  pen.globalAlpha = 0.1;
  pen.strokeStyle = PRICE;
  pen.lineWidth = 0.85 * fine;
  pen.stroke();
  trace(6 * fine);
  pen.globalAlpha = 0.32;
  pen.strokeStyle = PRICE_UNDER;
  pen.lineWidth = 2.3 * fine;
  pen.stroke();
  pen.globalAlpha = 0.62;
  pen.strokeStyle = PRICE;
  pen.lineWidth = 1.15 * fine;
  pen.stroke();
  pen.restore();
}

// ── The years behind, flat ──

const flat = document.createElement("canvas"), flatPen = /** @type {Pen} */ (flat.getContext("2d"));
/** The posts of the board, down into the ground: the first thing painted, so all of the land stands before them. */
function standPosts(/** @type {Pen} */ pen, /** @type {Layout} */ { posts, base }) {
  pen.save();
  pen.globalAlpha = 0.3;
  pen.fillStyle = inks.foreground;
  for (const { x, y, w } of posts) pen.fillRect(x, y, w, base - y);
  pen.restore();
}
/** The past seen from the front, painted apart, then laid under the day, faint. */
function flatPast(/** @type {Pen} */ pen, /** @type {Frame} */ frame) {
  if (!frame.past.length) return;
  clean(flat, pen.canvas.width, pen.canvas.height);
  flatPen.setTransform(pen.getTransform());
  paintFlat(flatPen, frame);
  pen.save();
  pen.resetTransform();
  // (Faint as it is, it hides the posts of the board behind it.)
  pen.globalCompositeOperation = "destination-out";
  const ratio = flatPen.getTransform().a;
  for (const { x, w } of frame.layout.posts) {
    const left = Math.floor(x * ratio) - 2, wide = Math.ceil(w * ratio) + 4;
    pen.drawImage(flat, left, 0, wide, flat.height, left, 0, wide, flat.height);
  }
  pen.globalCompositeOperation = "source-over";
  pen.globalAlpha = 0.2;
  pen.drawImage(flat, 0, 0);
  pen.restore();
}
/**
 * From the front the days stand one before another: at each price the ground between two weeks shows only where no later week
 * covers it, and what the later ones cover is one stretch. So going back from the day, each week adds what rises above that
 * stretch or hangs below it, a fraction of the whole. The price's trail is left to the land in depth: this faint it could not
 * be followed, and it was a quarter of the work of a drag through the days.
 */
function paintFlat(/** @type {Pen} */ pen, /** @type {Frame} */ { layout, past, row }) {
  const rows = [...past, row], fade = FADE["2d"], ratio = pen.getTransform().a, { base, tall } = layout;
  wall(pen, layout, past[0].day, past[0], 0.7, fade);
  // (On whole pixels: no hairlines between two of one colour.)
  const edge = (/** @type {number} */ bin) => Math.round((layout.left + bin * layout.binX) * ratio) / ratio;
  for (let bin = 0; bin < layout.bins; bin++) {
    const x = edge(bin), wide = edge(bin + 1) - x;
    let low = row.heights[bin], high = low;
    for (let i = past.length - 1; i >= 0; i--) {
      const a = rows[i], b = rows[i + 1], from = a.heights[bin], to = b.heights[bin], under = Math.min(from, to), over = Math.max(from, to);
      /** What the week shows from one height to another, on one side of the water. */
      const show = (/** @type {number} */ foot, /** @type {number} */ top, below = false) => {
        if (foot >= top) return;
        pen.fillStyle = landColor((a.tints[bin] + b.tints[bin]) / 2, light(from, to, depthOf(layout, a.day)), fade, below);
        pen.fillRect(x, base - top * tall, wide, (top - foot) * tall);
      };
      for (const [foot, top] of [[high, over], [under, low]]) if (foot < top) show(Math.max(0, foot), top), show(foot, Math.min(0, top), true);
      high = Math.max(high, over);
      low = Math.min(low, under);
    }
  }
}
