// @ts-check
// The page's own count, month by month: the largest pools of each stacked until they have half, so a column's pieces are how many it
// took and its foot is the leader. Under it, the months a single pool came nearest to half.
import { monthDate } from "./data.js";
import { reach, word } from "./half.js";
import { el, logo, monthYear, pct, poolHref, reading, reads, tint } from "./kit.js";

const long = new Intl.DateTimeFormat("en-US", { month: "long", year: "numeric", timeZone: "UTC" }), said = (/** @type {number} */ m) => long.format(monthDate(m));
/** How high the drawing goes: a share no month's stack passes by much. */
const TOP = 0.75;

/**
 * @param {{ total: number[], pools: Map<string, number[]> }} read whole months (`finished`) @param {import("/assets/pools/names.js").NameOf} nameOf
 */
export function months({ total, pools }, nameOf) {
  let height = -1;
  /** Each month's last block: a month that saw a pool's new name says the new. */
  const ends = total.map((blocks) => (height += blocks)), name = (/** @type {string} */ slug, /** @type {number} */ month) => nameOf(slug, ends[month]), list = new Intl.ListFormat("en-GB");
  const all = total.map((blocks, month) => {
    const ranked = [...pools].filter(([slug, found]) => slug !== "unknown" && found[month] > 0).map(([slug, found]) => ({ slug, blocks: found[month], share: found[month] / blocks })).sort((a, b) => b.blocks - a.blocks);
    return { month, ranked, half: reach(ranked, blocks) };
  });
  // (From the first month its named pools reach half: before, most blocks name none.)
  const from = all.findLastIndex((m) => !m.half) + 1, shown = all.slice(from), least = Math.min(...shown.map((m) => /** @type {{ count: number }} */ (m.half).count));
  /** The longest unbroken stretch of months it took the fewest pools. */
  let best = { n: 0, at: 0 };
  for (let i = 0, n = 0; i < shown.length; i++) (n = shown[i].half?.count === least ? n + 1 : 0), n >= best.n && n && (best = { n, at: i - n + 1 });

  const canvas = el("canvas", {}), faces = el("div", { className: "reigns", ariaHidden: "true" }), years = el("div", { className: "years", ariaHidden: "true" }), plot = el("div", { className: "months" }, canvas, faces, el("span", { className: "line" }, el("em", {}, "half"))), line = reading();
  /** @type {Map<string, string>} each pool's colour as the panel draws it */
  const colours = new Map();
  let wide = 0, on = -1;
  function paint() {
    const tall = plot.clientHeight, d = devicePixelRatio || 1, g = /** @type {CanvasRenderingContext2D} */ (canvas.getContext("2d")), W = Math.round(wide * d), H = Math.round(tall * d);
    if (canvas.width !== W || canvas.height !== H) (canvas.width = W), (canvas.height = H);
    g.clearRect(0, 0, W, H);
    const step = W / shown.length, gap = step >= 5 * d ? Math.round(d) : 0;
    shown.forEach((m, i) => {
      const x = Math.round(i * step), w = Math.round((i + 1) * step) - x - gap;
      g.globalAlpha = on < 0 || on === i ? 1 : 0.4;
      let sum = 0;
      for (const p of m.ranked.slice(0, m.half?.count)) {
        const y0 = Math.round(H - (sum / TOP) * H), y1 = Math.round(H - ((sum += p.share) / TOP) * H);
        (g.fillStyle = colours.get(p.slug) ?? "#8a8279"), g.fillRect(x, y1 + Math.max(1, Math.round(d)), w, y0 - y1 - Math.max(1, Math.round(d)));
      }
    });
    g.globalAlpha = 1;
  }
  function lay() {
    wide = plot.clientWidth;
    const probe = plot.appendChild(el("i", {}));
    for (const m of shown) for (const p of m.ranked.slice(0, m.half?.count)) if (!colours.has(p.slug)) (probe.className = tint(p.slug)), colours.set(p.slug, getComputedStyle(probe).getPropertyValue("--c") && ((probe.style.color = "var(--c)"), getComputedStyle(probe).color));
    probe.remove();
    // (The leader's face at the foot of its reign, where the reign is wide enough for one.)
    const reigns = [], size = wide >= 700 ? 22 : 15;
    for (let i = 0; i < shown.length; ) {
      let n = 1;
      while (shown[i + n]?.ranked[0].slug === shown[i].ranked[0].slug) n++;
      if ((n / shown.length) * wide >= size + 3) reigns.push(el("span", { className: tint(shown[i].ranked[0].slug), style: { left: `${((i + n / 2) / shown.length) * 100}%` } }, logo(shown[i].ranked[0].slug, name(shown[i].ranked[0].slug, shown[i].month), "tint")));
      i += n;
    }
    faces.replaceChildren(...reigns);
    const every = wide >= 700 ? 1 : 3;
    years.replaceChildren(...shown.flatMap((m, i) => (m.month % 12 === 0 && (2009 + m.month / 12) % every === 2026 % every ? [el("i", { style: { "--at": `${(i / shown.length) * 100}%` } }, String(2009 + m.month / 12))] : [])));
    paint();
  }
  const rest = () => line.replaceChildren(el("span", {}, "Each column is a month, its largest pool at the bottom. Touch one to read it."));
  rest();
  reads(plot, { label: "How many pools it took to have half, by month", count: () => shown.length, start: () => shown.length - 1, at: (x) => Math.min(shown.length - 1, Math.max(0, Math.floor((x / plot.clientWidth) * shown.length))),
    show(i) {
      (on = i), paint();
      if (i < 0) return rest();
      const m = shown[i], lead = m.ranked.slice(0, m.half?.count);
      line.replaceChildren(el("b", {}, monthYear(monthDate(m.month))), ` ${lead.map((p) => `${name(p.slug, m.month)} ${pct(p.share)}`).join(", ")}`);
    } });
  new ResizeObserver(() => plot.clientWidth !== wide && lay()).observe(plot);

  const [a, b] = [shown[best.at].month, shown[best.at + best.n - 1].month], last = shown.at(-1), now = last?.half?.count ?? 0;
  const since = shown.findLastIndex((m) => m.half?.count !== now) + 1;
  const history = [el("h2", {}, `${least === 1 ? "One pool was" : `${word(least)} were`} enough from ${said(a)} to ${said(b)}.`), el("div", { className: "panel edge" }, line, plot, years),
    el("p", { className: "sub" }, `Each full month's largest pools, stacked until they have half of its blocks. ${now === least ? "" : `Since ${said(shown[since].month)} it takes ${word(now).toLowerCase()}. `}Before ${said(shown[0].month)}, too many blocks name no pool to say.`)];

  // The nearest a single pool came: the three highest months, a pool each.
  /** @type {Map<string, { share: number, month: number }>} */
  const peaks = new Map();
  for (const { month, ranked } of all) if (ranked[0] && ranked[0].share > (peaks.get(ranked[0].slug)?.share ?? 0)) peaks.set(ranked[0].slug, { share: ranked[0].share, month });
  const top = [...peaks].sort((x, y) => y[1].share - x[1].share).slice(0, 4), [first, high] = top[0];
  const calls = [el("h2", {}, high.share * 2 >= 1 ? `${name(first, high.month)} had half: ${pct(high.share)}, in ${said(high.month)}.` : `The nearest one pool came to half: ${pct(high.share)}.`),
    el("div", { className: "panel edge" }, el("ol", { className: "calls" }, top.map(([slug, m]) => el("li", { className: tint(slug) }, el("a", { href: poolHref(slug) }, el("span", { className: "fill", style: { "--share": m.share } }), logo(slug, name(slug, m.month), "tint"), el("b", {}, name(slug, m.month)), el("strong", {}, pct(m.share)), el("time", {}, said(m.month))))), el("li", { className: "line", ariaHidden: "true" }, el("em", {}, "half")))),
    el("p", { className: "sub" }, `Each pool's best month: the share of that month's blocks it found by itself. ${list.format(top.map(([slug, m]) => name(slug, m.month)))} came closest.`)];
  return { history, calls };
}
