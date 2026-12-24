// @ts-check
// Who finds the blocks: every pool a band as long as its share of them, largest first. The bands it takes to reach half stand in
// full colour, the rest dimmed, and the sentence above says how many that is. (Every mark tried at half itself was read as a glitch or a scrollbar.)
import { el, grouped, logo, NUMBER_WORDS, pct, plural, poolHref, tint } from "./kit.js";

/** @typedef {import("./data.js").Pool} Pool */
/** @typedef {import("./data.js").Frame} Frame */

const ruler = /** @type {OffscreenCanvasRenderingContext2D} */ (new OffscreenCanvas(1, 1).getContext("2d"));
/** The least a band is thick for each hundredth of the blocks, whichever way the bands lie: 4.4px as rows, 9.4px as columns (both main.css's). */
const ROW = 440, COLUMN = 940;
const list = new Intl.ListFormat("en-GB");
export const word = (/** @type {number} */ n) => NUMBER_WORDS[n] ?? grouped(n);

/** The fewest pools that together have half of `total`, the largest ones; none when all the named ones together don't. */
export function reach(/** @type {{ slug: string, blocks: number }[]} */ pools, /** @type {number} */ total) {
  const named = pools.filter((p) => p.slug !== "unknown").sort((a, b) => b.blocks - a.blocks);
  for (let n = 1, sum = 0; n <= named.length; n++) if ((sum += named[n - 1].blocks) * 2 >= total) return { count: n, sum };
}
/** The page's sentence for a count of pools. */
export const verdict = (/** @type {{ count: number } | undefined} */ half, /** @type {Pool[]} */ named) =>
  !half ? ["No pool has half.", "Too many blocks name no pool to say who does."] : half.count === 1 ? [`${named[0].name} alone has half.`] : ["No pool has half.", `${word(half.count)} together do.`];
/** A stretch of time as the page says it. */
const during = (/** @type {Frame} */ frame) => (frame.key === "all" ? `all ${grouped(frame.total)} blocks since 2009` : `the past ${frame.label.toLowerCase()}'s ${plural(frame.total, "block")}`);

/** The least share whose band has room for a label of two words. */
const LABEL = 0.075;
/** The most pools the line of the small ones names: enough for all of them but over a year or more. */
const NAMED = 10;

/** The sentence, the drawing and its line, for the frame `draw` is given; the pools too small for a name in the drawing are named under it. */
export function half() {
  const say = el("h1", { className: "finding" }), figure = el("div", { className: "half" }), told = el("p", { className: "sub" }), others = el("div", { className: "swap others" });
  /**
   * The pools a band names, and those too thin to. (Laid by share alone. The page lays the bands as rows or as columns (main.css), and
   * everything here is the same in both: a turn of the screen draws nothing again.)
   */
  function split(/** @type {Frame} */ { pools }) {
    ruler.font = `700 13px ${getComputedStyle(figure).fontFamily}`;
    // (A pool is named where its words fit both ways.)
    const fits = (/** @type {Pool} */ p) => p.share * ROW >= 21 && p.share * COLUMN >= Math.max(...p.name.split(" ").map((w) => ruler.measureText(w).width)) + 8;
    const named = pools.filter((p) => p.slug !== "unknown");
    // (A pool too thin to carry its name is a dimmed slice of its colour; the slices share one label, which leads to the list of all.)
    const thin = named.findIndex((p) => !fits(p)), whole = thin < 0 ? named : named.slice(0, thin), slim = named.slice(whole.length);
    return { whole, slim, rest: slim.reduce((s, p) => s + p.share, 0) };
  }
  /** The small ones of a frame, by name, each with its slice's colour and leading to its pool. */
  function small(/** @type {Frame} */ of) {
    const { whole, slim } = split(of), more = slim.length - NAMED, name = (/** @type {Pool} */ p) => el("a", { className: tint(p.slug), href: poolHref(p.slug) }, el("b", {}, p.name), ` ${pct(p.share, 1)}`);
    return el("p", { className: of === frame ? "now" : "" }, ...(slim.length ? [el("span", {}, `The ${whole.length ? plural(slim.length, "other") : plural(slim.length, "pool")}`), ...slim.slice(0, NAMED).map(name)] : []), more > 0 ? el("a", { className: "more", href: "#all" }, `${grouped(more)} more`) : null);
  }
  /** @type {Frame} */
  let frame;
  function draw(/** @type {Frame} */ next, /** @type {Frame[]} */ frames) {
    frame = next;
    const named = frame.pools.filter((p) => p.slug !== "unknown"), reached = reach(named, frame.total), lead = reached?.count ?? 0, unknown = frame.pools.find((p) => p.slug === "unknown");
    say.replaceChildren(...verdict(reached, named).flatMap((s, i) => (i ? [" ", el("span", {}, s)] : [el("span", {}, s)])));
    const first = named.slice(0, lead);
    told.replaceChildren(...(reached ? [lead <= 4 ? el("b", {}, list.format(first.map((p) => p.name))) : `The ${grouped(lead)} largest pools`, ` found ${pct(reached.sum / frame.total, 1)} of ${during(frame)}.`] : [`The pools found these of ${during(frame)}.`]));
    const { whole, slim, rest } = split(next), thin = whole.length;
    figure.replaceChildren(el("ol", {}, whole.map((p, i) => el("li", { className: `band ${tint(p.slug)}${i < lead ? " on" : ""}`, "data-slug": p.slug, style: { "--share": p.share } },
        el("a", { href: poolHref(p.slug), ariaLabel: `${p.name}: ${plural(p.blocks, "block")}, ${pct(p.share, 1)}` }, logo(p.slug, p.name, i < lead ? "tint" : "dark"), el("b", {}, p.name), el("i", { className: "open" }), el("strong", {}, pct(p.share, 1))))),
      slim.length ? el("li", { className: "slices", style: { "--share": rest } }, slim.map((p, i) => el("i", { className: `${tint(p.slug)}${thin + i < lead ? " on" : ""}`, "data-slug": p.slug, style: { "--share": p.share } })), rest >= LABEL ? el("a", { href: "#all" }, el("b", {}, plural(slim.length, whole.length ? "other" : "pool")), el("strong", {}, pct(rest, 1))) : null) : null,
      unknown ? el("li", { className: "band none", style: { "--share": unknown.share } }, unknown.share >= LABEL ? el("span", {}, el("b", {}, "No known pool"), el("strong", {}, pct(unknown.share, 1))) : null) : null));
    // (Every period's line lies in one place, the asked one's shown: nothing under it moves.)
    others.replaceChildren(...frames.map(small));
  }
  return { say, figure, told, others, draw,
    /** The band of the pool that just found a block lights up once. */
    land: (/** @type {string} */ slug) => figure.querySelector(`[data-slug="${CSS.escape(slug)}"]`)?.classList.add("landed") };
}
