// @ts-check
// What the Miners pages build with: elements, the site's number and time writing, a pool's logo and the facts of one
// pool. No look lives here: miners.css has it.
import { LOGOS, LIGHT, logo as logoFile } from "/assets/pools/logos.js";
import { dayDate, get, tagText } from "./data.js";

/**
 * Each pool's own colour, as its logo draws it (pools whose logo is black and white have none and stay neutral). It is
 * the colour visitors already know the pool by, so a pool and every builder that is a pool wear it everywhere. Logos
 * near one another in colour are told apart by lightness, since they often stand side by side: of the four ambers SpiderPool is the
 * lightest yellow, WhitePool ivory, MARA deep gold and Luxor brown; Braiins's teal is darker than ViaBTC's, SECPOOL's violet lighter
 * than F2Pool's blue. BTC Guild and GHash.IO left no logo: each has a colour of its own here, for the years they led.
 */
const BRAND = {
  "1thash": "#2d5df9", antpool: "#10ac7c", arkpool: "#e9de26", binancepool: "#f0b90b", bitcoincom: "#00c58a", bitfufupool: "#f6ac00", bitfury: "#eabd26",
  braiinspool: "#007d87", braiinssolo: "#007d87", btcguild: "#b9aea2", btclab: "#fc941c", btctop: "#3490be", cloverpool: "#5e9d31", dmnd: "#ee4136", emcdpool: "#573fdd",
  est3lar: "#ca2121", f2pool: "#4062ff", foundryusa: "#ff8200", ghashio: "#d8708f", huobipool: "#27abe0", innopolistech: "#ff3333", kucoinpool: "#54ac93", luxor: "#8a5a00",
  marapool: "#cf8a00", maxipool: "#f99f00", minerium: "#053ea1", miningsquared: "#ffb900", mononaut: "#22676d", neopool: "#189cd8", nicehash: "#fbc241",
  ocean: "#72bbff", okexpool: "#003af2", okkong: "#f9c300", pegapool: "#0fcb97", phoenix: "#ca5001", poolin: "#036eb7", publicpool: "#f39951",
  rawpool: "#004bf2", sbicrypto: "#0065f5", secpool: "#9a68ff", sigmapoolcom: "#5743a5", solopoolcom: "#fa7902", spiderpool: "#ffd02e", terrapool: "#189c49",
  titan: "#304ffe", trustpool: "#2081ff", ultimuspool: "#1652ee", viabtc: "#52cbca", wayicn: "#0072ef", whitepool: "#efe2bd", wiz: "#3200d9",
};
/** A pool's colour class (`--c`, and `--c-ink` for what is written on it), or "rest" for a pool without one. */
export const tint = (/** @type {string} */ slug) => (slug in BRAND ? `c-${slug}` : "rest");
// (Each colour's lightness is held inside one band per ground, so every pool's colour carries the same weight and reads
// on the ground it is drawn on; ink, for the tiles it is written on, is white on a dark colour and black on a light one.)
const tints = new CSSStyleSheet();
tints.replaceSync(Object.entries(BRAND).map(([slug, hex]) => `.c-${slug}{--brand:${hex}}`).join("") +
  `${Object.keys(BRAND).map((slug) => `.c-${slug}`).join(",")}{--c:light-dark(oklch(from var(--brand) clamp(.45,l,.58) max(c,.105) h),oklch(from var(--brand) clamp(.5,l,.9) c h));--c-ink:oklch(from var(--brand) clamp(0,(.655 - clamp(.5,l,.9)) * 1000,1) 0 0)}`);
document.adoptedStyleSheets.push(tints);

/**
 * @param {string} tag @param {Record<string, any>} [props] @param {...(Node | string | null | false | undefined | (Node | string | null | false | undefined)[])} kids
 * @returns {any}
 */
export function el(tag, props = {}, ...kids) {
  const node = document.createElement(tag);
  for (const [key, value] of Object.entries(props)) {
    if (value == null || value === false) continue;
    if (key === "style") for (const [k, v] of Object.entries(value)) node.style.setProperty(k, String(v));
    else if (key.startsWith("aria")) node.setAttribute(`aria-${key.slice(4).toLowerCase()}`, String(value));
    else if (key in node) /** @type {any} */ (node)[key] = value;
    else node.setAttribute(key, String(value));
  }
  node.append(.../** @type {(Node | string)[]} */ (kids.flat().filter((k) => k != null && k !== false)));
  return node;
}

/** @param {string} tag @param {Record<string, any>} [attrs] @param {...(Node | string)} kids @returns {any} */
export function svg(tag, attrs = {}, ...kids) {
  const node = document.createElementNS("http://www.w3.org/2000/svg", tag);
  for (const [key, value] of Object.entries(attrs)) value != null && node.setAttribute(key, String(value));
  node.append(...kids);
  return node;
}

export const grouped = (/** @type {number} */ n) => Math.round(n).toLocaleString("en-US");
/** A share as a percent: whole from 10%, one decimal under, "<0.1%" for a sliver. */
export const pct = (/** @type {number} */ x, digits = x >= 0.0995 ? 0 : 1) => (x > 0 && x < 0.0005 ? "<0.1%" : `${(x * 100).toFixed(digits)}%`);
export const btc = (/** @type {number} */ v, digits = v >= 100 ? 0 : v >= 1 ? 2 : 3) => `${v.toLocaleString("en-US", { maximumFractionDigits: digits, minimumFractionDigits: digits })}\u00a0₿`;
export const short = (/** @type {number} */ v) => (v >= 1e6 ? `${(v / 1e6).toFixed(1)}M` : v >= 1e4 ? `${Math.round(v / 1e3)}k` : grouped(v));
export const hashrate = (/** @type {number} */ v) => `${(v / 1e18).toFixed(v >= 1e20 ? 0 : 1)} EH/s`;
const ago = (/** @type {number} */ seconds) => {
  const s = Math.max(0, Date.now() / 1000 - seconds);
  return s < 90 ? "just now" : s < 5970 ? `${Math.round(s / 60)} min ago` : s < 172800 ? `${Math.round(s / 3600)} h ago` : `${Math.round(s / 86400)} d ago`;
};
export const monthYear = (/** @type {Date} */ d) => d.toLocaleDateString("en-US", { month: "short", year: "numeric", timeZone: "UTC" });
export const fullDate = (/** @type {Date} */ d) => d.toLocaleDateString("en-US", { day: "numeric", month: "short", year: "numeric", timeZone: "UTC" });
export const plural = (/** @type {number} */ n, /** @type {string} */ one, many = `${one}s`) => `${grouped(n)} ${n === 1 ? one : many}`;
export const NUMBER_WORDS = ["No", "One", "Two", "Three", "Four", "Five", "Six", "Seven", "Eight", "Nine", "Ten"];

export const poolHref = (/** @type {string} */ slug) => `/miners/${slug}/`;
/** The pool this address names, or none on the main page. */
export const slugHere = location.pathname.match(/^\/miners\/([a-z0-9]+)\/?$/)?.[1];

/** Logos that fill their whole shape: cut out in one colour each would be a blob, so they keep their own colours everywhere. */
const SOLID = new Set(["bitcoincom", "braiinspool", "braiinssolo", "f2pool", "gdpool", "marapool", "miningsquared", "mononaut", "neopool", "okkong", "poolin", "publicpool", "rawpool", "secpool", "spiderpool", "wiz"]);
/**
 * A pool's mark: its logo for the ground it sits on, or its initials where it has none. On the pool's own colour ("tint"), where the
 * logo would melt into it, the logo is cut out in the ink written there.
 */
export function logo(/** @type {string} */ slug, /** @type {string} */ name, ground = /** @type {"auto" | "dark" | "tint"} */ ("auto")) {
  if (!LOGOS.has(slug) || slug === "unknown" || slug === "default") {
    const words = name.replace(/[^A-Za-z0-9 ]/g, "").replace(/([a-z])([A-Z])/g, "$1 $2").split(/\s+/).filter(Boolean), one = words[0] ?? "?";
    return el("span", { className: `logo initials${ground === "tint" ? " inked" : ""}`, ariaHidden: "true" }, (words.length > 1 ? words.map((w) => w[0]).join("") : one.slice(0, 2)).slice(0, 2).toUpperCase());
  }
  const dark = logoFile(slug, false);
  if (ground === "tint" && !SOLID.has(slug)) return el("i", { className: "logo cut", style: { "--logo": `url("${dark}")` } });
  return el("picture", { className: "logo" }, ground === "auto" && LIGHT.has(slug) && el("source", { media: "(prefers-color-scheme: light)", srcset: logoFile(slug, true) }), el("img", { src: dark, alt: "", loading: "lazy", decoding: "async" }));
}

/**
 * A picture whose marks are too small for a finger: whichever is under it is read out by `show` (-1: none), and stays read once the
 * finger lifts, so its line can be pressed. A mouse reads as it moves and lets go as it leaves; the arrow keys step from `start`.
 * `at` finds the mark at a point of the picture, in its own pixels.
 */
export function reads(/** @type {HTMLElement} */ node, /** @type {{ label: string, count: () => number, start: () => number, at: (x: number, y: number) => number, show: (i: number) => void, row?: () => number }} */ o) {
  let on = -1;
  const told = () => ((node.ariaValueNow = String((on < 0 ? o.start() : on) + 1)), (node.ariaValueMax = String(o.count())));
  const go = (/** @type {number} */ i) => i !== on && (o.show((on = i)), told());
  const point = (/** @type {PointerEvent} */ event) => {
    const box = node.getBoundingClientRect(), i = o.at(event.clientX - box.left, event.clientY - box.top);
    if (i >= 0 && i < o.count()) go(i);
  };
  (node.tabIndex = 0), (node.role = "slider"), (node.ariaLabel = o.label), (node.ariaValueMin = "1"), told(), node.classList.add("reads");
  node.addEventListener("pointerdown", point), node.addEventListener("pointermove", point);
  node.addEventListener("pointerleave", (event) => event.pointerType === "mouse" && go(-1));
  node.addEventListener("keydown", (event) => {
    const row = o.row?.() ?? 0, by = { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -row, ArrowDown: row }[event.key];
    if (event.key === "Escape") return go(-1);
    if (!by) return;
    event.preventDefault(), go(on < 0 ? o.start() : Math.max(0, Math.min(o.count() - 1, on + by)));
  });
  return () => ((on = -2), go(-1));
}
/** The line a picture is read in: its words at rest, or the mark read. */
export const reading = (/** @type {string} */ cls = "") => el("p", { className: `reading ${cls}`, ariaLive: "polite" });

/** A time as "12 min ago" (or "12 min"), kept current by `live`. */
export const when = (/** @type {number} */ time, bare = false) => el("span", { className: "ago", "data-at": time, "data-bare": bare ? "" : null }, bare ? ago(time).replace(" ago", "") : ago(time));

/**
 * Asks for the tip every five seconds and calls `onBlock` with its height each time the chain has grown, and with whether the page
 * watched all along (not hidden, not cut off since the last answer). Keeps every `when` on the page current. A failure is logged
 * once and told to `onLost`, until an answer comes again; a block whose reading failed, or that `onBlock` returns false for, not there yet, is asked for again.
 */
export function live(/** @type {(height: number, watched: boolean) => unknown} */ onBlock, /** @type {number} */ from, /** @type {(lost: boolean) => void} */ onLost = () => {}) {
  let tip = from, failing = false, heard = Date.now(), asking = false;
  const ask = async () => {
    if (document.hidden || asking) return;
    asking = true;
    for (const node of /** @type {NodeListOf<HTMLElement>} */ (document.querySelectorAll("[data-at]"))) node.textContent = "bare" in node.dataset ? ago(Number(node.dataset.at)).replace(" ago", "") : ago(Number(node.dataset.at));
    try {
      const height = await get("/api/blocks/tip/height"), watched = Date.now() - heard < 30_000;
      if (height > tip && (await onBlock(height, watched)) !== false) tip = height;
      heard = Date.now();
      if (failing) (failing = false), onLost(false);
    } catch (error) {
      if (!failing) (failing = true), console.error(error), onLost(true);
    } finally {
      asking = false;
    }
  };
  setInterval(ask, 5000);
  document.addEventListener("visibilitychange", ask);
}

/** What a full block (the API's) says in a line or two. */
export function blockFacts(/** @type {any} */ b) {
  const x = b.extras ?? {};
  return {
    height: /** @type {number} */ (b.height), time: /** @type {number} */ (b.timestamp), slug: x.pool?.slug ?? "unknown", name: x.pool?.slug === "unknown" ? "No known pool" : (x.pool?.name ?? "No known pool"),
    txs: /** @type {number} */ (b.tx_count), fees: (x.totalFees ?? 0) / 1e8, reward: (x.reward ?? 0) / 1e8, full: b.weight / 4e6, median: x.medianFee ?? 0, tag: tagText(x.coinbaseSignatureAscii ?? ""),
    match: /** @type {number | null} */ (x.matchRate ?? null), empty: b.tx_count === 1, bip54: !!x.coinbaseBip54, sv2: /sv2\//i.test(x.coinbaseSignatureAscii ?? ""), bip110: !!(b.version & 16) && b.version >>> 29 === 1,
  };
}

/**
 * One pool's record in plain values.
 * @param {Awaited<ReturnType<typeof import("./data.js").pool>>} p
 */
export function poolFacts(p) {
  const about = p.about, last = p.found.map(blockFacts), days = p.share.length;
  // Missing days are skipped, never read as zero; every series has a value on the pool's first day.
  const latest = (/** @type {(number | null)[]} */ v) => /** @type {number} */ (v.findLast((x) => x !== null));
  const peak = p.share.reduce((best, v, i) => (v !== null && v > /** @type {number} */ (p.share[best]) ? i : best), 0), year = p.daily.slice(-365), counted = year.filter((v) => v !== null);
  return {
    name: /** @type {string} */ (about.pool.name), link: /** @type {string} */ (about.pool.link), site: String(about.pool.link).replace(/^https?:\/\/(www\.)?|\/$/g, ""),
    addresses: /** @type {string[]} */ (about.pool.addresses), tags: /** @type {string[]} */ (about.pool.regexes), blocks: /** @type {number} */ (about.blockCount.all), first: dayDate(p.start), lastBlock: last[0],
    peak: { share: /** @type {number} */ (p.share[peak]), day: p.start + peak }, hashrate: latest(p.hashrate), earned: latest(p.coinbase), fees: latest(p.fees), month: latest(p.coinbaseMonth),
    empty: latest(p.empty), bip54: p.bip54.at(-1) ?? null, sv2: last.filter((b) => b.sv2).length, bip110: last.filter((b) => b.bip110).length,
    best: year.reduce((best, v, i) => (v !== null && v > best.n ? { n: v, day: p.start + days - year.length + i } : best), { n: 0, day: 0 }), perDay: counted.reduce((s, v) => s + v, 0) / counted.length,
    writes: [...new Set(last.map((b) => b.tag).filter(Boolean))].slice(0, 3),
  };
}

/**
 * The time frames as one row of choices; `pick` is called with the chosen frame.
 * @template {{ key: string, label: string }} F
 * @param {F[]} frames @param {F} current @param {(frame: F) => void} pick
 */
export function frameSwitch(frames, current, pick) {
  const buttons = frames.map((f) => el("button", { type: "button", role: "radio", ariaChecked: String(f === current), onclick: () => (buttons.forEach((b, i) => b.setAttribute("aria-checked", String(frames[i] === f))), pick(f)) }, f.label));
  return el("div", { className: "frames", role: "radiogroup", ariaLabel: "Time frame" }, buttons);
}

/** Bitview's mark and name, home; on a pool's page, then a link back to Miners. */
export const brand = (/** @type {boolean} */ back) =>
  el("div", { className: "brand" }, el("a", { href: "/", ariaLabel: "Bitview, home" }, el("img", { src: "/assets/logo/logo.svg", alt: "", width: 20, height: 20 }), el("b", {}, "Bitview")), ...(back ? [el("span", { ariaHidden: "true" }, "/"), el("a", { href: "/miners/" }, "Miners")] : []));
