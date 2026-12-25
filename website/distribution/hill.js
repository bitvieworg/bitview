// @ts-check
// One way to cut all bitcoin, through time: a solid shape from edge to edge. It opens where it is cut: the day's pieces stand in the gap as a slab,
// and the history after that day moves aside by just as much, so all of it always fits. Another measure comes in behind a blade that sweeps
// across: every point on screen is a true one, never something in between. The history is painted once; from then on it is only moved. Until it is here, all of it together stands in its place in gray.
import { dated } from "/modules/bitview-charts/dates.js";
import { START, DAY, FIRST } from "./data.js";
import { mover } from "./days.js";
import { grip } from "./grip.js";
import { AXIS, TOP, below, bend, between, edge, ink, laid, make, placed, put, slabWords, write } from "./look.js";
import { amount, mark, parts } from "./words.js";

/** @typedef {import("./data.js").Edges} Edges @typedef {import("./data.js").History} History @typedef {import("./data.js").High} High @typedef {import("./data.js").Measure} Measure */
/** @typedef {import("./cuts.js").Cut} Cut @typedef {import("./look.js").View} View @typedef {import("./look.js").Moment} Moment */

const TAP = 400, GAP = 3, FIRST_YEAR = 2009;

/** A cut's history as filled bands, from the whole down. Each goes a little under the next, so that no seam can show, and no further: filled to the floor, eighteen bands were eighteen pictures' work. @param {CanvasRenderingContext2D} g @param {number} w @param {number} h @param {Cut} cut @param {View} view @param {History} history @param {number} ratio */
function paint(g, w, h, cut, view, history, ratio) {
  const here = history.loaded(cut.table, view.m), table = here ? cut.table : "all", steps = history.steps(table, view.m), most = history.most(view.m), x = steps.map(({ day }, i) => i || !view.share ? day / history.last * w : 0);
  const height = (/** @type {number} */ end) => steps.map(({ edges }) => h - edges[table][end] / (view.share ? edges.all[0] || 1 : most) * h), bands = here ? cut.bands : [{ end: 0, color: cut.id === "all" ? cut.bands[0].color : "var(--quiet)" }], tops = bands.map(({ end }) => height(end));
  for (let k = bands.length - 1; k >= 0; k--) {
    const under = tops[k - 1]?.map((y) => Math.min(h, y + 2 * ratio)) ?? [h, h], back = k ? x : [0, w];
    g.beginPath(); tops[k].forEach((y, i) => g.lineTo(x[i], y)); g.lineTo(w, /** @type {number} */ (tops[k].at(-1))); g.lineTo(w, /** @type {number} */ (under.at(-1)));
    for (let i = under.length - 1; i >= 0; i--) g.lineTo(back[i], under[i]);
    g.fillStyle = ink(bands[k].color); g.fill();
  }
  if (cut.lines && here) { // (In dollars most years are low: all lines would fill them.)
    g.strokeStyle = ink("var(--ground)"); g.lineWidth = 1.2 * ratio; for (let end = steps[0].edges[table].length - 2; end >= 0; end -= view.m === "bitcoin" ? 1 : 3) { g.beginPath(); height(end).forEach((y, i) => g.lineTo(x[i], y)); g.stroke(); } }
}
let painting = 0;
/** What was painted holds no more: other colors, another size, or the browser dropped it. */
export const forget = () => { painting++; };

/**
 * @param {HTMLElement} el
 * @param {Cut} cut
 * @param {History} history
 * @param {import("./days.js").Days} days
 * @param {(piece: number) => void} pressed
 */
export function hill(el, cut, history, days, pressed) {
  const $ = (/** @type {string} */ q) => /** @type {any} */ (el.querySelector(q)), { last } = days, whole = cut.id === "all";
  const under = $("svg.under"), canvas = /** @type {HTMLCanvasElement} */ ($("canvas")), over = $("svg.over"), slab = $(".slab"), slider = $("[role=slider]"), pointer = $(".pointer"), pieces = slabWords(el), control = grip(el, days);
  const g = /** @type {CanvasRenderingContext2D} */ (canvas.getContext("2d"));
  let size = placed(el), W = 0, H = 0, ratio = 1, fresh = true; /** @type {View} */ let view = { m: "bitcoin", share: false };
  /** @type {High[]} */ let worst = [];
  /** Its own history as wide as it stands beside the slab, one a view, kept as long as it is near: a hand that takes the slab finds it painted. @type {Map<string, HTMLCanvasElement>} */
  const painted = new Map();
  const drop = (/** @type {string} */ key) => { const c = /** @type {HTMLCanvasElement} */ (painted.get(key)); c.width = c.height = 0; painted.delete(key); }; // (Safari gives the memory back only so.)
  /** @param {View} view @param {number} w @param {number} h */
  const keyOf = (view, w, h) => `${painting} ${view.m} ${view.share} ${w} ${h} ${history.loaded(cut.table, view.m) && history.steps(cut.table, view.m).length}`, used = /** @type {Set<string>} */ (new Set());
  /** How far the slab has opened. Only the whole, today, has none: there is nothing to tell apart. */
  const open = mover(whole ? 0 : 1), opened = () => open.v;

  const tall = () => H - AXIS - TOP;
  /** A share of the shape's height, from the floor. @param {View} view @param {number} v @param {number} all */
  const level = (view, v, all) => v / (view.share ? all || 1 : history.most(view.m)) * tall();
  const px = () => days.at / last * (W - size.slab * opened());

  /** @param {View} view @param {number} w @param {number} h */
  function picture(view, w, h) {
    const key = keyOf(view, w, h); used.add(key); let c = painted.get(key); if (c) return c;
    c = document.createElement("canvas"); c.width = w; c.height = h; paint(/** @type {CanvasRenderingContext2D} */ (c.getContext("2d")), w, h, cut, view, history, ratio); painted.set(key, c); return c;
  }
  /** The day's pieces in a view. @param {View} view @param {Edges} edges @param {number} floor */
  const stood = (view, edges, floor) => laid(parts(cut, edges).map(({ value, share }, j) => ({ name: cut.parts[j].name, ink: cut.parts[j].ink, color: cut.parts[j].color, share, there: value > 0, amount: amount(value, view.m), low: floor - level(view, j ? edges[cut.table][cut.parts[j - 1].end] : 0, edges.all[0]), high: floor - level(view, edges[cut.table][cut.parts[j].end], edges.all[0]) })), size, floor);

  /** @param {number} now @param {Moment} moment */
  function draw(now, moment) {
    if (!H) return false; used.clear();
    if (whole) { const to = days.day === last && !days.held ? 0 : 1; if (moment.live && !fresh) open.to(to); else open.set(to); open.step(now); } fresh = false; // (Out of sight it needs no way there.)
    const { t, piece } = moment, o = opened(), F = size.slab * o, room = W - F, at = days.at, shown = days.shown, a = (view = moment.from), b = moment.to; if (t >= 1) view = b;
    const px = Math.round(at / last * room * ratio) / ratio, floor = H - AXIS, sweep = t <= 0 ? 0 : t >= 1 ? W : between((t - .08) / .84, 0, 1) * W, X = (/** @type {number} */ d) => d / last * room + (d > at ? F : 0);
    const gap = GAP * o, x0 = px + (px > gap ? gap : 0), x1 = px + F - (px + F >= W - .5 ? 0 : gap);
    slider.ariaValueNow = String(shown);

    ratio = moment.sharp ? size.ratio : 1; const wide = Math.round(W * ratio), high = Math.round(H * ratio); if (canvas.width !== wide || canvas.height !== high) { canvas.width = wide; canvas.height = high; } // (A new size empties it: only now, as it is painted again at once, never while it waits for its turn.)
    g.setTransform(ratio, 0, 0, ratio, 0, 0); g.clearRect(0, 0, W, H);
    for (const [view, from, to] of /** @type {[View, number, number][]} */ ([[a, sweep, W], [b, 0, sweep]])) {
      if (to <= from) continue;
      const image = picture(view, Math.round((whole ? W : W - size.slab) * ratio), Math.round(tall() * ratio)), split = at / last * image.width, reading = history.at(cut.table, view.m, shown);
      g.save(); g.beginPath(); g.rect(from, 0, to - from, H); g.clip();
      if (px > 0) g.drawImage(image, 0, 0, split, image.height, 0, TOP, px, tall());
      if (px + F < W) g.drawImage(image, split, 0, image.width - split, image.height, px + F, TOP, W - px - F, tall());
      if (reading && x1 > x0) {
        const { to } = stood(view, reading.edges, floor), high = (/** @type {number} */ end) => floor - level(view, reading.edges[cut.table][end], reading.edges.all[0]);
        if (high(cut.bands[cut.bands.length - 1].end) < floor) for (const { end, color } of cut.bands.toReversed()) { const b = bend(x1 - x0), y = high(end), row = to(y); g.fillStyle = ink(color); g.fill(new Path2D(below(x0, x0 + b, y, row, floor, b))); g.fillRect(x0 + b, row, x1 - x0 - b, floor - row); } // (Only the bend is a path: a hand redraws it every frame.)
        if (cut.grouped) { g.strokeStyle = ink("var(--ground)"); g.lineWidth = 2; for (const { end } of cut.parts.slice(0, -1)) g.stroke(new Path2D(edge(x0, x1, high(end), to(high(end))))); }
      }
      if (days.held && reading && cut.parts.length === 2) { const y = Math.round(floor - level(view, reading.edges[cut.table][cut.parts[0].end], reading.edges.all[0])); g.fillStyle = "rgb(255 255 255 / .8)"; g.fillRect(0, y, px, 1); g.fillRect(px + F, y, W, 1); } // (The day's level, through all the years.)
      g.restore();
    }
    for (const key of [...painted.keys()]) if (!moment.sharp || !used.has(key)) drop(key);
    if (sweep > 0 && sweep < W) { g.fillStyle = ink("var(--ink)"); g.fillRect(sweep - 1, TOP - 8, 2, tall() + 8); }

    const past = sweep >= px + F - 1, seen = past ? b : a; // (The blade wipes the slab's old words away; the new ones stand once it is past.)
    slab.style.translate = `${x0}px 0`; slab.style.width = `${Math.max(0, x1 - x0)}px`; slab.style.opacity = String(between(o * 2 - 1, 0, 1)); slab.style.clipPath = !past && sweep > px ? `inset(0 0 0 ${sweep - x0}px)` : "";
    if (o > .5) letter(seen, shown, floor);
    pieces.frame(o > .5 && (t <= 0 || t >= 1) ? piece : -1, x0, x1);
    amounts(sweep > 90 ? b : a, px, F, o, floor);
    const free = control.draw(whole ? W - size.slab / 2 + (px + F / 2 - W + size.slab / 2) * o : px + F / 2, W, o, TOP + 4 - H);
    calendar(X, px, F, o, floor, free); named(t > 0 && t < 1 ? null : seen, shown, X, px, F, floor);
    return open.moving;
  }

  /** The slab's words. @param {View} view @param {number} shown @param {number} floor */
  function letter(view, shown, floor) {
    const reading = history.at(cut.table, view.m, shown); if (!reading) return pieces.none(""); // (Never the words of another day.)
    const { edges } = reading, all = edges.all[0], row = edges[cut.table]; if (!row[row.length - 1]) return pieces.none(cut.priced && all || view.m !== "bitcoin" ? "No price yet" : "None yet", floor);
    pieces.letter(stood(view, edges, floor));
  }

  /** Few rules, light marks. @param {View} view @param {number} px @param {number} F @param {number} o @param {number} floor */
  function amounts(view, px, F, o, floor) {
    const shares = view.share, most = shares ? 1 : history.most(view.m), rough = 10 ** Math.floor(Math.log10(most)), each = shares ? .5 : most / rough >= 4 ? rough * 2 : most / rough >= 2 ? rough : rough / 2, edge = size.wide ? 32 : 16;
    let n = 0, first = /** @type {number | undefined} */ (undefined); scale.style.opacity = "0";
    for (let v = each; v <= most; v += each, n++) {
      const e = under.children[n] ?? make("g", under); if (!e.children.length) { make("rect", e, { height: 1, x: 0, style: "fill:var(--rule)" }); make("text", e); }
      const y = Math.round(floor - v / most * tall()), pushed = o > .5 && px < 100; put(e.children[0], { y, width: W }); write(e.children[1], shares ? `${v * 100}%` : mark(v, view.m));
      const clear = !pushed && (shares ? (first ??= history.steps(history.loaded(cut.table, view.m) ? cut.table : "all", view.m).find(({ edges }) => Object.values(edges).at(-1)?.at(-1))?.day ?? 0) / last * (W - F) > 60 : true); // (The slab, or a full shape, stands where the amounts are.)
      put(e.children[1], { x: edge, y: y - 6, opacity: clear || shares && v === 1 ? 1 : 0 }); // (Over a full shape there is always room.)
      if (shares && v < 1 && !clear && !pushed) { put(scale.children[0], { y: y - 11, width: edge + size.year + 6 }); put(scale.children[1], { x: edge, y: y + 5 }); scale.style.opacity = "1"; }
    }
    while (under.children.length > n) under.lastElementChild.remove();
  }

  /** Years as far apart as there is room for. */
  const years = make("g", over), notes = make("g", over, { class: "peaks" });
  /** Half, where a full shape leaves no ground to write it on. */
  const scale = make("g", over, { class: "scale" }); make("rect", scale, { x: 0, height: 22, rx: 3 }); make("text", scale).textContent = "50%";
  /** @param {(day: number) => number} X @param {number} px @param {number} F @param {number} o @param {number} floor @param {{ from: number, to: number, today: number[] | null }} free */
  function calendar(X, px, F, o, floor, { from, to, today }) {
    const each = (W - F) / last * 365.25, step = [1, 2, 4].find((s) => s * each > size.year * (size.wide ? 2.4 : 1.7)) ?? 8; let n = 0, next = 0;
    const clear = (/** @type {number} */ x, /** @type {number} */ from, /** @type {number} */ to) => x + size.year < from || x > to;
    for (let year = FIRST_YEAR + 1; START + last * DAY >= Date.UTC(year, 0, 1); year += step) for (let y = year; y < year + step && START + last * DAY >= Date.UTC(y, 0, 1); y++) { // (Where the date or Today stands in a year's place, the next one that has room.)
      const d = (Date.UTC(y, 0, 1) - START) / DAY, x = Math.max(4, Math.min(X(d), W - size.year - 10));
      if (x < next || o > .5 && !clear(x, from - 8, to + 6) || today && !clear(x, today[0], today[1])) continue;
      const e = years.children[n++] ?? make("g", years); if (!e.children.length) { make("rect", e, { width: 1, height: 6, style: "fill:var(--mark)" }); make("text", e); }
      put(e.children[0], { x: Math.round(X(d)), y: floor + 6, opacity: X(d) > px - 1 && X(d) < px + F ? 0 : 1 }); put(e.children[1], { x, y: floor + 31 }); write(e.children[1], String(y));
      next = x + size.year + 10; break;
    }
    while (years.children.length > n) years.lastElementChild?.remove();
  }

  /** The worst day of every downturn, named at its peak. @param {View | null} view @param {number} shown @param {(day: number) => number} X @param {number} px @param {number} F @param {number} floor */
  function named(view, shown, X, px, F, floor) {
    const seen = view && cut.worst && view.m !== "cost" && worst.length ? view : null; // (Those days are known for bitcoin; at one price for all, the shares are the same.)
    notes.style.opacity = seen ? "1" : "0"; if (!seen) return;
    const peak = Math.max(...worst.map((w) => w.share)), all = history.steps("all", seen.m), whole = (/** @type {number} */ day) => /** @type {import("./data.js").Step} */ (all.findLast((s) => s.day <= day) ?? all[0]).edges.all[0];
    worst.forEach(({ day: d, share }, j) => {
      const e = notes.children[j] ?? make("text", notes, { "text-anchor": "middle" }), most = history.at("all", seen.m, d)?.edges.all[0] ?? whole(d), y = floor - level(seen, share * most, most), top = floor - level(seen, most, most);
      const over = (/** @type {number} */ at) => level(seen, whole((at > px ? at - F : at) / (W - F) * last), 1);
      /** Where a word this wide goes, beside the slab, and whether the shape stands over all of it. @param {number} w half its width */
      const seat = (w) => { const at = X(d), x = at < px ? Math.min(at, px - w) : between(at, px + F + w, W - w); return { x, fits: y - 7 - size.year * .5 > (seen.share ? top : floor - Math.min(over(x - w), over(x), over(x + w))) }; };
      const alone = share === peak && worst.every((o) => o.day === d || Math.abs(X(o.day) - X(d)) > size.year * 4.2), said = alone ? seat(size.year * 3.4) : null, plain = said?.fits && Math.abs(said.x - X(d)) < 1, { x, fits } = plain ? said : seat(size.year * .55); // (The highest says what they all are, where there is room.)
      put(e, { x, y: y - 7, opacity: fits && Math.abs(d - shown) > 3 && !worst.some((o) => o.share > share && Math.abs(X(o.day) - X(d)) < size.year * 1.2) ? 1 : 0 }); write(e, `${Math.round(share * 100)}%${plain ? " at a loss" : ""}`);
    });
  }

  // ── The hand ─────────────────────────────────────────────────────
  // Its first few pixels decide: sideways moves the slab, up or down scrolls the page. A short tap picks a day; a hand that only rests does nothing, however it leaves.
  // The hand goes by the days that are here, months or weeks, the arrows and the date by days.
  /** @typedef {{ id: number, x: number, x0: number, y0: number, at: number, began: boolean, grab: number, onGrip: boolean }} Finger */
  /** @type {Finger | null} */ let finger = null;
  const perDay = () => (W - size.slab) / last;
  function begin(/** @type {Finger} */ f) {
    const F = size.slab, at = days.day * perDay(), stands = opened() > .5, inside = stands && f.x0 >= at && f.x0 <= at + F;
    f.began = true; el.setPointerCapture(f.id); el.classList.add("cutting"); pointer.hidden = true;
    f.grab = stands && (f.onGrip || inside) ? f.x0 - at : stands && f.x0 > at + F ? F : 0; // (After the slab it is the slab's far side that comes under the finger.)
    days.take((f.x - f.grab) / perDay());
  }
  el.addEventListener("pointerdown", (e) => {
    if (e.button || finger) return;
    const target = /** @type {Element} */ (e.target), x = e.clientX - el.getBoundingClientRect().left;
    if (target.closest(".today")) return;
    finger = { id: e.pointerId, x, x0: x, y0: e.clientY, at: e.timeStamp, began: false, grab: 0, onGrip: !!target.closest(".grip") };
  });
  el.addEventListener("pointermove", (e) => {
    if (finger?.id === e.pointerId && !finger.began && !e.buttons) finger = null; // (A mouse let go outside, before it had begun: nothing told.)
    const f = finger, x = e.clientX - el.getBoundingClientRect().left;
    if (!f) { if (e.pointerType === "mouse") hover(/** @type {Element} */ (e.target).closest(".grip, .today") ? -1 : x); return; }
    if (f.id !== e.pointerId) return;
    if (!f.began && Math.abs(x - f.x0) < Math.max(6, Math.abs(e.clientY - f.y0))) return;
    f.x = x; if (!f.began) begin(f);
    days.move((x - f.grab) / perDay());
  });
  const lift = (/** @type {PointerEvent} */ e) => {
    const f = finger; if (f?.id !== e.pointerId) return;
    finger = null; el.classList.remove("cutting");
    if (f.began) return days.drop();
    if (e.type !== "pointerup" || e.timeStamp - f.at > TAP || /** @type {Element} */ (e.target).closest(".grip")) return;
    const at = px(), F = size.slab * opened();
    if (F && f.x0 >= at && f.x0 <= at + F) { const j = pieces.at(f.y0 - el.getBoundingClientRect().top); if (j >= 0) pressed(j); return; }
    days.go(days.nearest((f.x0 - (f.x0 > at ? F : 0)) / (W - F) * last));
  };
  el.addEventListener("pointerup", lift); el.addEventListener("pointercancel", lift);
  /** Where a click would cut. @param {number} x */
  function hover(x) {
    const F = size.slab * opened(), at = px(), inside = x < 0 || F > 0 && x >= at && x <= at + F;
    pointer.hidden = inside; if (inside) return;
    write(pointer.firstElementChild, dated(START + days.nearest((x - (x > at ? F : 0)) / (W - F) * last) * DAY));
    const half = pointer.firstElementChild.offsetWidth / 2; pointer.style.translate = `${x}px 0`; pointer.firstElementChild.style.translate = `${between(x, half, W - half) - x - half}px 0`;
  }
  el.addEventListener("pointerleave", () => { pointer.hidden = true; });
  let rolled = 0;
  el.addEventListener("wheel", (e) => { // Two fingers sideways on a trackpad.
    if (Math.abs(e.deltaX) <= Math.abs(e.deltaY)) return;
    e.preventDefault(); pointer.hidden = true; const to = days.at + e.deltaX * .4 / perDay(); if (days.held) days.move(to); else days.take(to);
    clearTimeout(rolled); rolled = setTimeout(days.drop, 160);
  }, { passive: false });

  slider.ariaValueMin = String(FIRST); slider.ariaValueMax = String(last);
  slider.onkeydown = (/** @type {KeyboardEvent} */ e) => { const by = /** @type {Record<string, number>} */ ({ ArrowLeft: -1, ArrowDown: -1, ArrowRight: 1, ArrowUp: 1, PageDown: -365, PageUp: 365, Home: -last, End: last })[e.key]; if (by) { e.preventDefault(); days.go(days.day + by, false); }
    if (e.key === "Enter" && cut.parts.length > 1) { e.preventDefault(); pressed(-2); } };

  return {
    draw,
    /** Takes its room again. */
    room() { const was = `${W} ${H}`; size = placed(el); W = size.W; H = size.H; return was !== `${W} ${H}`; },
    /** @param {High[]} days */ worst(days) { worst = days; },
    /** @param {string} text */ describe(text) { slider.ariaValueText = text; },
  };
}
