// @ts-check
// The Miners page, one point to a screen: the blocks as they are found, then who finds them and how few have half, then the same
// question over a day, a week, every month; then who pays the miners and who chooses what goes in; then every pool there has been.
import * as data from "./data.js";
import { belt } from "./belt.js";
import { choices } from "./choices.js";
import { lists } from "./lists.js";
import { half } from "./half.js";
import { months } from "./months.js";
import { namedPools, poolNames } from "/assets/pools/names.js";
import { order, weeks } from "./order.js";
import { pays, unclaimed } from "./money.js";
import { faces, later, near } from "./parts.js";
import { lineChart, share } from "./chart.js";
import { monthYear } from "/modules/bitview-charts/dates.js";
import { brand, el, frameSwitch, grouped, live, logo, pct, plural, poolHref, short, tint } from "./kit.js";

/** Every pool of the past week, with what it found in the week before: who gained, who lost, and whether luck would do as much. */
function table(/** @type {Map<string, string>} */ names) {
  const say = el("h2", {}), rows = el("ol", { className: "table" }), told = el("p", { className: "sub" });
  return { nodes: [say, el("div", { className: "panel" }, el("p", { className: "reading one" }, el("span", {}, "Past seven days, against the seven before.")), rows), told],
    draw(/** @type {{ slug: string, time: number }[]} */ blocks) {
      const [now, before] = weeks(blocks), pools = [...new Set([...now.slugs, ...before.slugs])].filter((s) => s !== "unknown").map((slug) => {
        const [n, m] = [now.of(slug), before.of(slug)], [p, q] = [n / now.total, m / before.total];
        // (How many times what luck alone would move it by: each week's count wavers as a draw of its blocks does.)
        return { slug, n, p, by: p - q, luck: Math.abs(p - q) / Math.sqrt((p * (1 - p)) / now.total + (q * (1 - q)) / before.total) };
      }).sort((a, b) => b.n - a.n || a.slug.localeCompare(b.slug));
      const name = (/** @type {string} */ slug) => names.get(slug) ?? slug, up = pools.reduce((a, b) => (b.by > a.by ? b : a)), down = pools.reduce((a, b) => (b.by < a.by ? b : a)), real = pools.filter((p) => p.luck > 3);
      // (The ten largest, and the two the sentence names; the rest is one row that leads to the list of all. The blocks of no
      // known pool have a last row of their own, leading nowhere, so that the table adds up to the week's blocks.)
      const shown = pools.filter((p, i) => i < 10 || p === up || p === down), small = pools.filter((p) => !shown.includes(p)), sum = (/** @type {"n" | "p" | "by"} */ key) => small.reduce((s, p) => s + p[key], 0);
      const nameless = now.of("unknown"), share = nameless / now.total, change = share - before.of("unknown") / before.total;
      const cells = (/** @type {Node} */ mark, /** @type {string} */ words, /** @type {number} */ n, /** @type {number} */ p, /** @type {number} */ by, go = "go") => [mark, el("b", { className: go }, words), el("small", {}, plural(n, "block")), el("strong", {}, n ? pct(p, 1) : "0%"),
        el("span", { className: `by ${Math.abs(by) < 0.0005 ? "" : "moved"}` }, Math.abs(by) < 0.0005 ? "same" : `${by > 0 ? "+" : "−"}${(Math.abs(by) * 100).toFixed(1)}`)];
      say.textContent = real.length ? `${name(up.slug)} gained most this week. ${name(down.slug)} lost most.` : "No pool's share moved by more than luck this week.";
      rows.replaceChildren(...shown.map((p) => el("li", { className: tint(p.slug) }, el("a", { href: poolHref(p.slug) }, el("span", { className: "n", ariaHidden: "true" }, String(pools.indexOf(p) + 1)), ...cells(logo(p.slug, name(p.slug), "dark"), name(p.slug), p.n, p.p, p.by)))),
        ...(small.length ? [el("li", { className: "rest" }, el("a", { href: "#all" }, ...cells(el("span", { className: "logo" }), plural(small.filter((p) => p.n).length, "other"), sum("n"), sum("p"), sum("by"))))] : []),
        ...(nameless || change ? [el("li", { className: "rest" }, el("a", {}, ...cells(el("span", { className: "logo" }), "No known pool", nameless, share, change, "")))] : []));
      told.textContent = real.length ? `Luck alone moves every pool a little from one week to the next. ${new Intl.ListFormat("en-GB").format(real.map((p) => name(p.slug)))} moved by more than that.` : "Finding a block is partly luck, so every pool's share moves a little from one week to the next.";
    } };
}

/** All pools, each a line from the month of its first block to that of its last, once `read` has them. */
function directory(/** @type {data.Pool[]} */ pools, /** @type {() => Promise<Awaited<ReturnType<typeof data.months>>>} */ read) {
  const list = el("ol", { className: "pools" }), find = el("input", { type: "search", placeholder: `Find one of ${pools.length} pools`, ariaLabel: "Find a pool", autocomplete: "off" });
  /** @type {Map<string, { first: number, last: number }>} */
  const spans = new Map();
  /** The names a pool had before, once read. @type {(slug: string) => string[]} */
  let formerly = () => [];
  // (The largest fifteen, until a press asks for them all; a search looks through every one.)
  const FEW = 15;
  let count = 1, order = "blocks", most = history.state?.all ? Infinity : FEW;
  const every = el("button", { type: "button", className: "every", onclick: () => open(FEW) }, `Show all ${pools.length} pools`);
  /** Lists them all, the keyboard on the row at `from`. (Kept with the page's place in the history, as the period is.) */
  const open = (/** @type {number} */ from) => ((most = Infinity), history.replaceState({ ...history.state, all: true }, ""), draw(), list.querySelectorAll("a")[from]?.focus({ preventScroll: true }));
  // ("9 others", further up, lead to pools beyond the fifteen: a step within the page, with no entry of its own in the history.)
  addEventListener("click", (event) => {
    if (event.metaKey || event.ctrlKey || event.shiftKey || !/** @type {Element} */ (event.target).closest('a[href="#all"]')) return;
    event.preventDefault(), open(0), document.getElementById("all")?.scrollIntoView();
  });
  const sorts = [{ key: "blocks", label: "Most blocks" }, { key: "first", label: "Oldest" }, { key: "name", label: "A to Z" }], pick = frameSwitch(sorts, sorts[0], (s) => ((order = s.key), draw()));
  pick.ariaLabel = "Order";
  function draw() {
    const q = find.value.trim().toLowerCase(), first = (/** @type {data.Pool} */ p) => spans.get(p.slug)?.first ?? Infinity;
    const was = (/** @type {data.Pool} */ p) => (p.name.toLowerCase().includes(q) ? undefined : formerly(p.slug).find((name) => name.toLowerCase().includes(q)));
    const rows = pools.filter((p) => p.name.toLowerCase().includes(q) || was(p)).sort((a, b) => (order === "name" ? a.name.localeCompare(b.name) : (order === "first" && first(a) - first(b)) || b.blocks - a.blocks));
    every.hidden = Boolean(q) || rows.length <= most;
    list.replaceChildren(...rows.slice(0, q ? Infinity : most).map((p) => {
      // (Still at it: a block this month or last, as this one may have only begun.)
      const span = spans.get(p.slug), old = was(p), alive = span && span.last >= count - 2;
      return el("li", {}, el("a", { href: poolHref(p.slug) }, logo(p.slug, p.name), el("span", { className: "name" }, old ? `${p.name}, once ${old}` : p.name),
        el("span", { className: `life${alive ? " alive" : ""}`, title: span ? `${monthYear(data.monthDate(span.first))} to ${alive ? "today" : monthYear(data.monthDate(span.last))}` : null }, span && el("i", { style: { left: `${(span.first / count) * 100}%`, width: `max(3px, ${((span.last - span.first + 1) / count) * 100}%)` } })),
        el("b", {}, short(p.blocks))));
    }));
    list.dataset.empty = rows.length ? "" : "No pool by that name.";
  }
  find.addEventListener("input", draw);
  draw();
  const close = near(list, "100% 0px");
  close.then(namedPools).then((named) => ((formerly = (slug) => (named.get(slug)?.former_names ?? []).map(({ name }) => name)), draw()), console.error);
  close.then(read).then(({ total, pools: found }) => {
    count = total.length;
    for (const [slug, months] of found) spans.set(slug, { first: months.findIndex((n) => n > 0), last: months.findLastIndex((n) => n > 0) });
    draw();
  }, console.error);
  return el("div", { className: "directory" }, el("div", { className: "tools" }, find, pick),
    el("div", { className: "scale", ariaHidden: "true" }, el("span", {}), el("span", { className: "years" }, [2009, 2013, 2017, 2021, 2025].map((y) => el("i", { style: { left: `${((Date.UTC(y, 0, 1) - Date.UTC(2009, 0, 1)) / (Date.now() - Date.UTC(2009, 0, 1))) * 100}%` } }, String(y)))), el("span", {}, "blocks")), list, every);
}

/** OCEAN, whose miners can choose for themselves, over the past two years. (Named here: the server doesn't yet say which pools let them.) */
async function ocean() {
  const [read, sv2] = await Promise.all([data.get("/api/series/pool_ocean_block_share_1m/day1?start=-730"), data.get("/api/series/stratum_v2_tagged_block_count_cumulative/height/latest")]);
  // (A day with no share is a gap in the line, not a 0.)
  const values = /** @type {(number | null)[]} */ (read.data).map((v) => (v === null ? null : v / 100)), known = /** @type {number[]} */ (values.filter((v) => v !== null)), host = el("div", {});
  lineChart(host, { start: read.start, series: [{ name: "OCEAN's share of each 30 days", tone: "shared", values }], max: Math.max(0.05, Math.ceil(Math.max(...known) * 50) / 50), format: share, area: true, height: 220 });
  return [el("h2", {}, `At OCEAN, miners can choose the transactions themselves. It found ${pct(/** @type {number} */ (known.at(-1)), 1)} of the month's blocks.`), el("div", { className: "panel card edge" }, host),
    el("p", { className: "sub" }, `The chain doesn't show which miners do. Stratum V2, a newer way for pools and miners to talk, lets them choose too: ${plural(sv2, "block")} so far ${sv2 === 1 ? "carries" : "carry"} its mark.`)];
}

/**
 * Keeps the reader's place when the screen turns or folds, here or while a pool's page was open: what was last pressed, while it is still
 * in view, or else what stands in the middle, stays as far down the screen as it was.
 */
function keepPlace(/** @type {HTMLElement} */ app) {
  // (A turn comes as several resizes, the width often before the height: each puts the place back, and none is taken for a scroll.)
  const TURN = 500, parts = [...app.querySelectorAll("section")];
  /** @type {{ node: Element, within: number, down: number } | undefined} */
  let spot;
  /** @type {Element | null} */
  let pressed = null;
  let wide = innerWidth, turned = -TURN;
  const turning = () => performance.now() - turned < TURN;
  const mark = () => {
    if (turning()) return;
    const box = pressed?.getBoundingClientRect(), seen = box && box.bottom > 0 && box.top < innerHeight;
    const node = seen ? pressed : document.elementFromPoint(innerWidth / 2, innerHeight / 2)?.closest(".half, .belt, li, .panel, h1, h2, h3, p, section");
    if (!node || !app.contains(node) || scrollY < 8) return (spot = undefined);
    const { top, height } = node.getBoundingClientRect(), down = seen ? (top + height / 2) / innerHeight : 0.5;
    spot = { node, down, within: (down * innerHeight - top) / height };
  };
  // (Once the drawings have taken their new size.)
  const put = (then = () => {}) => requestAnimationFrame(() => requestAnimationFrame(() => {
    if (!spot?.node.isConnected) return;
    const { top, height } = spot.node.getBoundingClientRect();
    scrollBy({ top: top + spot.within * height - spot.down * innerHeight, behavior: "instant" });
    then();
  }));
  addEventListener("click", (event) => {
    pressed = /** @type {Element} */ (event.target).closest("button, a, .reads"), mark();
    const part = spot && parts.findIndex((s) => s.contains(/** @type {typeof spot & {}} */ (spot).node));
    if (pressed?.matches('a:not([href="#all"])')) history.replaceState({ ...history.state, spot: spot && part !== undefined && part >= 0 ? { part, nth: [...parts[part].querySelectorAll("a")].indexOf(/** @type {HTMLAnchorElement} */ (spot.node)), within: spot.within, down: spot.down } : null }, "");
  });
  addEventListener("scrollend", mark);
  addEventListener("resize", () => {
    if (innerWidth !== wide) (wide = innerWidth), (turned = performance.now());
    if (turning()) put();
  });
  // (Back from a pool's page: the place the page's head keeps is a number of pixels, right for the shape the screen had and the parts read
  // by then. It is given the new one, and lets go. The link is found again by its number among its section's: the rows' other parts come later.)
  const left = history.state?.spot;
  if (!left) return;
  spot = { node: parts[left.part].querySelectorAll("a")[left.nth] ?? parts[left.part], within: left.within, down: left.down };
  turned = performance.now(), put(() => /** @type {any} */ (window).entryPlace.start(location.pathname + location.search, scrollY, { replace: true, state: { spot: null } }));
}

export async function main(/** @type {HTMLElement} */ app) {
  let [frames, latest, blocks] = await Promise.all([data.frames(), data.blocks(), data.lately(), faces()]);
  const names = new Map(frames[4].pools.map((p) => [p.slug, p.name])), all = frames[4].pools.filter((p) => p.slug !== "unknown"), slugs = frames[4].pools.map((p) => p.slug);
  // (The period picked is kept with the page's place in the history: a pool opened and left, or a reload, comes back to it.)
  let key = history.state?.period ?? "1w";
  const opening = belt(latest, data.blocks);
  const current = () => /** @type {data.Frame} */ (frames.find((f) => f.key === key)), found = half(), day = order(names), week = table(names);
  /** @type {ReturnType<typeof data.months> | undefined} */
  let asked;
  // (Read once for the four parts drawn from it; a failed read is tried again by the next that needs it.)
  const monthly = () => (asked ??= data.months(slugs).catch((error) => ((asked = undefined), Promise.reject(error))));
  const finished = () => monthly().then(data.finished);
  /** @type {Promise<ReturnType<typeof months>> | undefined} */
  let drawn;
  const byMonth = () => (drawn ??= Promise.all([finished(), poolNames()]).then(([m, nameOf]) => months(m, nameOf)).catch((error) => ((drawn = undefined), Promise.reject(error))));
  const shareOf = (/** @type {string} */ slug) => frames[1].pools.find((p) => p.slug === slug)?.share ?? 0;
  /** Draws the counts. What the keyboard is on is drawn anew with them: the link that takes its place takes its focus. */
  const count = () => {
    const held = document.activeElement, within = held?.closest("section"), to = held?.getAttribute("href");
    found.draw(current(), frames), day.draw(blocks, shareOf), week.draw(blocks);
    if (held?.isConnected === false) [.../** @type {NodeListOf<HTMLElement>} */ (within?.querySelectorAll(`a[href="${to}"]`))].some((link) => (link.focus({ preventScroll: true }), link === document.activeElement));
  };
  const part = (/** @type {(Node | string)[]} */ ...nodes) => el("section", {}, ...nodes);
  app.replaceChildren(
    el("header", { className: "bar" }, brand(false)),
    el("main", { className: "miners" },
      opening.node,
      el("section", { className: "found" }, el("div", { className: "head" }, found.say, frameSwitch(frames, current(), (f) => ((key = f.key), history.replaceState({ ...history.state, period: key }, ""), found.draw(current(), frames)))), found.figure, found.told, found.others),
      part(...day.nodes),
      part(...week.nodes),
      part(later(() => byMonth().then((h) => h.history))),
      part(later(() => byMonth().then((h) => h.calls))),
      part(later(pays)),
      part(later(() => finished().then((m) => lists(m, frames[1])))),
      part(later(ocean)),
      part(el("h2", {}, "A pool decides what goes in its blocks."), later(() => choices(frames[2], frames[3]))),
      el("section", { id: "unclaimed" }, later(unclaimed)),
      el("section", { id: "all" }, el("h2", {}, `${grouped(all.length)} pools have found a block.`), directory(all, monthly)),
    ),
  );
  count(), opening.start(), keepPlace(app);
  const landed = (/** @type {any} */ block, /** @type {boolean} */ seen) => seen && found.land(block.extras?.pool?.slug ?? "unknown");
  let last = latest[0].height;
  live(async (height, watched) => {
    // (Away for most of a day: too much to put back in place, the page starts over.)
    if (height - last > 100) return location.reload();
    // (All read before any is drawn: one that fails leaves the page as it was, and the block is asked for again.)
    const [fresh, f, b] = await Promise.all([data.blocks(), data.frames(), data.lately()]);
    // (The height can come before the list or the counts have its block.)
    if (fresh[0].height < height || /** @type {{ height: number }} */ (b.at(-1)).height < fresh[0].height) return false;
    while (fresh.at(-1).height > last + 1) fresh.push(...(await data.blocks(fresh.at(-1).height - 1)));
    (frames = f), (blocks = b), (last = fresh[0].height);
    await opening.add(fresh, watched, (block, seen) => (count(), landed(block, seen)));
  }, latest[0].height, (lost) => opening.lose(lost));
}
