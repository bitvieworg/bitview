// @ts-check
// The one mark of the page: a hill, what was gained, and beside it a pit in the same ground, what was lost. Their area is the amount.

/** @typedef {{ gain: number, loss: number, worth: number }} Amounts */
/** A place on the ground. `attr` makes it a button; `least`: its own least width; `more`: HTML under its name; `outline`: drawn as a line only. @typedef {{ amounts: Amounts, outline?: boolean, name: string, more?: string, attr?: string, least?: number }} Plot */

/** What a day, or days taken together, gained or lost, in percent of what all bitcoin was worth. @param {{ gain: number, loss: number, worth: number }} day @param {"gain" | "loss"} side */
export const share = (day, side) => (day[side] / day.worth) * 100;
/** Both are 2 wide and open along the ground, for their outlines; `area` is what the outline holds, `tall` how far it reaches from the ground. */
export const HILL = { d: "M-1 0C-.84 0-.75-.1-.64-.3C-.46-.64-.3-.92 0-.92C.3-.92.46-.64.64-.3C.75-.1.84 0 1 0", area: 0.9908, tall: 0.92 };
export const PIT = { d: "M-1 0C-.93 .03-.9 .13-.85 .27C-.7 .7-.42 .9 0 .9C.42 .9 .7 .7 .85 .27C.9 .13 .93 .03 1 0", area: 1.2915, tall: 0.9 };

/** Half the width of a hill and of its pit; `unit` is the side, in pixels, of the square that 1% fills. @param {Amounts} of @param {number} unit @returns {[number, number]} */
export const reach = (of, unit) => [Math.sqrt(share(of, "gain") / HILL.area) * unit, Math.sqrt(share(of, "loss") / PIT.area) * unit];
/** How high the hill and how deep the pit. @param {Amounts} of @param {number} unit @returns {[number, number]} */
export const rise = (of, unit) => { const [hill, pit] = reach(of, unit); return [hill * HILL.tall, pit * PIT.tall]; };

/** @param {string} name @param {typeof HILL} shape @param {number} x @param {number} y @param {number} half @param {number} steep how much narrower and higher, the area the same */
const draw = (name, shape, x, y, half, steep) => (half > 0 ? `<path class="${name}" d="${shape.d}" transform="translate(${x.toFixed(1)} ${y.toFixed(1)}) scale(${(half / steep).toFixed(3)} ${(half * steep).toFixed(3)})"/>` : "");
/** Hill and pit side by side, their middle at `x` on the ground `y`. @param {Amounts} of @param {number} unit @param {number} x @param {number} y @param {number} [steep] @param {boolean} [outline] */
export function pair(of, unit, x, y, steep = 1, outline) {
  const [hill, pit] = reach(of, unit);
  return draw(outline ? "outline wider" : "gain", HILL, x - pit / steep, y, hill, steep) + draw(outline ? "outline wider" : "loss", PIT, x + hill / steep, y, pit, steep);
}
/** The larger hill and the larger pit of two days: the room both take, one in the other. @param {Amounts} a @param {Amounts} b @returns {Amounts} */
export const around = (a, b) => ({ gain: Math.max(share(a, "gain"), share(b, "gain")), loss: Math.max(share(a, "loss"), share(b, "loss")), worth: 100 });
/** A day's pair with the outline of another's on the same middles: over the day's own color where it is the smaller, on the ground around it where it is the larger or meets the edge (its dashes cut into the edge otherwise). @param {Amounts} of @param {Amounts} other @param {number} unit @param {number} x @param {number} y */
export function compared(of, other, unit, x, y) {
  const [hill, pit] = reach(around(of, other), unit), own = reach(of, unit), line = reach(other, unit);
  const both = (/** @type {string} */ side, /** @type {typeof HILL} */ shape, /** @type {number} */ i, /** @type {number} */ at) => draw(side, shape, at, y, own[i], 1) + draw(line[i] < own[i] - 4 ? "outline" : "outline wider", shape, at, y, line[i], 1);
  return both("gain", HILL, 0, x - pit) + both("loss", PIT, 1, x + hill);
}
/** Hill and pit at one point of a long land, narrower and higher. @param {Amounts} of @param {number} unit @param {number} x @param {number} y @param {number} steep */
export const peak = (of, unit, x, y, steep) => { const [hill, pit] = reach(of, unit); return draw("gain", HILL, x, y, hill, steep) + draw("loss", PIT, x, y, pit, steep); };

/** @param {number[]} v */ const sum = (v) => v.reduce((a, b) => a + b, 0);
/** Rows of plots, one scale for all: each has the width its pair and its name need, the rest is shared out between them; in a row of three or more the outer ones end at the row's own edges (page.css). Each row stands in front of the one behind it.
 * @param {Plot[]} some @param {{ width: number, cols: number[], least?: number, high: number, sky?: number, still?: boolean, steep?: number, heads?: string[] }} how cols: plots a row, the most that fit at `least` each; high: hill and pit of a row together; sky: free above a row; still: every row `high`, whatever stands in it; steep: how much narrower and higher all are, their areas the same: small ones then stand larger in the same width; heads: a heading over each row, in its sky */
export function terraces(some, { width, cols, least = 0, high, sky = 16, still = false, steep = 1, heads = [] }) {
  const per = cols.findLast((n) => n * least <= width) ?? cols[0], rows = Array.from({ length: Math.ceil(some.length / per) }, (_, i) => some.slice(i * per, (i + 1) * per));
  /** A screen too narrow for every `least` shares what there is, a hair kept for rounding. */
  const leasts = rows.map((row) => { const all = row.map((p) => p.least ?? least), part = Math.min(1, (width - 0.01) / sum(all)); return all.map((l) => l * part); });
  const wide = (/** @type {Plot} */ p, /** @type {number} */ unit) => (2 * sum(reach(p.amounts, unit))) / steep + 2, sizes = (/** @type {number} */ unit) => rows.map((row, r) => row.map((p, i) => Math.max(leasts[r][i], wide(p, unit))));
  const [ups, downs] = [0, 1].map((side) => rows.map((row) => Math.max(...row.map((p) => rise(p.amounts, steep)[side]))));
  let low = 0, unit = Math.min(...rows.map((_, r) => high / (ups[r] + downs[r])));
  if (sizes(unit).some((row) => sum(row) > width)) {
    for (let i = 0; i < 30; i++) { const mid = (low + unit) / 2; if (sizes(mid).some((row) => sum(row) > width)) unit = mid; else low = mid; }
    unit = low;
  }
  const html = rows.map((row, r) => {
    const down = Math.ceil(downs[r] * unit), up = still ? high - down : Math.ceil(ups[r] * unit);
    return `<div class="terrace" style="--line:${sky + up}px;--sky:${sky}px;--at:${(r + 1) / rows.length};--behind:${r / rows.length}">${heads[r] ? `<h3>${heads[r]}</h3>` : ""}${row.map((p, i) => {
      const { amounts, outline, name, more = "", attr } = p, w = wide(p, unit), tag = attr ? "button" : "div", outer = row.length < 3 ? "" : !i ? " first" : i === row.length - 1 ? " last" : "";
      return `<${tag} class="plot${outer}" ${attr ?? ""} ${p.least ? `style="min-width:${leasts[r][i].toFixed(2)}px"` : ""}><svg viewBox="${-w / 2} ${-up} ${w} ${up + down}" width="${w.toFixed(2)}" height="${up + down}" data-up="${up}" aria-hidden="true">${pair(amounts, unit, 0, 0, steep, outline)}</svg>${name && `<span>${name}</span>`}${more}</${tag}>`;
    }).join("")}</div>`;
  }).join("");
  return { html: `<div class="land">${html}</div>`, unit };
}
