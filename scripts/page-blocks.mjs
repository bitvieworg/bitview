// The blocks home.mjs and blog.mjs keep written into every page, inline: its fallback fonts, the craft rules, the motion
// curves, green and red, the reader's place kept while it builds, the launch tag's app, the modules it loads, preloaded, how it takes over from the picture on Home that opened it, and where a
// page ends on it the word BITVIEW with its rules, each between its own markers.
// One builder (`withBlocks`), so a page written by either is as the other would leave it. home.mjs writes them into every
// page and checks them; blog.mjs writes them into the pages it makes.
import { existsSync, readFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { APPS } from "./home-rows.mjs";

const REPO = join(dirname(fileURLToPath(import.meta.url)), "..");
const SITE = join(REPO, "website");

/** A tag's attributes, as HTML reads them: in any order, quoted either way or not at all. */
const attributes = (/** @type {string} */ tag) => Object.fromEntries([...tag.matchAll(/([\w:-]+)\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s"'>]+))/g)].map(([, key, a, b, c]) => [key.toLowerCase(), a ?? b ?? c]));
/** The page's tags of a name, each its attributes. */
export const tags = (/** @type {string} */ page, /** @type {string} */ name) => [...page.matchAll(new RegExp(`<${name}\\b([^>]*)>`, "gi"))].map(([, inside]) => attributes(inside));
/** A page's launch tag (the script of /assets/launch/launch.js, on a line of its own): its attributes, its indent, and
 * where its line ends. */
export const launchOf = (/** @type {string} */ page) => {
  for (const line of page.matchAll(/^( *)<script\b([^>]*)><\/script>\n/gm)) {
    const tag = attributes(line[2]);
    if (tag.src?.includes("/launch.js")) return { tag, indent: line[1], end: /** @type {number} */ (line.index) + line[0].length };
  }
};
// ── Metric-matched local faces, kept inline while the web fonts load ──

// (scripts/fallback-fonts.py measures every face the pages declare (a font file with its weights, stretches and style)
// into scripts/fallback-fonts.json; this writes each page's faces' bands into it as "<family> Fallback" faces, and fails
// while a page declares a face the table doesn't hold as it is now.)
export const FALLBACKS = JSON.parse(readFileSync(join(REPO, "scripts", "fallback-fonts.json"), "utf8"));
export const REMAKE = "run uv run scripts/fallback-fonts.py";
/** A page's text and its own stylesheets'. */
const withSheets = (/** @type {string} */ page) => [page, ...tags(page, "link").filter(({ rel, href }) => rel === "stylesheet" && href?.startsWith("/")).map(({ href }) => readFileSync(join(SITE, href.split("?")[0]), "utf8"))];
/** The @font-face rules a page and its own stylesheets declare that load a font file: family, file, table key, and the
 * descriptors as the key has them (a rule without font-weight draws the weights its file holds, as the table has them). */
const declaredFaces = (/** @type {string} */ page) =>
  withSheets(page).flatMap((text) => [...text.matchAll(/@font-face\s*{([^}]*)}/g)].flatMap(([, rule]) => {
      const file = /url\("?\/([^")]+\.woff2)/.exec(rule)?.[1];
      if (!file && rule.includes(".woff2")) throw new Error(`a font file not from the site's root (url(/...)), so it would get no fallback: ${rule.trim()}`);
      if (!file) return [];
      const value = (/** @type {string} */ name, /** @type {string} */ normal) => new RegExp(`${name}:\\s*([^;]+);`).exec(rule)?.[1].trim() ?? normal;
      const numbers = (/** @type {string} */ text) => { const n = [...text.matchAll(/[\d.]+/g)].map(([x]) => parseFloat(x)); return [n[0], n.at(-1)]; };
      const declared = value("font-weight", ""), weight = declared ? numbers(declared.replace("normal", "400").replace("bold", "700")) : FALLBACKS.fonts[file]?.weights ?? [], stretch = numbers(value("font-stretch", "100%").replace("normal", "100%")), style = value("font-style", "normal");
      // (The box a face declares for itself, if it does: its fallback takes the same, or text moves when the file lands.)
      const vertical = ["ascent-override", "descent-override", "line-gap-override"].map((name) => (value(name, "") ? parseFloat(value(name, "")) / 100 : undefined));
      return [{ family: value("font-family", "").replace(/^["']|["']$/g, ""), vertical, file, key: [file, ...weight, ...stretch, style].join(" "), stretched: stretch.join() !== "100,100", style }];
    }));
/** A page's text with its fallback faces left out: what names them. */
export const withoutFallbacks = (/** @type {string} */ page) => withSheets(page).join("\n").replace(/\/\* fallback fonts \*\/[\s\S]*\/\* \/fallback fonts \*\//, "");
/** A page's faces, each with the characters its fallback may hold: once the web fonts load, a family's fallback is
 * left only what its files lack, and where a stack passes on from it to another web family, that family should draw
 * them, so the fallback claims the family's own characters (undefined when the table lacks them); elsewhere all. */
export const pageFaces = (/** @type {string} */ page) => {
  const faces = declaredFaces(page), text = withoutFallbacks(page), families = new Set(faces.map(({ family }) => family));
  const unquote = (/** @type {string} */ name) => name.trim().replace(/^["']|["']$/g, "");
  const passesOn = (/** @type {string} */ family) => [...text.matchAll(new RegExp(`"${RegExp.escape(family)} Fallback",([^;]*)`, "g"))].some(([, rest]) =>
    rest.replace(/var\((--[\w-]+)\)/g, (_, name) => new RegExp(`${name}:([^;]*);`).exec(text)?.[1] ?? "").split(",").some((name) => unquote(name) !== family && families.has(unquote(name))));
  return faces.map((face) => {
    const files = [...new Set(faces.filter(({ family }) => family === face.family).map(({ file }) => file))].sort().join(" ");
    return { ...face, cover: passesOn(face.family) ? FALLBACKS.cover[`${face.file} in ${files}`] : null };
  });
};
const span = (/** @type {number[]} */ [a, b], unit = "") => (a === b ? `${a}${unit}` : `${a}${unit} ${b}${unit}`);
const percent = (/** @type {number} */ x) => `${(x * 100).toFixed(2)}%`;
/** The page's fallback faces (in each band, its glyph faces after its letters', so they draw their glyphs), null if none. */
const fallbackFonts = (/** @type {string} */ page) => {
  const seen = new Set(), rules = [];
  for (const { family, key, stretched, style, cover, vertical: own } of pageFaces(page)) {
    const face = FALLBACKS.faces[key], descriptors = [family, ...key.split(" ").slice(1)].join();
    // (One file per face: Studio's first-paint cut of Inter, beside its core one, adds none.)
    if (!face?.bands.length || seen.has(descriptors)) continue;
    seen.add(descriptors);
    const [ascent, descent, lineGap] = face.vertical.map((/** @type {number} */ x, /** @type {number} */ i) => own[i] ?? x);
    for (const band of face.bands)
      for (const [size, range] of [[band.size, cover], ...Object.entries(band.glyphs ?? {}).map(([range, size]) => [size, range])])
        rules.push([
          `@font-face {`,
          `  font-family: "${family} Fallback";`,
          `  src: ${band.local.map((/** @type {string} */ name) => `local("${name}")`).join(", ")};`,
          `  font-weight: ${span(band.weight)};`,
          ...(stretched ? [`  font-stretch: ${span(band.stretch, "%")};`] : []),
          ...(style === "normal" ? [] : [`  font-style: ${style};`]),
          ...(range ? [`  unicode-range: ${range};`] : []),
          `  size-adjust: ${percent(size)};`,
          `  ascent-override: ${percent(ascent / size)};`,
          `  descent-override: ${percent(descent / size)};`,
          `  line-gap-override: ${percent(lineGap / size)};`,
          `}`,
        ].join("\n"));
  }
  if (!rules.length) return null;
  return [
    `/* fallback fonts */`,
    `/* Written by home.mjs from scripts/fallback-fonts.json: local faces given each web face's room while it loads, digits their own. */`,
    ...rules,
    `/* /fallback fonts */`,
  ].join("\n").replaceAll("\n", "\n      ");
};
// ── The craft rules every page has (balanced headings, pretty text, equal-width digits, a place kept while it builds), inline like the fallback fonts: no request ──

// (`html body` is more specific than any page's `body { font: … }`, which resets font-variant-numeric, so the digits rule
// wins wherever it sits; an element's own `font:` shorthand resets it again, and ui-checks' digits check finds those.)
// (The controls rule has no comment in the page, whose first load is budgeted in bytes: Safari's long press selects a control's
// words and opens Copy and Look Up, on an iPad over Bedrock's Supply button, and a rule on each page was one more to forget.
// Zero specificity, so a page's own `user-select: text` wins. Prefixed because no iOS Safari takes plain `user-select`, and
// macOS Safari only from 27.3: MDN browser-compat-data, css.properties.user-select.)
// (The page's two sides, `--left` and `--right`: a page says its gap once, `--side` on its root (16 px unless it does), and its
// words and buttons stand that far in, or clear of what the screen has on that side where that is more. Each side by itself: on a
// closed iPhone Duo the clock and signal lie in a strip over the right of a page saved to the Home Screen or in full screen (in
// Safari they don't: it keeps the page beside them), and the larger of both on both left a fifth of the screen empty at the left.
// Pictures, grounds and rows of cards take neither: they run to the glass, under the strip. No page is to name a side's `env()`
// itself. The word takes a `--side` of its own where a page gives it one.)
const craftRules = `/* craft rules */
      /* Written into every page by home.mjs: headings balance their lines and text pretties its last, so no one-word last
         lines (zero specificity, a page's own text-wrap wins); digits are equal width, so a number that changes never
         shifts what sits beside it (a face without equal-width digits, like Instrument Serif, can't: its box is fixed). */
      :where(h1, h2, h3, h4, h5, h6) {
        text-wrap: balance;
      }
      :where(p, li, dd, blockquote, figcaption) {
        text-wrap: pretty;
      }
      html body {
        font-variant-numeric: tabular-nums;
      }
      :where(button, [role="button"], [role="tab"], [role="slider"], [role="switch"], summary, select) {
        -webkit-user-select: none;
        user-select: none;
      }
      /* While a page builds (data-drawing on its root, until what it reads is drawn), the place put back on a reload or a
         Back holds by the pixel: what lands above it a moment later would carry it down the page through scroll anchoring,
         and the built page is laid out as the one the reader left, so the same pixel is the same place. */
      html[data-drawing] {
        overflow-anchor: none;
      }
      :root, .bitview-word {
        --left: max(var(--side, 16px), env(safe-area-inset-left));
        --right: max(var(--side, 16px), env(safe-area-inset-right));
      }
      /* /craft rules */`;
// ── BITVIEW, the last thing of a page ──

// (The letters are Home's, one path: the only copy. A page takes them by holding <!-- word --><!-- /word --> where it
// ends. It is a plain drawing in the page: no request, no script, its room known before anything loads. It lies across the
// page between its two sides (--left and --right, the craft rules'), in its ink, and is out of sight while the page still
// builds, so it never stands above what is to come. A page that fills the word with something of its own leaves the marks
// out and draws it itself. One that holds it in a box with sides of its own sets both to 0px on it.)
const WORD = `<svg class="bitview-word" viewBox="0 0 4631 1000" aria-hidden="true"><path d="M0 1000V0H374Q452 0 511 28Q570 55 602 108Q635 161 635 241Q635 304 616 350Q597 395 565 427Q532 458 490 478V484Q535 500 571 526Q608 552 629 597Q651 642 651 714Q651 801 613 866Q576 930 509 965Q442 1000 356 1000ZM260 767H330Q355 767 371 744Q387 721 387 674Q387 653 379 634Q372 616 359 606Q346 596 330 596H260ZM260 390H321Q339 390 352 379Q365 368 371 347Q378 327 378 297Q378 265 362 242Q346 219 321 219H260ZM735 1000V0H1001V1000ZM1285 1000V230H1093V0H1740V230H1551V1000ZM1943 1000 1773 0H2054L2110 510Q2113 536 2116 573Q2119 609 2122 645Q2125 680 2126 708H2140Q2142 680 2145 645Q2147 609 2150 573Q2153 536 2156 510L2212 0H2485L2315 1000ZM2555 1000V0H2821V1000ZM2949 1000V0H3523V230H3215V378H3471V608H3215V770H3531V1000ZM3733 1000 3577 0H3850L3881 456Q3882 468 3884 495Q3885 522 3887 554Q3890 586 3891 613H3904Q3906 593 3908 570Q3910 547 3912 524Q3914 501 3916 483Q3917 465 3917 456L3971 0H4260L4302 456Q4304 471 4306 499Q4308 526 4310 557Q4312 589 4314 613H4327Q4327 596 4328 573Q4330 551 4331 529Q4331 507 4333 488Q4334 469 4336 456L4378 0H4631L4475 1000H4176L4124 544Q4122 523 4120 495Q4118 467 4116 438Q4113 408 4112 387H4099Q4097 411 4094 443Q4092 474 4089 501Q4086 529 4084 544L4032 1000Z"/></svg>`;
const holdsWord = (/** @type {string} */ page) => page.includes("<!-- word -->");
const wordRules = `/* word rules */
      svg.bitview-word {
        display: block;
        box-sizing: border-box;
        width: 100%;
        height: auto;
        margin: 48px 0 calc(16px + env(safe-area-inset-bottom));
        padding: 0 var(--right) 0 var(--left);
        fill: var(--ink, currentColor);
      }
      html[data-drawing] .bitview-word {
        visibility: hidden;
      }
      [data-card] .bitview-word {
        display: none;
      }
      /* /word rules */`;
// ── A page's sections, each at an address of its own, /<page>/<name>/ ──

/** Whether a page's hash is its own state (Studio's charts, benchmarks' machine, the API's search), which the page
 * keeps in its address: it has no sections either. @param {string} page */
const ownsHash = (page) => /<html[^>]*\sdata-own-hash[\s>]/.test(page);
/** Whether a page has no sections: its hash is its own, or its headings are no parts of it (the home's rows, the
 * blog's posts). @param {string} page */
const optsOut = (page) => ownsHash(page) || /<html[^>]*\sdata-no-sections[\s>]/.test(page);
/** A section's name: lowercase words joined by hyphens. */
export const SECTION_NAME = /^[a-z0-9]+(?:-[a-z0-9]+)*$/;
/**
 * A page's sections, in its order: each `<h2>` of its markup (not one a script writes, nor one in a template), named by
 * its own id, else by its `<section>`'s; none on a page that opts out. Each with its heading's markup and, up to the
 * next, what follows it. Throws on a heading with no name, a name that isn't one, or one twice.
 * @param {string} page
 * @returns {{ name: string, heading: string, after: string }[]}
 */
export function sectionsOf(page) {
  if (optsOut(page)) return [];
  const markup = page.replace(/<!--[\s\S]*?-->|<(script|style|template|noscript)\b[\s\S]*?<\/\1>/gi, "");
  /** @type {(string | undefined)[]} */
  const open = [];
  const found = [];
  for (const match of markup.matchAll(/<(\/?)(section|h2)\b([^>]*)>/gi)) {
    const [whole, closing, tag, inside] = match, id = attributes(inside).id;
    if (tag.toLowerCase() === "section") closing ? open.pop() : open.push(id);
    else if (!closing) {
      const start = /** @type {number} */ (match.index) + whole.length, end = markup.indexOf("</h2>", start);
      found.push({ name: id ?? open.at(-1), heading: markup.slice(start, end), at: end });
    }
  }
  const unnamed = found.filter(({ name }) => name === undefined).map(({ heading }) => `"${heading.replace(/<[^>]*>|\s+/g, " ").trim()}"`);
  if (unnamed.length) throw new Error(`headings with no name (an id on the h2 or its section; or data-no-sections or data-own-hash on the root): ${unnamed.join(", ")}`);
  const names = found.map(({ name }) => /** @type {string} */ (name));
  const wrong = names.filter((name, i) => !SECTION_NAME.test(name) || names.indexOf(name) !== i);
  if (wrong.length) throw new Error(`section names not lowercase words joined by hyphens, or twice: ${wrong.join(", ")}`);
  return found.map(({ name, heading, at }, i) => ({ name: /** @type {string} */ (name), heading, after: markup.slice(at, found[i + 1]?.at ?? markup.length) }));
}
/** The rows of the moved.txt beside a page: each an address the folder had and where it opens now, both from the
 * folder's own, tab-separated (the server reads the same file: page_info.rs). Throws on a row that isn't two.
 * @param {string} file the page @returns {[string, string][]} */
export const movedOf = (file) => {
  const moved = join(dirname(file), "moved.txt");
  if (!existsSync(moved)) return [];
  // (Split as the server's `lines()` does: a newline ends the last row, and a blank row is no row, refused by both.)
  const lines = readFileSync(moved, "utf8").split("\n");
  if (lines.at(-1) === "") lines.pop();
  return lines.map((line) => {
    const row = line.split("\t");
    if (row.length !== 2 || !row.every((address) => address.startsWith("/"))) throw new Error(`${relative(SITE, moved)}: not an old and a new address: ${line}`);
    return /** @type {[string, string]} */ (row);
  });
};
/** A folder's address as a page's links write it, from its page's path. @param {string} file */
export const pageAddress = (file) => {
  const folder = relative(SITE, dirname(file));
  return folder ? `/${folder}/` : "/";
};

// ── The reader's place, or the section a link names, kept on a page that builds after it loads or has sections, inline in each one (data-drawing on its root) ──

// (The browser's own restore can't keep it: it puts the place back once, early, while the page is still short of the rows
// that land later, and it never waits for a view a page draws again after a step Back. So the page restores it itself
// (`scrollRestoration = "manual"`, which history entries the page makes inherit), kept in one store: sessionStorage under the
// entry's key, which a reload and a Back keep (WebKit's Back to a page it loads again can hand the page no history state,
// measured in 2046042d5). The key is the Navigation API's, else (Firefox ESR, which Mullvad Browser is built on) one in the
// entry's state. Where storage is refused, the place goes in the entry's state too, with the browser's restore left on for
// the Back that state misses: a reload on a growing page still lands where the reader was. Pages make entries and redraw
// on a Back through `entryPlace`. Not the Navigation API's intercept({ scroll: "manual" }) and scroll(): it restores once,
// when told, so a page growing after would still need the hold, and Firefox ESR has no Navigation API.)
// (A section's address is a path, not a hash, as a hash never reaches the server, so it can't have its own head and card.
// And no address keeps a hash the page doesn't own as state: a URL with none is one the browser never scrolls on its own,
// after the place was put back. On iOS a pull-to-refresh's finger lets go of the hold, and Safari's own scroll to the
// hash then wrote over the kept place.)
// (A turn, a fold or a window's new width: a place in pixels is another place at another width, and Safari, which moves the
// page itself for about 0.3 s as it turns, can end entries away on a page whose layout changes much. So what is read is
// marked as a part of the page and how far into it, as the reader scrolls, and held through the turn
// like any place; the scrolls of the turn itself mark nothing, so turning back finds the same part again.)
/** @param {string} page @param {string} file */
const placeKept = (page, file) => {
  const names = sectionsOf(page).map(({ name }) => name), were = movedOf(file).map(([from, to]) => [from.slice(1, -1), to.slice(1, -1)]), literal = (/** @type {unknown} */ value) => JSON.stringify(value).replaceAll("<", "\\u003c");
  return `<!-- place -->
    <script>
      // Written into the page by home.mjs. The page puts the reader's place back itself, kept for each history entry as a
      // scroll ends and as the page is hidden. While it builds it holds that place (else the section its address names) on
      // each change of its size, until the reader moves or the page, built, has stood still.
      {
        // (Storage refused, as Chromium does when site data is blocked: the place is kept in the entry's own state, and the
        // browser's own restore stays on beside the hold, for a Back WebKit gives no state at first.)
        let store;
        try { store = sessionStorage; history.scrollRestoration = "manual"; } catch {}
        const root = document.documentElement, building = () => root.hasAttribute("data-drawing"), nav = window.navigation;
        const newKey = () => String(Math.random()), keyInState = !store || !nav;
        // The page's sections, in its order, each at base + its name + "/" (home.mjs reads them from the page), and the
        // names they had once, by the old one ("" for the page itself).
        const base = ${literal(pageAddress(file))}, names = ${literal(names)}, were = new Map(${literal(were)}), ownHash = ${ownsHash(page)};
        // A hash the page doesn't own leaves the address while the page is still read, before the browser would scroll to
        // it on its own: one naming a section, or a name a section had (a link from before sections had addresses), for
        // the section's address; any other for the address alone, the page then going to the point it named itself.
        // (Compared as written: a name is lowercase words, which no escape spells.)
        const hashed = ownHash ? "" : location.hash.slice(1), was = names.includes(hashed) ? hashed : were.get(hashed);
        let point;
        if (hashed) {
          if (was === undefined) point = hashed;
          history.replaceState(history.state, "", (was === undefined ? location.pathname : base + (was && was + "/")) + location.search);
        }
        // The section the address names, if one; and what the page goes to with no place kept: the point, else that section.
        const addressed = () => names.find((name) => location.pathname === base + name + "/"), named = () => point ?? addressed();
        const entryKey = () => (!keyInState && nav.currentEntry?.key) || history.state?.placeKey || (history.replaceState({ ...history.state, placeKey: newKey() }, ""), history.state.placeKey);
        // (The entry last arrived at, not the one current when hidden: WebKit hides a page a Back leaves with the next one current.)
        let key = entryKey(), heldAt, holding, placed, quiet, width;
        const kept = () => { const n = store ? store.getItem("place " + key) : history.state?.place; return n == null ? undefined : +n; };
        const keep = (top) => (store ? store.setItem("place " + key, top) : history.state?.place === top || history.replaceState({ ...history.state, place: top }, ""));
        const target = () => document.querySelector(":target") ?? (named() && document.getElementById(named()));
        // What is read, by entry: the part a third of the way down the window, how far into it, and all it lies in, for a part
        // a turn hides or draws anew. (Marked at each scroll, 0.1 ms at most: Safari ends a script's scroll with no scrollend.)
        const reads = new Map(), turning = () => holding && typeof heldAt === "object";
        const mark = () => {
          const last = reads.get(key), line = innerHeight / 3, path = [];
          // (Not what a turn holds, nor a place the page is still too short for; a mark that still says here stays, so
          // that turning back is exact.)
          if (turning() || (holding && heldAt !== undefined && Math.abs(scrollY - heldAt) >= 1) || (last && Math.abs(topOf(last) - scrollY) < 1)) return;
          // (The top of the page stays its top.)
          if (scrollY < 1) return reads.set(key, { path: [{ part: root, into: 0, below: 1 }], width, line });
          let part = document.elementFromPoint(width / 2, line);
          part = part?.closest("svg") ?? part;
          // (Between two parts, the next one down.)
          for (let next = part; next; next = part.localName !== "svg" && [...part.children].find((child) => { const { bottom, height } = child.getBoundingClientRect(); return height && bottom > line; })) part = next;
          // (Not a part that sticks, or one in it: its box stays as the page scrolls, and says nothing of the place.)
          for (let n = part; n; n = n.parentElement) /sticky|fixed/.test(getComputedStyle(n).position) && (part = n.parentElement);
          for (; part; part = part.parentElement) {
            const box = part.getBoundingClientRect(), into = Math.min(1, Math.max(0, (line - box.top) / box.height)) || 0;
            path.push({ part, into, below: (line - box.top - into * box.height) / line });
          }
          reads.set(key, { path, width, line });
        };
        const topOf = (read) => {
          // (At the width it was marked at, to the pixel: Safari's bars come and go, and a third with them.)
          const line = width === read.width ? read.line : innerHeight / 3;
          const { part, into, below } = read.path.find(({ part }) => part.getClientRects().length), box = part.getBoundingClientRect();
          return scrollY + box.top + into * box.height + (below - 1) * line;
        };
        const heldTop = () => (typeof heldAt === "object" ? topOf(heldAt) : heldAt);
        const aim = () => { heldAt === undefined ? target()?.scrollIntoView({ behavior: "instant" }) : scrollTo({ top: heldTop(), behavior: "instant" }); placed = scrollY; };
        const release = () => { holding?.abort(); holding = undefined; clearTimeout(quiet); };
        // (Let go once built and a second at its place with no change of size, or 30 s short of it: a read that's slow. A
        // turn that holds the page up for that second can have a scroll of its own still to tell: put right first.)
        const settle = () => { clearTimeout(quiet); quiet = setTimeout(() => (building() ? settle() : turning() && scrollY !== placed ? put() : release()), typeof heldAt !== "number" || Math.abs(scrollY - heldAt) < 1 ? 1000 : 30_000); };
        const put = () => (aim(), settle());
        const hold = (at) => {
          release();
          heldAt = at;
          if (at === undefined && !location.hash && !named()) return;
          holding = new AbortController();
          for (const type of ["wheel", "touchstart", "keydown", "pointerdown"]) addEventListener(type, release, { passive: true, signal: holding.signal });
        };
        // A new width: what is read is held. (Asked at each event, as any can be the first at it, and of the width laid out:
        // innerWidth is for a moment another as a phone turns.)
        const turned = () => {
          if (root.clientWidth === width) return;
          width = root.clientWidth;
          if (reads.has(key)) hold(reads.get(key));
        };
        // (A link to the address the page has, or to the section it names already, replaces its entry and keeps its key and
        // state: the place kept is the replaced one's.)
        const forget = () => (store ? store.removeItem("place " + key) : history.replaceState({ ...history.state, place: undefined }, ""));
        if (nav?.activation?.navigationType === "replace") forget();
        hold(kept());
        new ResizeObserver(() => { turned(); holding && put(); mark(); }).observe(root);
        // (Safari's own scrolls as it turns are put right as they come.)
        addEventListener("scroll", () => { turned(); turning() && Math.abs(heldTop() - scrollY) >= 1 ? aim() : mark(); }, { passive: true });
        // An entry arrived at, by a step or a link of the page's own (popstate is fired for both): its place, else its section,
        // else its top (nothing kept: it was never scrolled). Held while the page builds; else put back once, in the frame after
        // its listeners drew it, as the browser would, so a page's own frame after that still wins (choice.js).
        addEventListener("popstate", () => {
          // (The same key: a replace, as above. A step always arrives at another entry, and the point was the first one's.)
          const left = key;
          point = undefined;
          key = entryKey();
          if (key === left) forget();
          // (Turned since it was left, and its view still in the page: what was read there says where it is now.)
          const was = reads.get(key), at = was && was.width !== width && was.path[0].part.isConnected ? was : kept() ?? (location.hash || addressed() ? undefined : 0);
          building() ? hold(at) : (heldAt = at);
          requestAnimationFrame(() => (holding ? put() : aim()));
        });
        // (Shown again from the back-forward cache: held too, so the scroll end iOS fires then, reading 0 for a moment, keeps nothing.)
        addEventListener("pageshow", (event) => event.persisted && ((width = root.clientWidth), hold(reads.get(key) ?? kept()), put()));
        // (Not while it holds: what it holds is the place. Nor hidden while it builds: WebKit hides it after failing its cancelled
        // reads; nor, storage refused, into the next entry's state, current in WebKit's hide above.)
        // The address follows the section read, as a scroll ends: the first whose top sits at its scroll-margin-top (within
        // 1 px), where a link or a scroll to it lands it (a short one leaves the next heading in the top third); else the
        // last whose heading is in the window's top third or above (at the page's end, anywhere in the window: a short last
        // section's never reaches the top third); else the page's own, above the first. Its limit: a section the page ends
        // before it reaches its margin is named by the second rule, so a link to it can show one below. A section not shown
        // (hidden, so no box) is none. Written only when it changes (Safari limits how often), into the same entry: its key
        // and state, so its kept place, stay.
        const follow = () => {
          const line = scrollY + innerHeight < root.scrollHeight - 1 ? innerHeight / 3 : innerHeight;
          let at = base;
          for (const name of names) {
            const element = document.getElementById(name), top = element?.getClientRects()[0]?.top;
            if (top > line) break;
            if (top === undefined) continue;
            at = base + name + "/";
            // (Its style read only from the window's top down: a section above it can't sit at a margin of 0 or more, and
            // reading every one took follow() 1.3 to 1.7 times as long.)
            if (top >= -1 && Math.abs(top - parseFloat(getComputedStyle(element).scrollMarginTop)) <= 1) break;
          }
          if (at !== location.pathname) history.replaceState(history.state, "", at + location.search);
        };
        addEventListener("scrollend", () => { turned(); holding || (keep(scrollY), names.length && follow()); });
        document.addEventListener("visibilitychange", () => document.hidden && !holding && !building() && (store || history.state?.placeKey === key) && keep(scrollY));
        // A link to one of the page's sections, or to the page, from the page: a step within it, as a hash link's was, with
        // no load; to the address it has, no step. A link to a point in it that's no section (#id) is the browser's, its
        // hash then taken off the address, unless the page owns it.
        addEventListener("click", (event) => {
          const link = event.target.closest?.("a[href]");
          if (!names.length || !link || event.defaultPrevented || event.button || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey || ![null, "", "_self"].includes(link.getAttribute("target"))) return;
          // (Its attributes: an SVG link's href and target are no strings.)
          const url = new URL(link.getAttribute("href"), location.href), name = names.find((name) => url.pathname === base + name + "/");
          if (url.origin !== location.origin || url.search !== location.search || url.hash || (url.pathname !== base && !name)) return;
          event.preventDefault();
          const section = name && document.getElementById(name);
          if (url.pathname !== location.pathname) window.entryPlace.start(url.pathname + url.search, section ? Math.round(section.getBoundingClientRect().top + scrollY) : 0);
          section ? section.scrollIntoView() : scrollTo({ top: 0 });
        });
        addEventListener("hashchange", () => ownHash || history.replaceState(history.state, "", location.pathname + location.search));
        window.entryPlace = {
          // An entry the page makes (at url, else the address it has) that starts at the place top, pushed, or with replace the
          // current one, its state kept, and state added.
          start(url, top, { replace = false, state = {} } = {}) {
            // (The entry left keeps where the reader is: a scroll stopped by the page's end can end with no scrollend.)
            if (!replace && !holding) keep(scrollY);
            release();
            // (Storage refused, the place goes in the state the one write makes.)
            history[replace ? "replaceState" : "pushState"]({ ...(replace && history.state), ...state, ...(keyInState && !replace && { placeKey: newKey() }), ...(!store && { place: top }) }, "", url);
            key = entryKey();
            store?.setItem("place " + key, top);
            mark();
          },
          // A step Back to a view the page draws again, called from its popstate listener: the page is building again, held at
          // the entry's place as on a first build until the page takes data-drawing off. The place, 0 for an entry never
          // scrolled, or undefined for the section its address names.
          back() {
            hold(heldAt);
            if (heldAt !== undefined) root.setAttribute("data-drawing", "");
            return heldTop();
          },
        };
      }
    </script>
    <!-- /place -->`;
};
// ── The motion curves, each in the pages that move on it ──

const CURVES = {
  // Entering, leaving or answering.
  "--ease-out": "cubic-bezier(0.23, 1, 0.32, 1)",
  // Moving on screen.
  "--ease-in-out": "cubic-bezier(0.77, 0, 0.175, 1)",
  // A sheet on a screen's edge.
  "--ease-drawer": "cubic-bezier(0.32, 0.72, 0, 1)",
};
/** Gain and loss, one pair on every page: worth more than it cost, or up, is green; worth less, or down, is red. By the
 * ground, not the theme: what is paper in both themes says color-scheme: light, a card that is dark in both says dark. The
 * green is the lighter of the two (1.9 times on light, 2.4 on dark), so they differ without their colour; still, always with a
 * second sign (above and below, plus and minus, a word). Letters on them: dark on the green, white on the red. */
const GAIN_LOSS = {
  // Surfaces.
  "--gain": "light-dark(#3c975d, #82c991)",
  "--loss": "light-dark(#a82a25, #cc473d)",
  // Words on the page's ground.
  "--gain-ink": "light-dark(#146e3c, #82c991)",
  "--loss-ink": "light-dark(#a82a25, #f27f6d)",
};
/** A block of the shared values that the page's style or script names and doesn't give a value of its own, null if none.
 * @param {string} name @param {Record<string, string>} values */
const shared = (name, values) => (/** @type {string} */ page) => {
  const own = withSheets(page).join("\n").replace(new RegExp(`/\\* ${name} \\*/[\\s\\S]*?/\\* /${name} \\*/`), "");
  const used = Object.entries(values).filter(([key]) => (own.includes(`var(${key})`) || own.includes(`"${key}"`)) && !new RegExp(`${key}\\s*:`).test(own));
  return used.length ? [`/* ${name} */`, `:root {`, ...used.map(([key, value]) => `  ${key}: ${value};`), `}`, `/* /${name} */`].join("\n      ") : null;
};

// ── Each launch tag's app, written after it as plain HTML ──

// (One app, Bitview, whichever page it's added from: its manifest (manifest.webmanifest, which names it and its icon
// for every browser and opens it at home), the name iOS's home screen gives it, else the page's title, and
// apple-mobile-web-app-capable, without which iOS keeps no launch image and an installed app opens white.)
const launchApp = (/** @type {string} */ page) => {
  const launch = launchOf(page);
  if (!launch) return null;
  return [`<!-- launch -->`, `<link rel="manifest" href="/manifest.webmanifest" />`, `<meta name="apple-mobile-web-app-title" content="Bitview" />`, `<meta name="apple-mobile-web-app-capable" content="yes" />`, `<!-- /launch -->`].join(`\n${launch.indent}`);
};

// ── Every module the page loads before its scripts run, preloaded in its head ──

// (The browser finds a page's modules one level of imports a round trip: on a slow link /exposed/'s 45 took five, 2.4 s
// before its first read. Listed in the head, they're asked for at once. Static imports only, so nothing is asked for that
// the page wouldn't load anyway: an import() loads when it's called. A page that calls one at once names that module in
// a modulepreload link of its own, and the block lists what it imports. At low priority, so over HTTP/2 the browser holds
// them while what the first paint waits on loads: at their own, a blog post's first paint came 0.5 s later and Studio's
// 1.7 s; low, as soon as before, which costs /exposed/'s first number 0.3 s of the 1.1 s they gain it. HTTP/1.1 has no
// priority, so there they share the line with it: on a 3G iPhone Studio's first paint went 4.8 -> 9.7 s, its chart no
// sooner; over HTTP/2 the same phone drew its chart 12.7 -> 8.6 s, first paint unchanged.)
// (A page whose first picture waits on them says so, data-modules-first on its <html>, and has them asked at their own
// priority: a low one Chrome sends a few at a time, and none for a while once the page's reads are out. On a slow phone
// /pendulum/'s chart then came 5.4 -> 3.9 s, first paint unchanged.)
const transpiler = new Bun.Transpiler({ loader: "js" });
/** A site file as a page or module names it: from the site's root, or from the folder of `from`, its own file. An
 * import's specifier must start with /, ./ or ../ (a bare name is refused by the browser); a tag's URL may be any
 * relative one. @param {string} name @param {string} from @param {boolean} imported */
const siteFile = (name, from, imported) => {
  const where = `${relative(SITE, from)} names ${name}`;
  if (/^(?:[a-z][a-z\d+.-]*:|\/\/)/i.test(name)) throw new Error(`${where}: not a site file`);
  if (imported && !/^\.{0,2}\//.test(name)) throw new Error(`${where}: a bare name, which the browser refuses: write ./${name} or /…/${name}`);
  // (A query or hash names another module than the file, which the list, made of files, would miss.)
  if (/[?#]/.test(name)) throw new Error(`${where}: a module named with a query or hash`);
  return name.startsWith("/") ? join(SITE, name) : resolve(dirname(from), name);
};
/** The page's own modulepreload links (outside its modules block): the modules it calls import() for at once. */
const ownPreloads = (/** @type {string} */ page, /** @type {string} */ file) =>
  tags(page.replace(/<!-- (modules|soon) -->[\s\S]*?<!-- \/\1 -->|<template\b[\s\S]*?<\/template>/g, ""), "link").filter(({ rel }) => rel === "modulepreload").map(({ href }) => {
    if (!href) throw new Error("has a modulepreload link with no href");
    return siteFile(href, file, false);
  });
/**
 * The site's modules loaded from `roots` before they run, roots first, then what those import statically, and so on, in
 * the order the browser finds them, each once, by path from the site's root.
 * @param {string[]} roots files
 */
const loaded = (roots) => {
  const found = new Set(roots);
  // (A Set iterated while it grows: each module's imports after every module found before it.)
  for (const at of found) {
    if (at.endsWith(".json")) continue;
    let text;
    try { text = readFileSync(at, "utf8"); }
    catch (error) { throw new Error(`loads ${relative(SITE, at)}: ${/** @type {Error} */ (error).message}`); }
    for (const { path, kind } of transpiler.scanImports(text)) if (kind === "import-statement") found.add(siteFile(path, at, true));
  }
  const outside = [...found].find((at) => !at.startsWith(SITE + "/"));
  if (outside) throw new Error(`loads ${outside}: not a site file`);
  // (Data a module imports is no module: preloaded as one, the browser refuses it.)
  return [...found].filter((at) => !at.endsWith(".json")).map((at) => `/${relative(SITE, at)}`);
};
/** The modules the page's module scripts name: each script tag's own (`src`; `soon`, one marked data-soon: its first picture
 * waits on it), and what an inline one imports. */
const scriptRoots = (/** @type {string} */ page, /** @type {string} */ file) => {
  /** @type {string[]} */
  const tagged = [], imported = [], soon = [];
  for (const [, inside, body] of page.matchAll(/<script\b([^>]*)>([\s\S]*?)<\/script>/gi)) {
    const { type, src } = attributes(inside);
    if (type !== "module") continue;
    if (src) (tagged.push(siteFile(src, file, false)), /\sdata-soon\b/.test(inside) && soon.push(siteFile(src, file, false)));
    else for (const { path, kind } of transpiler.scanImports(body)) if (kind === "import-statement") imported.push(siteFile(path, file, true));
  }
  return { tagged, imported, soon };
};
/** The page's modules block: what its module scripts and its own links' modules load, but a script tag's own module (the
 * browser finds the tag itself, and a low preload would hold it at low) and those links'. Null if none. A link of the
 * page's own for a module its scripts load would be a second list of it: an error. */
const modulesBlock = (/** @type {string} */ page, /** @type {string} */ file, sooner = false) => {
  const { tagged, imported, soon } = scriptRoots(page, file), own = ownPreloads(page, file), path = (/** @type {string} */ at) => `/${relative(SITE, at)}`;
  const reached = loaded([...tagged, ...imported]), twice = own.map(path).find((href) => reached.includes(href));
  if (twice) throw new Error(`preloads ${twice} itself, which its scripts load: delete that link (its script tag or its modules block asks for it)`);
  const named = new Set([...tagged, ...own].map(path));
  // (What a data-soon script loads has a block of its own, at its own priority, which the page puts before all else it asks for.)
  const first = new Set(loaded(soon)), listed = [...new Set([...reached, ...loaded(own)])].filter((href) => !named.has(href) && first.has(href) === sooner), mark = sooner ? "soon" : "modules";
  const priority = sooner || /<html[^>]*\sdata-modules-first[\s>]/.test(page) ? "" : ` fetchpriority="low"`;
  return listed.length ? [`<!-- ${mark} -->`, ...listed.map((href) => `<link rel="modulepreload"${priority} href="${href}" />`), `<!-- /${mark} -->`].join("\n    ") : null;
};

/** The links in a page's `<template data-modules="a module">`: what an import() of it loads beyond the page's own modules,
 * which the page's script puts in its head as it's about to call it (one trip for them all). Null if it has none. */
const laterBlock = (/** @type {string} */ page, /** @type {string} */ file) => {
  const root = tags(page, "template").find((tag) => tag["data-modules"])?.["data-modules"];
  if (!root) return null;
  const { tagged, imported } = scriptRoots(page, file), have = new Set(loaded([...tagged, ...imported]));
  return [`<!-- later -->`, ...loaded([siteFile(root, file, false)]).filter((href) => !have.has(href)).map((href) => `<link rel="modulepreload" fetchpriority="low" href="${href}" />`), `<!-- /later -->`].join("\n      ");
};

// ── A page a picture on Home opens ──

// (The picture has grown to the whole screen by then (assets/home/grow.js) and stays until the page is drawn, its root without data-drawing, 600 ms at most; then the one fades into the other, and so on the way back. Without it a
// page still reading showed itself empty for a moment: Never 150 ms, Satoshi a black field for 250. Home leaves the picture's colour as it goes: a page come to from elsewhere opens as ever.)
const ARRIVES = `<!-- arrives -->\n    <script>\n${readFileSync(join(SITE, "assets/home/arrives.js"), "utf8").replace(/^\/\/.*\n/gm, "").trimEnd().replace(/^/gm, "      ")}\n    </script>\n    <!-- /arrives -->`;
const opened = new Set(APPS.map((app) => join(SITE, app, "index.html")));

// ── The blocks home.mjs and blog.mjs write into pages ──

// (Each its markers (a CSS comment unless said), its text for the page (null: nothing to write there, and a page without
// the block takes none), and where it goes (null: nowhere to). Each replaced whole wherever its markers are, so a
// page holds exactly one opening marker and one closing marker after it, or the run stops at it rather than cut what
// lies between.)
const atFirstStyle = (/** @type {string} */ page, /** @type {string} */ block) => (/<style>/.test(page) ? page.replace(/<style>\n?/, (tag) => `${tag}      ${block}\n`) : null);
// (A page that builds after it loads, or has sections, unless it keeps its own place: Studio's gallery's.)
// (Sections it can't read count: the block's own writing says why.)
// (A page whose headings sectionsOf refuses keeps the block: home.mjs's sections step says what's wrong with them.)
const hasSections = (/** @type {string} */ page) => { try { return sectionsOf(page).length > 0; } catch { return true; } };
const keepsPlace = (/** @type {string} */ page) => (/<html[^>]*\sdata-drawing[\s>]/.test(page) || hasSections(page)) && !/<html[^>]*\sdata-own-place[\s>]/.test(page);
const atHeadEnd = (/** @type {string} */ page, /** @type {string} */ block) => (/\n *<\/head>/.test(page) ? page.replace(/\n( *)<\/head>/, (_, indent) => `\n    ${block}\n${indent}</head>`) : null);
const BLOCKS = [
  { name: "fallback fonts", text: fallbackFonts, place: atFirstStyle },
  { name: "craft rules", text: () => craftRules, place: atFirstStyle },
  { name: "motion curves", text: shared("motion curves", CURVES), place: atFirstStyle },
  { name: "gain and loss", text: shared("gain and loss", GAIN_LOSS), place: atFirstStyle },
  { name: "word rules", text: (/** @type {string} */ page) => (holdsWord(page) ? wordRules : null), place: atFirstStyle },
  { name: "word", marks: ["<!-- word -->", "<!-- /word -->"], text: (/** @type {string} */ page) => (holdsWord(page) ? `<!-- word -->${WORD}<!-- /word -->` : null) },
  {
    name: "place", marks: ["<!-- place -->", "<!-- /place -->"], text: (/** @type {string} */ page, /** @type {string} */ file) => (keepsPlace(page) ? placeKept(page, file) : null),
    place: atHeadEnd,
  },
  { name: "arrives", marks: ["<!-- arrives -->", "<!-- /arrives -->"], text: (/** @type {string} */ page, /** @type {string} */ file) => (opened.has(file) && !launchOf(page) ? ARRIVES : null), place: atHeadEnd },
  {
    name: "launch", marks: ["<!-- launch -->", "<!-- /launch -->"], text: launchApp,
    place: (/** @type {string} */ page, /** @type {string} */ block) => {
      const { indent, end } = /** @type {NonNullable<ReturnType<typeof launchOf>>} */ (launchOf(page));
      return page.slice(0, end) + indent + block + "\n" + page.slice(end);
    },
  },
  {
    // (In the head after what the first paint waits on (its stylesheets, fonts and launch block), else the charset, and as
    // early as that: the browser asks for what it has read of the page, and at the head's end, past /exposed/'s 800 lines
    // of style, the first number came 0.1 s later. Past launch.js, which WebKit's parser waits on before it reads a link
    // past it: one small script's round trip, measured in Studio's numbers above, against holding launch.js behind them.)
    name: "modules", marks: ["<!-- modules -->", "<!-- /modules -->"], text: modulesBlock,
    place: (/** @type {string} */ page, /** @type {string} */ block) => {
      const after = [...page.slice(0, page.indexOf("</head>")).matchAll(/^ *(?:<!-- \/launch -->|<meta charset="utf-8" \/>|<link\b([^>]*)>)\n/gm)]
        .filter(([, link]) => { if (link === undefined) return true; const { rel, as } = attributes(link); return rel === "stylesheet" || (rel === "preload" && as === "font"); }).at(-1);
      if (!after) return null;
      const end = /** @type {number} */ (after.index) + after[0].length;
      return page.slice(0, end) + `    ${block}\n` + page.slice(end);
    },
  },
  { name: "soon", marks: ["<!-- soon -->", "<!-- /soon -->"], text: (/** @type {string} */ page, /** @type {string} */ file) => modulesBlock(page, file, true), place: () => null },
  { name: "later", marks: ["<!-- later -->", "<!-- /later -->"], text: laterBlock, place: () => null },
];

/** The names of the blocks, in the order they're written. */
export const BLOCK_NAMES = BLOCKS.map(({ name }) => name);

/**
 * A page with every block it holds or takes written as it is now, and what stopped one.
 * @param {string} page
 * @param {string} file its path, which the names in it start from
 * @returns {{ page: string, problems: string[] }}
 */
export function withBlocks(page, file) {
  /** @type {string[]} */
  const problems = [];
  let now = page;
  for (const { name, marks: [open, close] = [`/* ${name} */`, `/* /${name} */`], text, place } of BLOCKS) {
    const from = now.indexOf(open), to = now.indexOf(close);
    let block;
    try { block = text(now, file); }
    catch (error) { problems.push(`its ${name}: ${/** @type {Error} */ (error).message}`); continue; }
    if (from < 0 && to < 0) {
      if (block !== null) now = place(now, block) || (problems.push(`nowhere to write its ${name}`), now);
    } else if (from < 0 || to < from || now.split(open).length !== 2 || now.split(close).length !== 2) {
      problems.push(`needs exactly one "${open}" and one "${close}" after it`);
    } else if (block === null) problems.push(`holds "${open}" with nothing to write there`);
    else now = now.slice(0, from) + block + now.slice(to + close.length);
  }
  // (choice.js starts the entries it makes through the place block's `entryPlace`: a page that imports it where the block isn't written throws at its first choice.)
  if (/import\(\s*["'][^"']*assets\/lines\/choice\.js["']/.test(now) && !keepsPlace(now)) problems.push(`imports assets/lines/choice.js, which needs the place block this page gets none of`);
  return { page: now, problems };
}
