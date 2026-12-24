// @ts-check
// The last 144 blocks, about a day of them, in the order they were found, newest first: a square each in its pool's colour, a run
// of one pool's joined, the longest one ringed.
import { word } from "./half.js";
import { el, grouped, logo, pct, poolHref, reading, reads, tint } from "./kit.js";

const DAY = 144;
const clock = new Intl.DateTimeFormat("en-GB", { hour: "2-digit", minute: "2-digit" });
/** How often luck gives a pool with `share` of the blocks a run of `n` or more within a day of them, said plainly. */
function often(/** @type {number} */ share, /** @type {number} */ n) {
  const days = 1 / (1 - Math.exp(-DAY * share ** n * (1 - share)));
  return days < 1.75 ? "most days" : days < 10 ? `about one day in ${word(Math.round(days)).toLowerCase()}` : `about one day in ${grouped(days < 100 ? Math.round(days / 5) * 5 : Number(days.toPrecision(1)))}`;
}

/** `blocks`, oldest first; `share`, a pool's share of the week. */
export function order(/** @type {Map<string, string>} */ names) {
  const say = el("h2", {}), grid = el("div", { className: "squares" }), line = reading("one"), told = el("p", { className: "sub" });
  /** @type {{ height: number, slug: string, time: number }[]} */
  let day = [], across = 0, wide = 0, on = -1;
  const columns = () => (grid.clientWidth >= 1800 ? 36 : grid.clientWidth >= 900 ? 24 : grid.clientWidth >= 520 ? 18 : 12);
  const name = (/** @type {string} */ slug) => (slug === "unknown" ? "No known pool" : (names.get(slug) ?? slug)), rest = () => line.replaceChildren(el("span", {}, "Newest first. Touch a square to read it."));
  const ring = el("i", { className: "ring" });
  function lay() {
    across = columns();
    grid.style.setProperty("--across", String(across)), grid.style.setProperty("--cell", `${grid.clientWidth / across}px`), (wide = grid.clientWidth);
    let best = { n: 0, at: 0 };
    for (let i = 0, n = 0; i < day.length; i++) (n = i && day[i].slug === day[i - 1].slug ? n + 1 : 1), n > best.n && day[i].slug !== "unknown" && (best = { n, at: i - n + 1 });
    // (A run is one piece as long as its blocks, cut where the row ends.)
    const pieces = [];
    for (let i = 0; i < day.length; ) {
      let n = 1;
      while (day[i + n]?.slug === day[i].slug && (i + n) % across) n++;
      const longest = best.n > 1 && i >= best.at && i < best.at + best.n;
      pieces.push(el("i", { className: `${tint(day[i].slug)}${longest ? " longest" : ""}`, style: { "grid-column": `span ${n}` } }, day[i].slug === "unknown" ? null : logo(day[i].slug, name(day[i].slug), "tint")));
      i += n;
    }
    grid.replaceChildren(...pieces, ring);
    ring.hidden = true;
    return best;
  }
  /** A square read out in the line and ringed, or the line at rest. */
  const show = (/** @type {number} */ i) => {
    (on = i), (ring.hidden = i < 0);
    if (i < 0) return rest();
    ring.style.translate = `calc(var(--cell) * ${i % across}) calc(var(--cell) * ${Math.floor(i / across)})`;
    const b = day[i];
    line.replaceChildren(el("a", { className: "go", href: `/explorer/block/${b.height}` }, grouped(b.height)), " ", b.slug === "unknown" ? "no known pool" : el("a", { href: poolHref(b.slug) }, name(b.slug)), `, ${clock.format(b.time * 1000)}`);
  };
  const reset = reads(grid, { label: "The last 144 blocks, newest first", count: () => day.length, start: () => 0, row: () => across,
    at: (x, y) => Math.floor((y / grid.clientHeight) * Math.ceil(day.length / across)) * across + Math.min(across - 1, Math.max(0, Math.floor((x / grid.clientWidth) * across))), show });
  new ResizeObserver(() => day.length && grid.clientWidth !== wide && (lay(), show(on))).observe(grid);
  return { nodes: [say, el("div", { className: "panel edge" }, line, grid), told],
    draw(/** @type {{ height: number, slug: string, time: number }[]} */ blocks, /** @type {(slug: string) => number} */ share) {
      day = blocks.slice(-DAY).reverse();
      const best = lay(), slug = day[best.at].slug, p = share(slug);
      reset();
      say.textContent = best.n > 1 ? `${name(slug)} found ${word(best.n).toLowerCase()} in a row.` : "No pool found two in a row.";
      told.textContent = `The last ${DAY} blocks, about a day of them.${best.n > 2 && p ? ` By luck alone, a pool with ${pct(p)} of the blocks finds ${word(best.n).toLowerCase()} in a row ${often(p, best.n)}.` : ""}`;
    } };
}
/** The seven days to now, and the seven before. */
export function weeks(/** @type {{ slug: string, time: number }[]} */ blocks) {
  const WEEK = 7 * 86400, now = Date.now() / 1000, tally = (/** @type {number} */ from, /** @type {number} */ to) => {
    const counts = new Map(), list = blocks.filter((b) => b.time > from && b.time <= to);
    for (const b of list) counts.set(b.slug, (counts.get(b.slug) ?? 0) + 1);
    return { total: list.length, of: (/** @type {string} */ slug) => counts.get(slug) ?? 0, slugs: [...counts.keys()] };
  };
  return [tally(now - WEEK, Infinity), tally(now - 2 * WEEK, now - WEEK)];
}
