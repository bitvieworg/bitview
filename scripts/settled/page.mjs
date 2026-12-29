// Writes into website/settled/index.html all of it that hangs on the figures (website/settled/words.js) or on the pictures: the words where `data-n` names them, the pictures for every shape and theme,
// and where the words on them stand, by the cameras that drew them. draw.mjs runs it after drawing; alone after a change to the figures counted by hand:
//   bun scripts/settled/page.mjs
import { FILLING, SMALL, counted, drawn, say, small } from "../../website/settled/words.js";
import { camera, heapOf, scene, size } from "./salt.mjs";
import { SPOT, lower, shapes, shots, years } from "./shots.mjs";

const SITE = new URL("../../website/settled/", import.meta.url), words = say(drawn);
// (What was counted by hand stands still while the total grows, and all of that growth would be drawn as white heaps, about a third of it wrongly.)
if (drawn.block > counted.block + 4032) throw new Error(`the orange and pale heaps are counted to block ${words.block}, more than four weeks before the total's ${drawn.block}: count them anew (counted, website/settled/words.js)`);
// (Home says that most of the total went back to the sender, the page "Two thirds went straight back".)
const back = 1 - counted.most / drawn.total;
if (back < 0.62 || back > 0.7) throw new Error(`${(100 * back).toFixed(1)}% of the total went straight back: "Two thirds went straight back" isn't true any more, in website/settled/index.html, and see Home's line for it (assets/home/lines.js)`);
/** What each picture shows, for who can't see it. @type {Record<string, string>} */
const ALT = {
  field: `${words.heaps} heaps of white salt, ten of them orange, together among the others, and one person at the foot of the nearest heap, a small one beside them.`,
  pinch: "A hundred grains of salt, seen from very near: eighty white ones lie together, twenty orange ones beside them.",
  between: `The same ${words.heaps} heaps from high above: ten orange in the middle, ${words.pale} pale ones around them, ${words.white} white ones outside.`,
  steps: "A person with a small heap at their feet, a heap up to their thighs beside them, and one as high as a house.",
  once: `One white heap with a person at its foot, and behind it a field of ${words.heaps} faint ones.`,
  years: "The years from 2009 to 2026 on bare ground: two specks and a small heap in the first years, then ten large orange heaps, closer and closer together.",
  fees: "A person beside a heap that comes up to their chest; behind them the heaps of a trillion rise like hills.",
};
const percent = (/** @type {number} */ part) => +(part * 100).toFixed(2) + "%", at = (/** @type {string} */ what, /** @type {number[]} */ [x, y]) => `${what}{left:${percent(x)};top:${percent(y)}}`;
/** The shapes a picture is drawn in, and when each is taken: the first that fits. */
const media = (/** @type {string} */ name) => (name === "field" ? Object.keys(shapes) : ["wide", "phone", "duo"]).map((shape) => ({ shape, when: shapes[shape].media, file: `${name === "field" ? "now" : name}-${shape}` }));
const query = (/** @type {string} */ when, /** @type {string} */ theme) => [when !== "all" && when, theme === "dark" && "(prefers-color-scheme: dark)"].filter(Boolean).join(" and ");

/** The small heap's own picture, and where in it the salt ends at the right: that point stays where it is however large the heap is laid on the page, and its label beside it. */
const pile = shots["small-light"], pileAt = camera(pile).project, edge = pileAt(SPOT[0] + heapOf(SMALL / 1e9).r, SPOT[1], SPOT[2]), front = pileAt(SPOT[0], SPOT[1], SPOT[2] - heapOf(SMALL / 1e9).r).y - edge.y;
/** Where the first picture's labels stand: one beside the small heap, which has one place in front of both pictures, and one at the end of a short line from the slope of the heap in front. @param {string} shape @param {string} which */
function labels(shape, which) {
  const c = shots[`${which}-${shape}-light`], { heaps, project } = scene(c), part = (/** @type {number} */ x, /** @type {number} */ y) => [x / c.w, (y - c.top) / (c.h - c.top)];
  // The outline of the heap in front, as the picture has it: how far right its salt goes, at `up` of the way from its widest to its top.
  const [big] = heaps, { up, dash } = c.front, rim = Array.from({ length: 61 * 90 }, (_, i) => { const far = big.r * (((i / 90) | 0) / 60), turn = ((i % 90) / 90) * 2 * Math.PI; return project(big.x + far * Math.cos(turn), big.h * (1 - far / big.r), big.z + far * Math.sin(turn)); });
  const widest = rim.reduce((a, b) => (a.x > b.x ? a : b)), y = widest.y + (project(big.x, big.h, big.z).y - widest.y) * up, right = (/** @type {number} */ a, /** @type {number} */ b) => Math.max(...rim.filter((p) => p.y > a && p.y < b).map((p) => p.x));
  const slope = right(y - 2, y + 2), x = right(y - 2, y + (FILLING && which === "now" ? 28 : 26)) + dash; // (clear of the salt beside its last line too)
  // The small heap: clear of the salt of the larger of the two, its label too (36 CSS pixels up from it, 110 wide with its margins), and at its largest still inside the picture.
  const spot = project(c.x0 + 8.2, 0, c.z0 - 10.3), scale = spot.s / pileAt(...SPOT).s, low = Math.min(spot.y, c.h - 2 - front * scale), [x0, y0] = part(Math.min(Math.max(spot.x, right(low - 36, low)), c.w - 110), low), wide = (pile.w * scale) / c.w;
  const on = which === "next" ? "[data-next] " : "";
  return (on ? `#beside,#small{left:${percent(x0)};top:${percent(y0)}}#small{width:${percent(wide)}}` : "") + at(`${on}#front`, part(x, y)) + `${on}#front::before{width:${(((x - slope) / c.w) * 100 - 0.8).toFixed(2)}cqw}`;
}
/** The small copy of each first picture, in the page itself: it shows with the words, and the drawn one covers it. @param {string} file */
const tiny = async (file) => new Bun.Image(await Bun.file(new URL(file, SITE)).bytes()).resize(110).webp({ quality: 30 }).toBase64();

const rules = [
  ["", `:root{--small:${small(drawn)}}#small{translate:-${percent(edge.x / pile.w)} -${percent(edge.y / pile.h)};transform-origin:${percent(edge.x / pile.w)} ${percent(edge.y / pile.h)}}`],
  ...media("field").map(({ shape, when }) => [when, labels(shape, "now") + labels(shape, "next")]),
  ...media("").map(({ shape, when }) => [when, Object.entries(lower).map(([name, by]) => {
    const c = shots[`${name}-${shape}-light`], { project } = camera(c);
    return Object.entries(by[shape].marks ?? {}).map(([mark, spot]) => { const { x, y } = project(...spot); return at(`.${name} .${mark}`, [x / c.w, y / c.h]); }).join("") + `.${name} .pic{aspect-ratio:${c.w}/${c.h - c.top}}`; // (its room, since the picture comes later)
  }).join("")]),
  ...(await Promise.all(media("field").flatMap(({ when, file }) => ["dark", "light"].map(async (theme) => [query(when, theme), `#field .pic{background-image:url(data:image/webp;base64,${await tiny(`${file}-${theme}.webp`)})}`])))),
].reverse().map(([when, css]) => (!when || when === "all" ? css : `@media ${when}{${css}}`)); // (the last that fits wins, so the first stands last)

/** The first picture is asked for before all else: the browser sees these lines in the page's first bytes. */
const early = media("field").flatMap(({ when, file }, i, all) => {
  const only = [when !== "all" && when, ...all.slice(0, i).map((before) => `(not (${before.when}))`)].filter(Boolean).join(" and ");
  return ["dark", "light"].map((theme) => `<link rel="preload" as="image" fetchpriority="high" media="${only} and (prefers-color-scheme: ${theme})" href="/settled/${file}-${theme}.webp" />`);
});
/** @param {string} name */
function picture(name) {
  const first = name === "field", all = media(name).flatMap(({ shape, when, file }) => ["dark", "light"].map((theme) => { const { w, h } = size(shots[`${file}-${theme}`]); return { when: query(when, theme), w, h, src: `/settled/${file}-${theme}.webp` }; })), last = all.pop();
  // (The others wait until the first is there: settled.js. Decoded with the page, not after it: a picture seen once never comes back blurred.)
  return all.map(({ when, w, h, src }) => `<source media="${when}" width="${w}" height="${h}" ${first ? "" : "data-"}srcset="${src}" />`).join("") + `<img decoding="sync" ${first ? 'fetchpriority="high" src' : "data-srcset"}="${last?.src}" width="${last?.w}" height="${last?.h}" alt="${ALT[name]}" />`;
}

const file = Bun.file(new URL("index.html", SITE)), page = await file.text();
/** @param {string} text @param {RegExp} what @param {(...found: string[]) => string} made */
const put = (text, what, made) => { if (!what.test(text)) throw new Error(`website/settled/index.html: nothing for ${what}`); return text.replaceAll(new RegExp(what, "g"), (...found) => made(...found)); };
let out = put(page, /(<!-- early -->\n)[^]*?( *<!-- \/early -->)/, (_, a, b) => a + early.map((line) => `    ${line}\n`).join("") + b);
out = put(out, /(\/\* places \*\/\n)[^]*?( *\/\* \/places \*\/)/, (_, a, b) => a + rules.map((rule) => `      ${rule}\n`).join("") + b);
out = put(out, /(<!-- years -->)[^]*?(<!-- \/years -->)/, (_, a, b) => a + years.map((year) => `<span class="y y${year}">${year}</span>`).join("") + b);
out = put(out, /(<picture data-pile>)[^]*?(<\/picture>)/, (_, a, b) => { const { w, h } = size(pile); return `${a}<source media="(prefers-color-scheme: dark)" srcset="/settled/small-dark.webp" /><img id="small" src="/settled/small-light.webp" width="${w}" height="${h}" alt="" />${b}`; });
out = put(out, /(<picture data-drawn="(\w+)">)[^]*?(<\/picture>)/, (_, a, name, b) => a + picture(name) + b);
out = put(out, /(<(\w+)(?: [^>]*)? data-n="(\w+)"[^>]*>)[^<]*(<\/\2>)/, (_, a, __, name, b) => { if (!(name in words)) throw new Error(`website/settled/index.html: no figure called ${name} (words.js)`); return a + words[name] + b; });
if (out !== page) await Bun.write(file, out), console.log("website/settled/index.html written");
