// The blog, from its posts: one file each, blog/posts/<slug>.html, whose <article> carries everything known about it.
// From the posts alone this checks every number they quote against the server (--only: one post's), then writes everything else:
//
//   website/blog/<slug>/index.html   the post's page: its head (title, description from its summary, canonical, og and
//                                    twitter tags, published and modified times), the post laid out, drawn by blog.js
//   website/blog/<slug>/panel.html   its X panel (480×600): the lead chart as written on its day, from the chain's start
//   website/blog/index.html          the index, newest first, a divider at each month, each post by its lead
//   website/blog/feed.xml            the Atom feed
//   website/blog/sitemap.xml         every blog address with its lastmod (robots.txt names it)
//
//   bun scripts/blog.mjs [server]          checks every post's numbers, then writes the pages
//   bun scripts/blog.mjs --check [server]  fails if a number or a page isn't what it'd be now
//   bun scripts/blog.mjs --check --only SLUG [server]   that post alone: its numbers and its page (a post's release
//                                          check on its first server, before that server serves it)
//   bun scripts/blog.mjs --only SLUG [server]           that post alone, as a note is made on prod's tree: its numbers
//                                          checked, its pages written, and the blog's index, feed and sitemap with it.
//                                          Another post's numbers are not read, only the value its index entry carries
//                                          (data-then): a post prod holds may be wrong now, as a recount (a version
//                                          bump re-indexes the past, on purpose) moved a number it quotes, and its
//                                          correction rides the next full release. A wrong number in SLUG still fails.
//
// Each page's inline blocks (its fallback faces, the craft rules, the place kept while it builds, its modules preloaded) are page-blocks.mjs's,
// the builder home.mjs checks every page by: a page is written as home.mjs would leave it.
//
// A post, one kind, in HTML's own elements (a new post or an update touches this one file):
//
//   <article>                                     or <article data-x="<X id>">, once its X post is out
//   <h1>Title</h1>                                what its figure (its lead chart's claim) is, or did
//   <time datetime="2026-12-12" class="published">Dec 12, 2026</time>   the day it was written at the close of
//   <p class="summary">The short version.</p>     what follows the title, never the title again: the title, a blank
//                                                 line and it are its X post's text (post-format.mjs's xPost), SHORT
//                                                 characters at most; it is also the description and the feed's
//                                                 summary; every number in it, or in the title, is one its body writes
//   <p class="card"><data value-of="ID@its day" …>70.3%</data> of all bitcoin …, down from <data value-of="ID@2026-11-25" …>78.7%</data> on Nov 25</p>
//                                                 its words on its share card, and on the blog's while it is the newest
//                                                 (assets/home/share.js): the post's one claim, its title's and summary's, in
//                                                 one plain sentence, CARD characters at most after the figure. Its figure, and
//                                                 what the claim holds it against, are two numbers the post writes with their
//                                                 days (whenOf), of one series, or of one less another, or summed over as many
//                                                 days. The card's pencils are that series on days evenly apart (daysOf),
//                                                 from one day to the other or over days="YYYY-MM-DD..YYYY-MM-DD" (a quiet
//                                                 day among its neighbours), as tall as its values from zero, each with
//                                                 its day on it, the figure's red. Whether the sentence says what
//                                                 the post says, no check can tell: give the card alone to a fresh reader,
//                                                 then the title and summary, and ask if they say the same
//   <ul class="updates"><li><time datetime="2026-12-14">Dec 14</time> What changed.</li></ul>   once updated, newest first
//   <bitview-chart …>…</bitview-chart>            the lead chart, first, its claim its figure
//   …the body: <p>, <h2> (each starts a part, its chart if any right after it), <bitview-chart>…
//   </article>
//
// Every post, on its page and on the index alike, opens on one lead (leadOf(), below): its title, its since line (its
// figure, named, on its day, and what it is now), its short version, its lead chart.
//
// A post that tells no one number opens on a picture instead of a chart: no since line, no X panel, and its card is that
// picture beside its title and the plain words of its <p class="card">. Any post may hold, besides charts:
//
//   <bitview-picture src="1.webp" alt="…"></bitview-picture>   a picture, its file in the post's folder (website/blog/<slug>/),
//                                                 right before the <h2> of the part it opens. The post's first is a still of the film
//                                                 its X post shows: once that is out (data-x), it has a play sign and opens it.
//                                                 No video is ever in the site, and nothing in the post needs it
//   <bitview-picture src="still.webp" film="film.js" alt="…"></bitview-picture>   the film itself where it is code: that file of the post's
//                                                 folder draws it (/blog/film.js plays it); it may name pictures and code of that folder
//                                                 ("sand.webp", "./plan.js"). Its still stands there until it does, and stays where it can't
//   <bitview-picture src="1.webp" touch="years" alt="…"></bitview-picture>   a picture that answers a finger: pictures.js of the
//                                                 post's folder draws it by that name (/blog/touch.js), over its still
//   <bitview-apps names="soon miners"></bitview-apps>   the last of its part: a few of Home's apps, each its picture, name and
//                                                 question, a way in
//   <p class="go"><a href="…">…</a></p>           the way in to what a part tells of; <ul class="key"> of links, each with its
//                                                 style="--key:#ffc400", names a picture's colours
//
// In the post, <data value-of="id@YYYY-MM-DD" format="pct"> is a served series' value at a day, and
// "id@YYYY-MM-DD..YYYY-MM-DD" its change between two days, "id@YYYY-MM-DD..YYYY-MM-DD~9" the median of its 9-day changes
// ending on each day of that span (days closed before the post's); every day a post quotes, its own too, has closed; its
// text must be the value as that format writes it (website/blog/format.js), or the run fails saying what it should
// read. A number written without <data> is its day's, checked before its release, never again.
// <bitview-chart series="id id…" from="YYYY-MM-DD" format="pct" label="…"> is a chart of served series (a sum by calendar
// day ends on the last whole one; "id-id" is one less another, in a value-of too); its text is
// the claim the chart makes; its `names`, one a series split by "|", name each line at its end (a chart of two or more
// lines has them, so no colour needs a key; the lead chart too, its first the figure's name in its since line). The lead
// chart's claim writes its first series' value on the published day: the post's figure, the panel's headline and end
// tag, and where "since written" starts (an update never moves it); its `note`, a change the post writes, is said at the
// right edge where it ends, a leader down to where it starts.
// A post is read as HTML reads it (Bun's HTMLRewriter): a comment is never published or checked, and a
// <!-- TODO-FACT: … --> is listed on each run. Its entities are &amp; &lt; &gt; &quot; &#39;; any other character is
// written as itself. Every element that has an end tag is closed by it (the reader takes no end tag as implied: a <p>
// left open would take in what follows). A <data>'s text is read as text, so <0.1% may be written as &lt;0.1% or as is.
import { existsSync, readdirSync, readFileSync, rmSync, writeFileSync, mkdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { CHANGES, FORMATS, ID, ISO_DAY, LINES, changeOf, format, lessOf, parseValueOf, sinceNow, written } from "../website/blog/format.js";
import { dated, monthDay, monthName, monthYear } from "../modules/bitview-charts/dates.js";
import { NUMBER, xText } from "./post-format.mjs";
import { withBlocks } from "./page-blocks.mjs";
import { APPS, POSTERS } from "./home-rows.mjs";

const REPO = join(dirname(fileURLToPath(import.meta.url)), "..");
const POSTS = join(REPO, "blog", "posts"), BLOG = join(REPO, "website", "blog");
const ORIGIN = "https://bitview.space";
/** The subdomains of bitview.space that are live; the site itself is the apex. */
const BITVIEW_HOSTS = new Set(["mcp.bitview.space", "stats.bitview.space", "studio.bitview.space"]);
/** Whether a host is a copy of Bitview, not the site: a test host, this machine, a tailnet (its name or a 100.64.0.0/10 address) or the local network. A name's trailing dot is the same name; an address is only a dotted quad. @param {string} name */
const isCopyHost = (name) => {
  const host = name.replace(/\.$/, "");
  return (
    (host.endsWith(".bitview.space") && !BITVIEW_HOSTS.has(host)) ||
    /(^|\.)localhost$|\.(ts\.net|local)$/.test(host) ||
    (/^\d+(\.\d+){3}$/.test(host) && /^(0\.0\.0\.0|127\.|10\.|192\.168\.|169\.254\.|172\.(1[6-9]|2\d|3[01])\.|100\.(6[4-9]|[7-9]\d|1[01]\d|12[0-7])\.)/.test(host)) ||
    /^\[(::1?|f[cd]|fe80)/.test(host)
  );
};
const args = process.argv.slice(2), check = args.includes("--check"), onlyAt = args.indexOf("--only"), only = onlyAt < 0 ? null : args[onlyAt + 1];
if (onlyAt >= 0 && !only) throw new Error("--only SLUG: bun scripts/blog.mjs [--check] --only SLUG [server]");
/** Whether a post's numbers are checked on this run: every one, or the one --only names. @param {{ slug: string }} post */
const mine = (post) => !only || post.slug === only;
/** Whether this run makes the pages every post feeds (the index, feed and sitemap): all but a --check --only. */
const wide = !only || !check;
if (!process.versions.bun) (console.error("scripts/blog.mjs runs on bun (it reads posts with Bun's HTMLRewriter): bun scripts/blog.mjs"), process.exit(1));
const SERVER = args.find((arg, i) => !arg.startsWith("--") && (onlyAt < 0 || i !== onlyAt + 1)) ?? ORIGIN;
/** Whether a date is a day, YYYY-MM-DD. @param {string | undefined} date */
const isDay = (date) => DAY_ID.test(date ?? "") && new Date(`${date}T00:00:00Z`).toJSON()?.slice(0, 10) === date;
/** The attributes a <bitview-chart> takes (the lead's also `note`). */
const CHART = ["series", "from", "format", "label", "names"];
/** The attributes a <bitview-picture> takes. */
const PICTURE = ["src", "film", "touch", "alt"];
/** A line's name, at most this many characters: it fits beside its line on the narrowest plot (362px, a 382px phone's). */
const NAME = 28;
/** The longest a post's X text (its title, a blank line, its summary) runs: before X folds it behind "Show more" (its link after it). */
const SHORT = 200;
/** The longest a card's words run after its figure: three lines beside the pencils (share.css). */
const CARD = 90;
/** How many pencils a card has beside its words (as many as were drawn, assets/home/pencils/draw.js), and how many with some under them, each this percent of the tallest at most. */
const PENCILS = 10, MOST = 12, UNDER = 15;
const SERIES_ID = new RegExp(`^${ID}$`);
const DAY_ID = new RegExp(`^${ISO_DAY}$`);
const ABOUT = "What's new or unusual on the Bitcoin chain, every number a live series.";
/** Words a minute, for the meta line's reading time. */
const PACE = 230;

/** What's wrong, all of it, said at the end. @type {string[]} */
const problems = [];

const escape = (/** @type {string} */ text) => text.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
/** Text with its entities read once (escape writes them again). @param {string} text */
const unescape = (text) => text.replace(/&lt;/g, "<").replace(/&gt;/g, ">").replace(/&quot;/g, '"').replace(/&#39;/g, "'").replace(/&amp;/g, "&");
/** HTML's text as it reads: its text alone, entities read, HTML's whitespace (not a no-break space) one space. @param {string} html */
const plain = (html) => {
  let text = "";
  new HTMLRewriter().onDocument({ text(chunk) { text += chunk.text; } }).transform(html);
  return unescape(text).replace(/[\t\n\f\r ]+/g, " ").trim();
};
/** Where HTML starts a tag (or a comment): a "<" before a letter, "/", "!" or "?"; any other "<" is text. */
const TAG = /<[a-zA-Z/!?]/;
/** A mark `elements` puts around the `i`th element it finds: before it (<), around its content ([ ]), after it (>). @param {number} i @param {string} at */
const mark = (i, at) => `\uE000${i}${at}\uE000`;
const MARKS = /\uE000\d+[<[\]>]\uE000/g;
/**
 * An element as HTML reads it: its tag; its attributes, entities read, as a list as written (a repeat too) and by name;
 * its whole and inner HTML as written; whether its end tag closed it (one without content needs none).
 * @typedef {{ tag: string, attributeList: [string, string][], attrs: Record<string, string>, whole: string, inner: string, closed: boolean }} ElementRead
 */
/**
 * Every element `selector` finds in `html`, in source order, as HTML reads it (Bun's HTMLRewriter); and `rest`, `html`
 * without them. (Marks, as HTMLRewriter tells no element's place in the source; and the pages are written from the post
 * as written, which a tree read back would have to write again.)
 * @param {string} html @param {string} selector @returns {{ list: ElementRead[], rest: string }}
 */
function elements(html, selector) {
  /** @type {{ tag: string, attributeList: [string, string][], content: boolean, closed: boolean }[]} */
  const found = [];
  const marked = new HTMLRewriter().on(selector, {
    element(el) {
      const i = found.length, raw = { html: true }, one = { tag: el.tagName, attributeList: /** @type {[string, string][]} */ ([...el.attributes].map(([name, value]) => [name, unescape(value)])), content: el.canHaveContent, closed: !el.canHaveContent };
      found.push(one);
      el.before(mark(i, "<"), raw), el.after(mark(i, ">"), raw);
      // (An open element's end comes with the next end tag of an element it's in, or never, at the file's end. `el` is
      // gone by its end tag: its tag is read from `one`.)
      if (el.canHaveContent) el.prepend(mark(i, "["), raw), el.append(mark(i, "]"), raw), el.onEndTag((end) => void (one.closed = end.name === one.tag));
    },
  }).transform(html);
  // (An element open at the file's end gets no mark after it: it runs to the end, as it takes in all that follows.)
  const between = (/** @type {string} */ a, /** @type {string} */ b) => marked.slice(marked.indexOf(a) + a.length, marked.includes(b) ? marked.indexOf(b) : undefined).replace(MARKS, "");
  return {
    list: found.map(({ tag, attributeList, content, closed }, i) => ({ tag, attributeList, attrs: Object.fromEntries(attributeList), closed, whole: between(mark(i, "<"), mark(i, ">")), inner: content ? between(mark(i, "["), mark(i, "]")) : "" })),
    rest: marked.replace(/\uE000(\d+)<\uE000[\s\S]*?\uE000\1>\uE000/g, "").replace(MARKS, ""),
  };
}
/** An HTML fragment's top-level elements, and its text outside them. @param {string} html */
const children = (html) => {
  const { list, rest } = elements(`<x-root>${html}</x-root>`, "x-root > *");
  return { list, rest: rest.slice("<x-root>".length, -"</x-root>".length) };
};

/**
 * A post's updates, newest first, each a day on or after `published`.
 * @param {ElementRead} list its <ul class="updates"> @param {string} published @param {(what: string) => void} wrong
 */
function readUpdates(list, published, wrong) {
  const items = children(list.inner);
  if (items.rest.trim()) wrong(`text in the updates outside an <li>: "${items.rest.trim().slice(0, 60)}"`);
  /** @type {{ date: string, text: string, html: string, note: string }[]} */
  const updates = [];
  for (const li of items.list) {
    const [stamp] = children(li.inner).list, inner = li.inner.trimStart();
    if (li.tag !== "li" || stamp?.tag !== "time" || !inner.startsWith(stamp.whole)) wrong(`an update isn't <li><time datetime="YYYY-MM-DD">…</time> what changed</li>: "${plain(li.whole).slice(0, 60)}"`);
    else {
      const html = inner.slice(stamp.whole.length).trim();
      updates.push({ date: stamp.attrs.datetime ?? "", text: stamp.inner, html, note: plain(html) });
    }
  }
  for (const [i, u] of updates.entries()) {
    if (!isDay(u.date) || u.date < published) wrong(`update "${u.date}" isn't a day, YYYY-MM-DD, on or after ${published}`);
    else if (u.text !== monthDay(u.date)) wrong(`update ${u.date}'s <time> should read "${monthDay(u.date)}"`);
    if (i && u.date > updates[i - 1].date) wrong(`updates aren't newest first (${u.date} after ${updates[i - 1].date})`);
    if (!u.note) wrong(`update ${u.date} says nothing`);
  }
  return updates;
}

/**
 * Every attribute the page reads from a chart, checked here so a chart that passes draws.
 * @param {ElementRead[]} charts @param {ElementRead | undefined} lead the one that may take a `note` @param {(what: string) => void} wrong
 */
function checkCharts(charts, lead, wrong) {
for (const b of charts) {
  const { series, format: fmt, label, names } = b.attrs, ids = series?.split(" ") ?? [], said = names?.split("|") ?? [], attributeNames = b.attributeList.map(([name]) => name);
  const chart = (/** @type {string} */ what) => wrong(`the chart of ${series ?? "no series"}: ${what}`);
  for (const name of new Set(attributeNames.filter((name, j) => attributeNames.indexOf(name) !== j))) chart(`${name}="…" is written twice`);
  for (const name of Object.keys(b.attrs)) if (!CHART.includes(name) && !(b === lead && name === "note")) chart(`no attribute "${name}" ${name === "note" ? "but on the lead chart" : `(a chart takes ${CHART.join(", ")}; the lead also note)`}`);
  if (!series?.trim() || ids.some((id) => !SERIES_ID.test(id))) chart(`series="${series ?? ""}" isn't one or more ids split by a space`);
  if (!Object.hasOwn(FORMATS, fmt ?? "")) chart(`format="${fmt ?? ""}" isn't one of ${Object.keys(FORMATS).join(", ")}`);
  else if (fmt === "relative") chart(`format="relative" says a change between two days; a chart draws a series' values`);
  if (b.attrs.from !== undefined && !isDay(b.attrs.from)) chart(`from="${b.attrs.from}" isn't a day, YYYY-MM-DD`);
  if (!label?.trim()) chart(`it needs a label="…" (its caption and accessible name)`);
  if (ids.length > LINES.length) chart(`it draws ${ids.length} lines; a chart has colours for ${LINES.length}`);
  if ((ids.length > 1 || names !== undefined || b === lead) && (said.length !== ids.length || said.some((name) => !name.trim())))
    chart(`it needs names="…|…", one a line${b === lead ? ", the first its since line's name" : ""} (it has ${names === undefined ? "none" : `"${names}"`})`);
  for (const name of said) if (name.length > NAME) chart(`the name "${name}" is ${name.length} characters; a name fits beside its line on a phone at ${NAME}`);
}
}

/**
 * A post's pictures, each with its size, and its walls of apps: where they stand, and that their files are there.
 * @param {ElementRead[]} blocks the post's, in order @param {string} slug @param {(what: string) => void} wrong
 */
async function checkPictures(blocks, slug, wrong) {
  for (const [i, b] of blocks.entries()) {
    if (b.tag === "bitview-apps" && (b.attributeList.map(([name]) => name).join() !== "names" || b.inner.trim() || (blocks[i + 1] && !["h2", "bitview-picture"].includes(blocks[i + 1].tag)))) wrong('<bitview-apps names="soon miners"></bitview-apps> is written so, the last of its part');
    if (b.tag !== "bitview-picture") continue;
    const { src = "", film, touch, alt } = b.attrs, picture = (/** @type {string} */ what) => wrong(`the picture ${src || "without a src"}: ${what}`);
    if (b.attributeList.some(([name]) => !PICTURE.includes(name)) || b.inner.trim()) picture(`a picture takes ${PICTURE.join(", ")}, and nothing inside it`);
    if (!alt?.trim()) picture(`it needs an alt="…", what it shows for who can't see it`);
    if (blocks[i + 1]?.tag !== "h2") picture("it stands right before the <h2> of the part it opens");
    if (film !== undefined && touch !== undefined) picture("it is a film or it answers a finger, not both");
    for (const [name, code] of [["film", film], ["touch", touch && "pictures.js"]]) {
      if (code === undefined) continue;
      if (code !== (name === "film" ? "film.js" : "pictures.js") || !existsSync(join(BLOG, slug, code))) picture(`its ${name}="…" is drawn by website/blog/${slug}/${name === "film" ? "film.js" : "pictures.js"}`);
      else {
        for (const file of named(slug, code)) if (!existsSync(join(BLOG, slug, file))) picture(`${code} names ${file}, which isn't in website/blog/${slug}/`);
        if (name === "touch" && !(await import(join(BLOG, slug, code))).pictures[touch]) picture(`touch="${touch}" is none of ${code}'s pictures`);
      }
    }
    if (!/^[a-z0-9-]+\.webp$/.test(src) || !existsSync(join(BLOG, slug, src))) picture(`no file website/blog/${slug}/${src || "NAME.webp"}`);
    if (existsSync(join(BLOG, slug, src))) sizes.set(b, await new Bun.Image(readFileSync(join(BLOG, slug, src))).metadata());
  }
}
/** The pictures and code of its folder that a post's film, or its touchable pictures, draw with: what that file names, and what those name. @param {string} slug @param {string} file @returns {Set<string>} */
const named = (slug, file, found = /** @type {Set<string>} */ (new Set())) => {
  if (file.endsWith(".js") && existsSync(join(BLOG, slug, file)))
    for (const name of readFileSync(join(BLOG, slug, file), "utf8").match(/(?<=")[a-z0-9-]+\.webp(?=")|(?<="\.\/)[a-z0-9-]+\.js(?=")/g) ?? []) if (!found.has(name)) named(slug, name, found.add(name));
  return found;
};
/** Each picture's width and height. @type {Map<ElementRead, { width: number, height: number }>} */
const sizes = new Map();

/** The card of a post that opens on a picture: its words alone, plain, every number in them the post's. @param {ElementRead} card @param {ElementRead[]} others @param {(what: string) => void} wrong */
function readWords(card, others, wrong) {
  const line = plain(card.inner), wrote = new Set(numbers(others.map((b) => plain(b.whole)).join(" "))), unwritten = numbers(line).filter((n) => !wrote.has(n));
  if (elements(card.inner, "*").list.length || !line || line.length > CARD) wrong(`its <p class="card"> is plain words, ${CARD} characters at most (it has ${line.length})`);
  if (unwritten.length) wrong(`its card writes ${unwritten.join(", ")}, which its post doesn't`);
}

/**
 * What a card's value-of names: a series at a day ("id@day"), or its change over the days up to one ("id@day..day"); a
 * series less another's ("tx_count-block_count": the transactions that aren't a miner's reward).
 * @param {string} spec @returns {{ id: string, day: string, span: number } | null}
 */
const cardValueOf = (spec) => {
  const [, id, from, to = from] = new RegExp(`^(${ID})@(${ISO_DAY})(?:\\.\\.(${ISO_DAY}))?$`).exec(spec) ?? [];
  return isDay(from) && isDay(to) && from <= to ? { id, day: to, span: (Date.parse(to) - Date.parse(from)) / 864e5 } : null;
};
/** How a card may say when a value was, read on `published`: its day, its month, a past year; or the days it's a sum over, or their last. @param {{ day: string, span: number }} value @param {string} published */
const whenOf = ({ day, span }, published) => {
  const year = day.slice(0, 4), same = year === published.slice(0, 4), month = monthYear(day.slice(0, 7), true);
  if (span) {
    const first = new Date(Date.parse(day) - (span - 1) * 864e5).toJSON().slice(0, 10);
    return [`${monthDay(first)} to ${first.slice(0, 7) === day.slice(0, 7) ? Number(day.slice(8)) : monthDay(day)}`, `to ${monthDay(day)}`];
  }
  return [`on ${same ? monthDay(day) : dated(day)}`, `in ${same ? month.replace(` ${year}`, "") : month}`, ...(same ? [] : [`in ${year}`]), ...(day.endsWith("-12-25") ? [`on Christmas Day ${year}`, `on Christmas ${year}`] : [])];
};
/** A post's words sentence by sentence, as a card's are looked up in them: its months short, its "one" a 1. @param {string} text */
const sentencesOf = (text) => text.replace(/\b(Jan|Feb|Mar|Apr|Jun|Jul|Aug|Sep|Oct|Nov|Dec)[a-z]+(?= \d)/g, "$1").replace(/\bone\b/gi, "1").toLowerCase().split(/(?<=[.!?]) +/);
/**
 * A post's card: its words, and what its pencils are. A post makes one claim, in its title and summary, and the card says
 * that one: its figure, which is the red pencil, and what the line holds it against, each written in the post with its day.
 * @param {ElementRead} card @param {ElementRead[]} others the post's other blocks @param {string} published @param {(what: string) => void} wrong
 */
function readCard(card, others, published, wrong) {
  const found = elements(card.inner, "*").list, [figure, against] = found, values = found.map((d) => cardValueOf(d.attrs["value-of"] ?? ""));
  const [of, to] = values, { class: _, days: stretch = "", ...odd } = card.attrs;
  if (found.length !== 2 || found.some((d) => d.tag !== "data") || !card.inner.startsWith(figure.whole) || !of || !to || Object.keys(odd).length)
    return wrong(`its <p class="card"> is <data …>its figure</data>, what it is, and <data …>what it is held against</data> with its day; its pencils are the days between the two, or days="YYYY-MM-DD..YYYY-MM-DD"`), null;
  const { id, day } = of, both = [of.day, to.day].sort(), [from, end] = stretch ? stretch.split("..") : both;
  if (to.id !== id || to.span !== of.span || against.attrs.format !== figure.attrs.format || to.day === day) return wrong(`its card holds ${figure.attrs["value-of"]} (${figure.attrs.format}) against ${against.attrs["value-of"]} (${against.attrs.format}): the same series, over as many days, on two days`), null;
  if (!isDay(from) || !isDay(end) || from > both[0] || end < both[1] || end > published) return wrong(`its card's days="${stretch}" aren't a stretch up to ${published} with ${both.join(" and ")} in it`), null;
  const texts = found.map((d) => plain(d.inner)), at = card.inner.indexOf(against.whole, figure.whole.length), between = plain(card.inner.slice(figure.whole.length, at)), after = plain(card.inner.slice(at + against.whole.length));
  const line = plain(card.inner.slice(figure.whole.length)).replaceAll("'", "’"), words = others.map((b) => plain(b.whole)), sentences = words.flatMap(sentencesOf), quoted = others.flatMap((b) => elements(b.whole, "data").list);
  const next = (Date.parse(day) - Date.parse(to.day)) / 864e5 === 1 ? ["the day before"] : [], whens = [whenOf(of, published), [...whenOf(to, published), ...next]];
  if (day !== published && !whens[0].some((when) => between.includes(when))) wrong(`its card doesn't say its figure is ${day}'s: "${whens[0].join('", "')}"`);
  const when = whens[1].find((when) => `${between} ${after}`.includes(when));
  if (!when) wrong(`its card doesn't say ${texts[1]} is ${to.day}'s: "${whens[1].join('", "')}"`);
  // (In the post's words: the same number of the same day, or, where it's written plain, in one sentence with its day.)
  for (const [i, d] of found.entries()) {
    const reads = (/** @type {string} */ n) => { try { return format(d.attrs.format)(written(n)) === texts[i]; } catch { return false; } };
    if (!quoted.some((q) => q.attrs["value-of"] === d.attrs["value-of"] && q.attrs.format === d.attrs.format) && !sentences.some((s) => whens[i].some((when) => s.includes(when.toLowerCase())) && numbers(s.toUpperCase()).some(reads)))
      wrong(`its card writes ${texts[i]} of ${d.attrs["value-of"]?.split("@")[1]}, which its post doesn't: a card says what its post says, "${whens[i].join('", "')}"`);
  }
  const wrote = new Set(numbers([...words, ...sentences].join(" "))), unwritten = numbers(`${between} ${after}`).filter((n) => !wrote.has(n));
  if (unwritten.length) wrong(`its card writes ${unwritten.join(", ")}, which its post doesn't`);
  if (line.length > CARD) wrong(`its card's line is ${line.length} characters; the card has room for ${CARD}: "${line}"`);
  return { figure: texts[0], against: texts[1], format: figure.attrs.format, line, when, published, id, span: of.span, day, to: to.day, from, end, row: /** @type {import("../website/assets/home/pencils/draw.js").Row} */ ({ pencils: [], days: [], red: 0, against: 0 }) };
}

/** A post's X post, the one its own words or its film went out in. (X goes by the id alone: one from another account opens too.) @param {string} id */
const onX = (id) => `https://x.com/_bitview_/status/${id}`;
/** Every number a text writes, as posts write one (post-format.mjs). @param {string} text */
const numbers = (text) => [...text.matchAll(new RegExp(NUMBER, "g"))].map(([n]) => n);

/**
 * A post, read from its file's <article>; null, with what's wrong said, when it can't be read as one. One that opens on a
 * picture has that as its `cover`, and neither a `lead` chart nor a `card` of pencils.
 * @param {string} file
 */
async function read(file) {
  const path = `blog/posts/${file}`, source = readFileSync(join(REPO, path), "utf8"), slug = file.slice(0, -".html".length);
  const wrong = (/** @type {string} */ what) => problems.push(`${path}: ${what}`);
  if (source.includes("\uE000")) return wrong("it holds U+E000, the character the reader marks elements with"), null;
  // (Comments gone once, here: nothing after reads one.)
  /** @type {string[]} */
  const todos = [];
  const html = new HTMLRewriter().onDocument({
    comments(c) {
      const todo = /^\s*TODO-FACT:\s*([\s\S]*?)\s*$/.exec(c.text);
      if (todo) todos.push(todo[1]);
      c.remove();
    },
  }).transform(source);
  for (const entity of new Set(html.match(/&(?!(?:amp|lt|gt|quot|#39);)[^\s&;<]*;?/g)))
    wrong(entity.endsWith(";") ? `"${entity}": write the character itself (a post reads &amp; &lt; &gt; &quot; &#39; only)` : `"${entity}": an & is written &amp;`);
  // (Read wrong past an open element: what follows would be in it.)
  const open = elements(html, "*").list.filter((e) => !e.closed);
  for (const e of open) wrong(`a <${e.tag}> has no </${e.tag}> (the reader takes no end tag as implied: it would take in what follows): "${plain(e.inner).slice(0, 40)}…"`);
  if (open.length) return null;
  // (A copy's address: Share names the address it's opened on, so a link pasted from the test host next.bitview.space, or a
  // local, tailnet or network copy, sent readers there. Bitview's own hosts are the site, its MCP server and Studio's redirect; the host
  // is read as a browser reads it, so //next.bitview.space/ and https://bitview.space@next.bitview.space/ are caught too.)
  for (const { attrs: { href = "" } } of elements(html, "a").list) {
    const host = URL.parse(href, ORIGIN)?.hostname ?? "";
    if (isCopyHost(host)) wrong(`a link to ${href.length > 48 ? `${href.slice(0, 48)}…` : href}: ${host} is a copy of Bitview, not the site: a link is bitview.space's`);
  }
  const top = children(html), [article] = top.list;
  if (top.list.length !== 1 || article.tag !== "article" || top.rest.trim()) return wrong("the file isn't one <article> and nothing else"), null;
  const { "data-x": xId = "", ...odd } = article.attrs;
  if (Object.keys(odd).length || (article.attrs["data-x"] !== undefined && !/^\d+$/.test(xId))) wrong(`<article ${article.attributeList.map(([k, v]) => `${k}="${v}"`).join(" ")}>: an <article> takes data-x="<X id>" alone, its X post's`);
  const { list: blocks, rest } = children(article.inner), [h1, time, summary, card, fifth] = blocks;
  const list = fifth?.tag === "ul" && fifth.attrs.class === "updates" ? fifth : null;
  if (rest.trim()) wrong(`text outside a block: "${rest.trim().slice(0, 60)}"`);
  if (h1?.tag !== "h1" || time?.tag !== "time" || time.attrs.class !== "published" || summary?.tag !== "p" || summary.attrs.class !== "summary")
    return wrong(`it doesn't start <h1>, <time class="published">, <p class="summary">`), null;
  if (card?.tag !== "p" || card.attrs.class !== "card") return wrong(`no <p class="card"> after its summary: the one line written for its share card, "<data …>its figure</data> and what follows it"`), null;
  const published = time.attrs.datetime ?? "", title = plain(h1.inner), short = plain(summary.inner);
  if (!/^[a-z0-9-]+$/.test(slug)) wrong(`its name "${slug}" isn't an address (a-z, 0-9, -)`);
  if (elements(h1.inner, "*").list.length) wrong("its <h1> is its title: text alone");
  if (!isDay(published)) wrong(`published "${published}" isn't a day, YYYY-MM-DD`);
  else if (time.inner !== dated(published)) wrong(`<time class="published"> should read "${dated(published)}"`);
  const updates = list ? readUpdates(list, published, wrong) : [];
  // (Every number anywhere in it, title, summary and updates too, checked against the server later; its text as read.)
  const data = (/** @type {ElementRead} */ d) => ({ whole: d.whole, spec: d.attrs["value-of"] ?? "", fmt: d.attrs.format ?? "", text: unescape(d.inner) });
  const dataElements = elements(html, "data").list, others = blocks.filter((b) => b !== card), datas = others.flatMap((b) => elements(b.whole, "data").list).map(data);
  for (const d of dataElements)
    if (d.attributeList.map(([name]) => name).sort().join(" ") !== "format value-of" || TAG.test(d.inner)) wrong(`${d.whole}: a <data> is written <data value-of="…" format="…">its number</data>`);
  // (Its blocks, each a top-level element after the summary and any updates: the body, the lead chart first.)
  const post = blocks.slice(list ? 5 : 4), lead = post[0], led = lead?.tag === "bitview-chart", cover = lead?.tag === "bitview-picture" ? lead : null;
  // (The title and summary are its X post: whole above its link, and nothing the body doesn't say. A number in either is
  // one the body after the lead chart writes, as written: the lead's claim repeats them, so it can't vouch for them.)
  const x = xText(title, short).length;
  if (x > SHORT) wrong(`its title and summary are ${x} characters as its X post; an X post folds past ${SHORT}`);
  const said = new Set(numbers(plain(post.slice(1).map((b) => b.whole).join(" "))));
  if (cover) readWords(card, others, wrong);
  for (const [where, text] of [["title", title], ["summary", short]]) {
    const unsaid = numbers(text).filter((n) => !said.has(n));
    if (unsaid.length) wrong(`its ${where} writes ${unsaid.join(", ")}, which its body doesn't: a short version says what the post says`);
  }
  const charts = post.filter((b) => b.tag === "bitview-chart"), onCard = cover ? null : readCard(card, others, published, wrong);
  await checkPictures(post, slug, wrong);
  if (!onCard && !cover) return null;
  if (!led && !cover) wrong("the post starts with neither its lead <bitview-chart> nor a <bitview-picture>");
  if (elements(html, "bitview-chart").list.length !== charts.length) wrong("a <bitview-chart> inside another element (a chart is a block of its own)");
  // (Its parts: the lead, then one per <h2>; at most one chart each, right after the <h2>, as the page sets it.)
  for (const [i, b] of post.entries()) if (i && b.tag === "bitview-chart" && post[i - 1].tag !== "h2") wrong(`the chart of ${b.attrs.series}: a chart comes right after its part's <h2> (one a part)`);
  checkCharts(charts, led ? lead : undefined, wrong);
  const minutes = Math.ceil(plain(post.map((b) => b.whole).join(" ")).split(" ").length / PACE);
  const known = { slug, path, todos, datas, x: xId, title, published, summary: summary.inner, short, updates, updated: updates[0]?.date ?? published, blocks: post, minutes };
  if (cover) return { ...known, cover, words: plain(card.inner), card: null, lead: null };
  if (!led || !onCard) return null;
  const id = lead.attrs.series?.split(" ")[0] ?? "";
  // (The lead chart's claim: its first series' value on the published day, the post's figure.)
  const [first] = elements(lead.inner, "data").list, claim = first && data(first);
  if (claim?.spec !== `${id}@${published}`) return wrong(`the lead chart's claim doesn't write ${id}@${published}: its first <data> is the post's figure`), null;
  // (Its figure and since line write the claim as the chart's format, and say the change since in its change format.)
  if (lead.attrs.format !== undefined && claim.fmt !== lead.attrs.format) wrong(`the lead chart's claim is format="${claim.fmt}", its chart format="${lead.attrs.format}"`);
  else {
    // (The panel ends its line at the claim as written, read back.)
    try { written(claim.text); } catch (error) { wrong(`the lead chart's claim: ${/** @type {Error} */ (error).message}`); }
    if (Object.hasOwn(FORMATS, lead.attrs.format ?? "") && !Object.hasOwn(CHANGES, lead.attrs.format)) wrong(`the lead chart's format "${lead.attrs.format}" has no change format; a lead chart is one of ${Object.keys(CHANGES).join(", ")}`);
  }
  let note = null;
  if (lead.attrs.note) try {
    const said = datas.find((d) => d.spec === lead.attrs.note), { from, to, span } = parseValueOf(lead.attrs.note);
    if (!said || !to || span) throw new Error("it isn't a change the post writes");
    // (Drawn from its start day: a day before the chart's first has nowhere to stand.)
    if (lead.attrs.from && from < lead.attrs.from) throw new Error(`it starts before the chart's from="${lead.attrs.from}"`);
    const v = written(said.text), size = Math.abs(v), days = (Date.parse(to) - Date.parse(from)) / 864e5;
    if (!v) throw new Error(`it writes no change (${said.text})`);
    // (Short, in whole thousands, the unit kept: −834k BTC.)
    const short = said.fmt.endsWith("btc") ? `${v < 0 ? "−" : "+"}${size >= 1e6 ? `${+(size / 1e6).toFixed(2)}M` : `${Math.round(size / 1e3)}k`} BTC` : said.text;
    note = { from, day: to, text: `${short} in ${days} day${days === 1 ? "" : "s"}` };
  } catch (error) {
    wrong(`the lead chart's note "${lead.attrs.note}": ${/** @type {Error} */ (error).message}`);
  }
  return {
    ...known, cover: null, card: onCard,
    lead: { ...lead.attrs, id, name: lead.attrs.names?.split("|")[0] ?? "", then: NaN, thenText: claim.text, claim: lead.inner, note },
  };
}

/** Fails the run with every problem, if there's one. */
const stopOnProblems = () => {
  if (!problems.length) return;
  console.error(problems.map((p) => `- ${p}`).join("\n"));
  process.exit(1);
};

const posts = (await Promise.all(readdirSync(POSTS).filter((file) => file.endsWith(".html")).map(read))).filter((post) => post !== null)
  .sort((a, b) => b.published.localeCompare(a.published) || a.slug.localeCompare(b.slug));
/** @typedef {NonNullable<Awaited<ReturnType<typeof read>>>} Post */
/** @typedef {Extract<Post, { cover: null }>} Charted a post that opens on its lead chart */
/** The newest post that opens on a chart: the Blog's own share card is its pencils. */
const charted = /** @type {Charted} */ (posts.find((p) => p.lead));
// (A post read wrong isn't checked or written: its pages would be written from what it doesn't say.)
stopOnProblems();
// (A post's folder holds its page, its panel if it opens on a chart, its pictures and the code that draws them, and, for its parts' addresses, the page info home.mjs writes and the
// moved.txt that sends on the ones it had: anything else is left behind.)
const slugs = new Map(posts.map((p) => [p.slug, new Set(["index.html", "page-info.json.gz", "moved.txt", ...(p.lead ? ["panel.html"] : []), ...p.blocks.flatMap(({ tag, attrs }) => (tag !== "bitview-picture" ? [] : [attrs.src, ...[attrs.film, attrs.touch && "pictures.js"].filter((code) => code !== undefined).flatMap((code) => [code, ...named(p.slug, code)])]))])]));
for (const entry of readdirSync(BLOG, { withFileTypes: true }).filter((e) => e.isDirectory())) {
  if (!slugs.has(entry.name)) problems.push(`website/blog/${entry.name}/: no post blog/posts/${entry.name}.html (a post taken away? delete its folder)`);
  else for (const f of readdirSync(join(BLOG, entry.name)).filter((f) => !slugs.get(entry.name)?.has(f))) problems.push(`website/blog/${entry.name}/${f}: no page of its post's (delete it)`);
}

/** A file as it should read now: written, or under --check a problem. An index.html (the pages home.mjs keeps blocks in; not a panel) has them written first. @param {string} path @param {string} text */
function put(path, text) {
  // (--only: the post's own pages and, unless checking, the blog's three made from every post; never another post's.)
  if (only && !path.startsWith(`website/blog/${only}/`) && !(wide && /^website\/blog\/(?:index\.html|feed\.xml|sitemap\.xml)$/.test(path))) return;
  if (path.endsWith("/index.html")) {
    const { page, problems: stopped } = withBlocks(text, join(REPO, path));
    problems.push(...stopped.map((what) => `${path}: ${what}`));
    text = page;
  }
  const file = join(REPO, path);
  if ((existsSync(file) ? readFileSync(file, "utf8") : "") === text) return;
  if (check) problems.push(`${path} isn't the posts now: run bun scripts/blog.mjs`);
  else (mkdirSync(dirname(file), { recursive: true }), writeFileSync(file, text), console.log(`${path} written`));
}

// ── Every number a post quotes, against the server ──

/** A served series' answer by `index` (day1, hour1, height…) from `start`, a position or a day. @param {string} id @param {number | string} [start] @param {number} [end] @param {string} [index] */
const get = (id, start = 0, end, index = "day1") => lessOf(id, async (one) => {
  const url = `${SERVER}/api/series/${one}/${index}?start=${start}${end === undefined ? "" : `&end=${end}`}`;
  const r = await fetch(url);
  if (!r.ok) throw new Error(`${url}: ${r.status} ${(await r.text()).slice(0, 200)}`);
  return r.json();
});
/** The day1 position of each date, from the server's date series; its last day is still running. */
const dates = /** @type {string[]} */ ((await get("date")).data), days = new Map(dates.map((date, i) => [date, i])), running = dates.at(-1);
/** @type {Map<string, Promise<number>>} */
const values = new Map();
/**
 * A series' value at a day's close, once each.
 * @param {string} id @param {string} date
 */
const at = (id, date) => {
  const key = `${id}@${date}`;
  if (!values.has(key)) {
    const i = days.get(date);
    if (i === undefined) throw new Error(`${key}: no such day on ${SERVER}`);
    if (date === running) throw new Error(`${key}: ${date} is still running on ${SERVER}; a post quotes closed days only`);
    values.set(key, get(id, i, i + 1).then(({ data: [v] }) => {
      if (typeof v !== "number") throw new Error(`${key}: no value on ${SERVER}`);
      return v;
    }));
  }
  return /** @type {Promise<number>} */ (values.get(key));
};

/** @type {Map<string, Promise<unknown>>} */
const servedIds = new Map();
/** A series served by day, asked once each; else an error naming it. @param {string} id */
const served = (id) => servedIds.get(id) ?? servedIds.set(id, get(id, 0, 1).then(() => wholeDays(id))).get(id);
/** Those that are sums by calendar day, whose last day is still running: a chart of one ends on the day before (blog.js). @type {Set<string>} */
const byDay = new Set();
/** Finds whether a series is such a sum: its last 24 hours' is served beside it. @param {string} id */
async function wholeDays(id) {
  await Promise.all(id.split("-").map(async (one) => {
    const day = `${one}_sum_24h`, { status } = await fetch(`${SERVER}/api/series/${day}/day1?start=0&end=1`);
    if (status === 200) byDay.add(id);
    else if (status !== 404) throw new Error(`${day}: ${status} from ${SERVER}`);
  }));
}

/**
 * A series' `span`-day changes, one ending on each day from `from` to `to`: their median, or with `least` the least of
 * them, said with the day its window ends.
 * @param {string} id @param {string} from @param {string} to @param {number} span @param {boolean} least
 */
async function windows(id, from, to, span, least) {
  const a = days.get(from), b = days.get(to), spec = `${id}@${from}..${to}~${span}${least ? "min" : ""}`;
  if (a === undefined || b === undefined || a < span) throw new Error(`${spec}: no such days on ${SERVER}`);
  const { data } = await get(id, a - span, b + 1);
  if (data.length !== b + 1 - (a - span) || data.some((/** @type {unknown} */ v) => typeof v !== "number")) throw new Error(`${spec}: a day without a value on ${SERVER}`);
  const changes = data.slice(span).map((/** @type {number} */ v, /** @type {number} */ i) => ({ v: v - data[i], end: dates[a + i] }));
  if (least) {
    const low = changes.reduce((x, y) => (y.v < x.v ? y : x));
    console.log(`${spec}: the largest fall is ${Math.round(low.v).toLocaleString("en-US")}, in the window ending ${low.end}`);
    return low.v;
  }
  const sorted = changes.map((c) => c.v).sort((x, y) => x - y), n = sorted.length;
  return n % 2 ? sorted[(n - 1) / 2] : (sorted[n / 2 - 1] + sorted[n / 2]) / 2;
}

if (only && !posts.some(mine)) problems.push(`--only ${only}: no post blog/posts/${only}.html`);
for (const post of posts) {
  if (mine(post)) await checked(post);
  // (Since written counts from the value at the published day's close, not as rounded in its text. Read also for a post
  // --only doesn't check, whose index entry carries it: its numbers aren't judged.)
  if ((!mine(post) && !wide) || !post.lead) continue;
  try {
    post.lead.then = await at(post.lead.id, post.published);
    await Promise.all((post.lead.series ?? "").split(" ").map(served));
    if (mine(post) || post === charted) await pencilsOf(post);
  } catch (error) {
    problems.push(`${post.path}: its figure's or its card's days: ${/** @type {Error} */ (error).message}`);
  }
}
/**
 * The days a card's pencils stand for, and what is written on each: the same number of days, months or years apart, whichever is
 * written, from the one day it compares to the other and on through its stretch, as many as `most`: seventeen days divide by
 * nothing but one and seventeen, and there the two stand alone. Months over a year, or where days leave fewer; in a month, the
 * day the two have, or evenly between theirs. A day outside the card's own year says its year; of months, each year's first and the two.
 * @param {Charted["card"]} card @param {number} most @returns {{ day: string, words: string }[]}
 */
function daysOf({ day, to, from, end, published }, most) {
  const [a, b] = [day, to].sort(), [first, last] = [a, b].map((d) => new Date(d)), monthOf = (/** @type {Date} */ d) => d.getUTCFullYear() * 12 + d.getUTCMonth(), gone = (Number(last) - Number(first)) / 864e5, months = monthOf(last) - monthOf(first);
  /** @type {(gap: number, at: (n: number) => Date, say: (d: string, i: number, row: string[], step: number) => string) => { day: string, words: string }[]} `gap`: how many of a unit part the two; `at`: the day `n` of them after the first */
  const evenly = (gap, at, say) => {
    for (let step = 1; step <= gap; step++) {
      if (gap % step) continue;
      const row = Array.from({ length: gap / step + 2 * most }, (_, i) => at((i - most) * step).toJSON().slice(0, 10)).filter((d) => d >= from && d <= end);
      if (row.length <= most) return row.map((d, i) => ({ day: d, words: say(d, i, row, step) }));
    }
    return [];
  };
  const year = (/** @type {string} */ d) => d.slice(0, 4);
  const byDays = evenly(gone, (n) => new Date(Number(first) + n * 864e5), (d) => (year(d) === year(published) ? monthDay(d) : dated(d)));
  const byMonths = evenly(months, (n) => {
    const [y, m] = [first.getUTCFullYear(), first.getUTCMonth() + n], its = first.getUTCDate() + Math.round(((last.getUTCDate() - first.getUTCDate()) * n) / months);
    return new Date(Date.UTC(y, m, Math.max(1, Math.min(its, new Date(Date.UTC(y, m + 1, 0)).getUTCDate()))));
  }, (d, i, row, step) => (step % 12 === 0 ? year(d) : row.every((r) => year(r) === year(published)) || d !== day && d !== to && i && year(row[i - 1]) === year(d) ? monthName(d) : monthYear(d)));
  return (Date.parse(end) - Date.parse(from)) / 864e5 > 366 || byMonths.length > byDays.length ? byMonths : byDays;
}
/** A card's pencils: its series on their days (daysOf), each a percent of the tallest, from zero; and, for a post this run checks, its two numbers and which way they went. @param {Charted} post */
async function pencilsOf(post) {
  const { card } = post, { id, span, from, end } = card, first = /** @type {number} */ (days.get(from));
  const whole = /** @type {number[]} */ ((await get(id, first - span, /** @type {number} */ (days.get(end)) + 1)).data), data = span ? whole.slice(span).map((v, i) => v - whole[i]) : whole;
  const read = (/** @type {number} */ most) => daysOf(card, most).map((r) => ({ ...r, value: data[/** @type {number} */ (days.get(r.day)) - first] }));
  // (Where hardly any stand evenly, eleven or twelve may: the first ones low enough to stand under the words.)
  const beside = read(PENCILS), more = beside.length < 5 ? read(MOST) : [], low = (Math.max(...more.map((r) => r.value)) * UNDER) / 100;
  const row = more.length > PENCILS && more.slice(0, -PENCILS).every((r) => r.value <= low) ? more : beside, picked = row.map((r) => /** @type {number} */ (days.get(r.day)) - first), top = Math.max(...picked.map((i) => data[i]));
  if (!picked.every((i) => data[i] >= 0) || !top) throw new Error(`${id} from ${from} to ${end} has a day without a value, or one below zero, where no pencil can stand: ${picked.map((i) => data[i]).join(", ")}`);
  const [figure, against] = [card.day, card.to].map((day) => /** @type {number} */ (days.get(day)) - first);
  if (![figure, against].every((i) => picked.includes(i))) throw new Error(`its card's two days, ${card.day} and ${card.to}, aren't both a pencil's: ${row.map((r) => r.day).join(", ")}`);
  card.row = { pencils: picked.map((i) => Math.round((data[i] / top) * 100)), days: row.map((r) => r.words), red: picked.indexOf(figure), against: picked.indexOf(against) };
  if (!mine(post)) return;
  if (row.length === 2) console.log(`${post.path}: its card has two pencils, ${card.day} and ${card.to} alone: no even step between them leaves ${PENCILS} or fewer (another day to hold it against would)`);
  for (const [i, text] of /** @type {[number, string][]} */ ([[figure, card.figure], [against, card.against]])) if (format(card.format)(data[i]) !== text) problems.push(`${post.path}: its card's ${text} should read "${format(card.format)(data[i])}"`);
  const way = /\b(up|down) from\b/.exec(card.line)?.[1];
  if (way && (way === "up") !== data[figure] > data[against]) problems.push(`${post.path}: its card says ${way} from ${card.against}, and it went the other way`);
  if (card.line.includes("the most since")) {
    const last = data.slice(0, figure).findLastIndex((v) => v > data[figure]), since = last < 0 ? [] : whenOf({ day: dates[first + last], span }, post.published);
    if (!since.includes(card.when ?? "")) problems.push(`${post.path}: its card says the most since ${card.against} ${card.when}, and it was last higher ${since[0] ?? `before ${from}`}`);
  }
}
/** A post's numbers and charts, against the server. @param {Post} post */
async function checked(post) {
  for (const todo of post.todos) console.log(`${post.path}: TODO-FACT ${todo}`);
  for (const { whole, spec, fmt, text } of post.datas) {
    try {
      const { id, from, to, span, least } = parseValueOf(spec);
      if (span && /** @type {string} */ (to) >= post.published) throw new Error(`its windows' days must have closed before ${post.published}`);
      if (fmt === "relative" && (!to || span)) throw new Error(`format="relative" says a change between two days, value-of="id@YYYY-MM-DD..YYYY-MM-DD"`);
      const v = span ? await windows(id, from, /** @type {string} */ (to), span, least) : to ? changeOf(fmt, await at(id, from), await at(id, to)) : await at(id, from);
      const should = format(fmt)(v);
      if (text !== should) problems.push(`${post.path}: ${whole} should read "${should}"`);
    } catch (error) {
      problems.push(`${post.path}: ${whole}: ${/** @type {Error} */ (error).message}`);
    }
  }
  // (Each chart's series served by day, and its first day a served one.)
  for (const b of post.blocks.filter((b) => b.tag === "bitview-chart")) {
    if (b.attrs.from && !days.has(b.attrs.from)) problems.push(`${post.path}: the chart of ${b.attrs.series}: from="${b.attrs.from}" isn't a day on ${SERVER}`);
    await Promise.all(b.attrs.series.split(" ").map((id) => served(id).catch((/** @type {Error} */ error) => problems.push(`${post.path}: the chart of ${b.attrs.series}: ${error.message}`))));
  }
}
// (No page is written while a number is wrong: its pages would say what the server doesn't.)
stopOnProblems();

// ── The pages ──

/** Whether a post has addresses of its own below its page: one for each of its parts (its h2s), or, with none now, the
 * ones it had (its page info, kept by home.mjs for them). @param {Post} post */
const listed = (post) => post.blocks.some((b) => b.tag === "h2") || existsSync(join(REPO, "website/blog", post.slug, "page-info.json.gz"));
/** A post as a search engine reads an article: the one JSON-LD its page has. Its image in a list, so its card stays the
 * one bitviewd makes for the address (page_info.rs takes over one named alone). @param {Post} post @param {string} url */
const posting = (post, url) => {
  const bitview = { "@type": "Organization", name: "Bitview", url: ORIGIN };
  return JSON.stringify({ "@context": "https://schema.org", "@type": "BlogPosting", headline: post.title, description: post.short, url, mainEntityOfPage: url,
    image: [cardOf(post)], datePublished: post.published, dateModified: post.updated, author: bitview, publisher: bitview }).replaceAll("<", "\\u003c");
};
/**
 * A page's head: what it is, how a link to it previews, its faces and style. `image`: its share card, 1200×630.
 * A post with addresses below it (`listed`), `/blog/<slug>/<part>/`: its head's words then sit in the slot the server
 * writes each address's into, from the page info home.mjs writes from the page (page-blocks.mjs's sectionsOf).
 * @param {{ title: string, description: string, url: string, type: "article" | "website", image: string, alt: string, post?: Post }} page
 */
const head = ({ title, description, url, type, image, alt, post }) => {
  const parts = post && listed(post), { series = "", from = 0 } = (post ?? posts[0]).lead ?? {};
  return `<head>
    <meta charset="utf-8" />
${series ? `    <script>window.asked = {}; for (const url of ${JSON.stringify([...new Set(series.split(/[ -]/))].map((id) => `/api/series/${id}/day1?start=${from}`))}) (window.asked[url] = fetch(url)).catch(() => {}); // (the first chart's; read.js takes each)</script>
` : ""}    <meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover" />
${parts ? `    <meta name="routes" content="listed" />
    <!-- page-info-head -->
` : ""}    <title>${escape(title)} · Bitview</title>
    <meta name="description" content="${escape(description)}" />
    <link rel="canonical" href="${url}" />
    <meta property="og:url" content="${url}" />
    <meta property="og:title" content="${escape(title)}${post ? "" : " · Bitview"}" />
    <meta property="og:description" content="${escape(description)}" />
${post ? `    <script type="application/ld+json">${posting(post, url)}</script>
` : ""}${parts ? `    <!-- /page-info-head -->
` : ""}    <meta name="color-scheme" content="light dark" />
    <meta name="theme-color" content="#ffffff" media="(prefers-color-scheme: light)" />
    <meta name="theme-color" content="#0d0e11" media="(prefers-color-scheme: dark)" />
    <link rel="alternate" type="application/atom+xml" title="Bitview blog" href="/blog/feed.xml" />
    <meta property="og:type" content="${type}" />
    <meta property="og:site_name" content="Bitview" />
    <meta property="og:image" content="${image}" />
    <meta property="og:image:width" content="1200" />
    <meta property="og:image:height" content="630" />
    <meta property="og:image:type" content="image/jpeg" />
    <meta property="og:image:alt" content="${escape(alt)}" />
    <meta name="twitter:card" content="summary_large_image" />
${post ? `    <meta property="article:published_time" content="${post.published}" />
    <meta property="article:modified_time" content="${post.updated}" />
` : ""}    <link rel="icon" type="image/svg+xml" href="/assets/favicon/favicon.svg" />
    <link rel="preload" href="/assets/fonts/Literata.blog.woff2" as="font" type="font/woff2" crossorigin />
    <link rel="preload" href="/assets/fonts/Fraunces.blog.woff2" as="font" type="font/woff2" crossorigin />
    <link rel="stylesheet" href="/blog/style.css" />
    <style>
    </style>
    <!-- (Low: the scripts, whose chart comes first, go ahead of it.) -->
    <link rel="preload" href="/assets/fonts/Literata-Italic.blog.woff2" as="font" type="font/woff2" crossorigin fetchpriority="low" />
  </head>`;
};

const masthead = (/** @type {boolean} */ onIndex) => `<header><a href="/"><img src="/assets/logo/logo.svg" alt="" />Bitview</a><a class="blog" href="/blog/"${onIndex ? ' aria-current="page"' : ""}>Blog</a></header>`;

/**
 * A chart's figure, as blog.js draws it: its claim (when it has one), its plot, its label; its lead-chart note when it has one.
 * @param {Record<string, string>} attrs @param {string} claim @param {{ from?: boolean, note?: { from: string, day: string, text: string } | null }} [how]
 */
const figure = (attrs, claim, { from = true, note = null } = {}) => {
  const data = { series: attrs.series, ...(from && attrs.from && { from: attrs.from }), ...(attrs.series.split(" ").some((id) => byDay.has(id)) && { closed: "" }), format: attrs.format, ...(attrs.names && { names: attrs.names }), ...(note && { note: note.text, "note-from": note.from, "note-day": note.day }) };
  const label = escape(attrs.label ?? "");
  return `<figure class="chart" ${Object.entries(data).map(([key, value]) => `data-${key}="${escape(value ?? "")}"`).join(" ")}>${claim ? `<p class="claim">${claim}</p>` : ""}<div class="plot" role="img" aria-label="${label}"></div><figcaption>${label}</figcaption></figure>`;
};
/**
 * The foot of every page: Feed opens in place to the feed's address and a Copy button, its own script listening to it
 * (a page draws nothing else to load blog.js for).
 */
const footer = `<footer><details class="follow"><summary>Feed</summary><p>Paste this address into a feed reader:</p><p class="row"><code>${ORIGIN}/blog/feed.xml</code><button type="button">Copy</button></p></details><p><a href="/">Bitview</a>, open source: code MIT, data CC&nbsp;BY&nbsp;4.0</p></footer><script type="module" src="/blog/foot.js"></script>`;
/**
 * The lead's since line: its figure, named, on its day, as written (`written`, HTML), then the live words blog.js adds (span.now,
 * format.js's sinceNow). Its room is held by the line at its longest, the live words as they'd read had the value halved
 * (as many digits, a change as wide), digits as zeros (tabular, as wide as any), drawn unseen in the same place
 * (data-hold, style.css): nothing under it moves as the live words come, and no stand-in claim is in the page's text.
 * @param {Post} p @param {string} written
 */
const sinceLine = (p, written) => {
  const hold = plain(written + sinceNow(p.lead.format, p.lead.then, p.lead.then / 2).replace(/\d/g, "0"));
  return `<p class="since" data-id="${p.lead.id}" data-format="${p.lead.format}" data-then="${p.lead.then}" data-hold="${escape(hold)}"><span>${written}<span class="now"></span></span></p>`;
};
/**
 * A picture; its post's first opens the film it is a still of, once that is on X, unless its film is drawn right here in its place. One that opens its page is asked for at once, any other as one gets near it.
 * On the index a film is left to its post: its still stands for it.
 * @param {Post} p @param {ElementRead} b @param {boolean} [opens] @param {boolean} [plays]
 */
const picture = (p, b, opens = false, plays = true) => {
  const { width, height } = /** @type {{ width: number, height: number }} */ (sizes.get(b)), { src, alt } = b.attrs;
  const img = `<img src="/blog/${p.slug}/${src}" width="${width}" height="${height}" alt="${escape(alt)}" ${opens ? 'fetchpriority="high"' : 'loading="lazy"'} />`;
  if (b.attrs.film && plays) return `<figure class="picture film">${img}<button type="button" hidden></button></figure>`;
  if (b.attrs.touch && plays) return `<figure class="picture" data-touch="${b.attrs.touch}">${img}</figure>`;
  return `<figure class="picture">${p.x && b === p.blocks.find(({ tag }) => tag === "bitview-picture") ? `<a href="${onX(p.x)}" aria-label="Watch the film on X: ${escape(alt)}">${img}</a>` : img}</figure>`;
};
/** Home's apps by their pages, each with its name and question: the list home.mjs writes on the missing page. */
const NAMED = new Map(elements(readFileSync(join(REPO, "website", "404.html"), "utf8").split(/<!-- \/?pages -->/)[1], "a").list.map(({ attrs, inner }) => [attrs.href, children(inner).list.map((e) => plain(e.inner))]));
/**
 * Some of Home's apps: each its upright picture as Home's cards have it (by night another, where it has one), its name, its
 * question.
 * @param {string} names
 */
const wall = (names) => `<ul class="wall">${names.split(" ").map((app) => {
  if (!APPS.includes(app)) return problems.push(`the wall of apps: no app ${app} on Home`), "";
  const [name, asks] = NAMED.get(`/${app}/`) ?? [], [view = app] = POSTERS[app].views ?? [];
  const file = (/** @type {string} */ theme) => [`small/${view}-tall${theme}.webp`, `${view}-tall${theme}.svg`].map((f) => `/assets/home/posters/${f}`).find((f) => existsSync(join(REPO, "website", f)));
  const always = file(""), light = file("-light"), dark = file("-dark"), src = always ?? light ?? dark;
  if (!name || !asks || !src) return problems.push(`the wall of apps: ${app} has no ${src ? "name and question on website/404.html" : "upright picture"} (run bun scripts/home.mjs)`), "";
  return `<li><a href="/${app}/"><picture>${!always && light && dark ? `<source srcset="${dark}" media="(prefers-color-scheme: dark)" />` : ""}<img src="${src}" alt="" loading="lazy" /></picture><b>${escape(name)}</b> <span>${escape(asks)}</span></a></li>`;
}).join("")}</ul>`;
/** The way back, last before the footer: the index, the one list, at this post's row. @param {{ slug: string }} p */
const back = (p) => `<p class="back"><a href="/blog/#${p.slug}"><span aria-hidden="true">←</span> All posts</a></p>`;
/** What a page's script does: draws it (`draw`), or, where its share card is made, lays a post's card over it, `as` its own ("post") or the Blog's, and is done (nobody sees what's under it). @param {Post} p @param {"post" | "blog" | "pictured"} as @param {string} draw */
const drawnBy = (p, as, draw) => `const root = document.documentElement;
      if ("card" in root.dataset) {
        await (await import("/assets/home/share.js")).share("${as}", ${JSON.stringify(p.card ? { figure: p.card.figure, line: p.card.line, day: p.published, row: p.card.row } : { title: p.title, line: p.words, picture: `/blog/${p.slug}/${p.cover.attrs.src}` }).replaceAll("<", "\\u003c")});
        delete root.dataset.drawing;
      } else ${draw}`;
/** Draws a post, its film and the pictures that answer a finger beside the rest where it has them, none waiting for the other. @param {Post} p @param {string} draw */
const filmed = (p, draw) => {
  const has = (/** @type {string} */ name) => p.blocks.some((b) => b.attrs[name]), also = [
    has("film") && `import("/blog/film.js").then(({ film }) => film(document.querySelector(".film"), () => import("/blog/${p.slug}/film.js")));`,
    has("touch") && `import("/blog/touch.js").then(({ touch }) => document.querySelectorAll("[data-touch]").forEach((figure) => touch(figure, () => import("/blog/${p.slug}/pictures.js"))));`,
  ].filter(Boolean);
  return also.length ? `{
        ${[...also, draw].join("\n        ")}
      }` : draw;
};
/** What a post's card shows, for who can't see it. @param {Post} p */
const altOf = (p) => !p.card ? `${p.title}. ${p.words} Beside it: ${p.cover.attrs.alt}` : `${p.card.figure} ${p.card.line}. Beside it ${p.card.row.pencils.length} pencils, each as tall as that number on the day written on it, from ${p.card.row.days[0]} to ${p.card.row.days.at(-1)}, the red one as tall as this`;
/** A post's share card: its folder's, made by the share-card pipeline (home.mjs --pictures, bitviewd on demand). @param {Post} p */
const cardOf = (p) => `${ORIGIN}/assets/cards/blog/${p.slug}.jpg`;
// (A card no post names goes; other files there, a Finder's .DS_Store say, aren't cards.)
const cards = new Set(posts.map((p) => cardOf(p).slice(ORIGIN.length)));
for (const f of readdirSync(join(REPO, "website/assets/cards/blog")).filter((f) => f.endsWith(".jpg") && !cards.has(`/assets/cards/blog/${f}`))) {
  if (check) problems.push(`website/assets/cards/blog/${f}: no post's card: run bun scripts/blog.mjs`);
  else if (!only) (rmSync(join(REPO, "website/assets/cards/blog", f)), console.log(`website/assets/cards/blog/${f} deleted`));
}
const updateLine = (/** @type {{ date: string, html: string }} */ u, /** @type {number} */ i) => `<p class="update"${i ? "" : ' id="update"'}><time datetime="${u.date}">Updated ${monthDay(u.date)}</time>: ${u.html}</p>`;
/**
 * A post's lead, the one shape it opens on, on its page and on the index alike, in the order it's read: its title, its
 * since line (its figure, the value its lead chart claims on its day, as written, a number tied to its chart, named and
 * said against what it is now), `after`, its short version, its lead chart, `meta`. One that opens on a picture has no since line, and its picture opens its first
 * part (on the index, `meta` is it).
 * @param {Post} p @param {string} title its heading, as HTML @param {string} [after] @param {string} [meta]
 */
const leadOf = (p, title, after = "", meta = "") => {
  if (!p.lead) return `${title}${after}<p class="summary">${p.summary}</p>${meta}`;
  const number = `<data value-of="${p.lead.id}@${p.published}" format="${p.lead.format}">${escape(p.lead.thenText)}</data>`, day = monthDay(p.published).replace(" ", "\u00a0");
  return `${title}${sinceLine(p, `${escape(p.lead.name)}: ${number} at the close of ${day}`)}${after}<p class="summary">${p.summary}</p>${figure(p.lead, "", { note: p.lead.note })}${meta}`;
};

for (const p of posts) {
  const path = `website/blog/${p.slug}/index.html`, url = `${ORIGIN}/blog/${p.slug}/`;
  // (Its lead, then its byline. Then its parts: the lead's words, then one per <h2>; in each its heading, its chart, then
  // its words.)
  /** @type {{ picture: string, heading: string, chart: string, words: string[], wall: string }[]} */
  const parts = [], part = (/** @type {{ picture?: string, heading?: string }} */ { picture = "", heading = "" }) => parts.push({ picture, heading, chart: "", words: [], wall: "" });
  for (const [i, b] of p.blocks.entries()) {
    if (b.tag === "bitview-picture") part({ picture: picture(p, b, !i) });
    else if (!i) part({});
    else if (b.tag === "h2") p.blocks[i - 1].tag === "bitview-picture" ? (/** @type {any} */ (parts.at(-1)).heading = b.whole) : part({ heading: b.whole });
    else if (b.tag === "bitview-apps") /** @type {any} */ (parts.at(-1)).wall = wall(b.attrs.names);
    else if (b.tag === "bitview-chart") /** @type {any} */ (parts.at(-1)).chart = figure(b.attrs, b.inner);
    else parts.at(-1)?.words.push(b.whole);
  }
  parts.at(-1)?.words.push(...p.updates.map(updateLine));
  const meta = [`<time datetime="${p.published}">${dated(p.published)}</time>`, `${p.minutes} min`, ...(p.x ? [`<a href="${onX(p.x)}">On X</a>`] : []), ...(p.updates.length ? [`<a class="to-update" href="#update">Updated ${monthDay(p.updated)}</a>`] : [])].join(" · ");
  put(path, `<!doctype html>
<html lang="en" data-drawing data-modules-first>
  ${head({ title: p.title, description: p.short, url, type: "article", image: cardOf(p), alt: altOf(p), post: p })}
  <body>
    <div class="page">
      ${masthead(false)}
      <main>
        <article id="post">
          <section class="part lead">${leadOf(p, `<h1>${escape(p.title)}</h1>`, "", `<p class="meta">${meta}</p>`)}</section>
${parts.map((part) => `          <section class="part${part.picture && " pictured"}">${part.picture}${part.heading}${part.chart}<div class="words">${part.words.join("")}</div>${part.wall}</section>\n`).join("")}        </article>
${p.lead ? `        <p class="ids">${p.blocks.filter((b) => b.tag === "bitview-chart").length > 1 ? "The charts are live. Tap or click an underlined number to see it on its chart." : "The chart is live. Tap or click an underlined number to see it there."}</p>
` : ""}        ${back(p)}
      </main>
      ${footer}
    </div>
    <!-- word --><!-- /word -->
    <script type="module">
      ${p.lead ? `import { article } from "/blog/blog.js";
      ${drawnBy(p, "post", filmed(p, "await article();"))}` : `import { pictures } from "/blog/pictures.js";
      ${drawnBy(p, "pictured", filmed(p, "await pictures();"))}`}
    </script>${!p.lead && p.blocks.some((b) => b.tag === "bitview-chart") ? `
    <template id="charts" data-modules="/blog/blog.js"><!-- later --><!-- /later --></template>` : ""}${listed(p) ? `
    <noscript><!-- page-info-body --><!-- /page-info-body --></noscript>` : ""}
  </body>
</html>
`);

  if (!p.lead) continue;
  // (The X panel: the post as written on its day, from the chain's start, ending there at the written values.)
  put(`website/blog/${p.slug}/panel.html`, `<!doctype html>
<html lang="en" data-drawing>
  <head>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=480" />
    <meta name="robots" content="noindex" />
    <title>Panel: ${escape(p.title)} · Bitview</title>
    <link rel="preload" href="/assets/fonts/Literata.blog.woff2" as="font" type="font/woff2" crossorigin />
    <link rel="preload" href="/assets/fonts/Fraunces.blog.woff2" as="font" type="font/woff2" crossorigin />
    <link rel="stylesheet" href="/blog/style.css" />
  </head>
  <body>
    <div class="x" data-date="${p.published}">${figure(p.lead, p.lead.claim, { from: false, note: p.lead.note }).replace("</figure>", `<p class="foot"><span>${dated(p.published)}</span><span class="brand"><img src="/assets/logo/logo.svg" alt="" />bitview.space</span></p></figure>`)}</div>
    <script type="module">
      import { panel } from "/blog/blog.js";
      await panel();
    </script>
  </body>
</html>
`);
}

// ── The index: every post newest first, each by its lead, on one rule ──

/** A post's entry: its date on the rule, then its lead, its title the link, its latest update under it. @param {Post} p */
const entry = (p) => `<li id="${p.slug}" class="lead"><p class="meta"><time datetime="${p.published}">${monthDay(p.published)}</time></p>${leadOf(p, `<h2><a class="t" href="/blog/${p.slug}/">${escape(p.title)}</a></h2>`, p.updates.slice(0, 1).map(updateLine).join("").replace(' id="update"', ""), p.cover ? picture(p, p.cover, p === posts[0], false) : "")}</li>`;
/** A month's divider, before its first entry: "December 2026". @param {string} month YYYY-MM */
const monthEntry = (month) => `<li class="month"><time datetime="${month}">${monthYear(month, true)}</time></li>`;
/** The index's entries in order, a month's divider wherever the month changes. */
const stream = posts.flatMap((p, i) => {
  const month = p.published.slice(0, 7);
  return month === posts[i - 1]?.published.slice(0, 7) ? [entry(p)] : [monthEntry(month), entry(p)];
});

const indexPath = "website/blog/index.html";
put(indexPath, `<!doctype html>
<html lang="en" data-drawing data-modules-first data-no-sections>
  ${head({ title: "Blog", description: ABOUT, url: `${ORIGIN}/blog/`, type: "website", image: `${ORIGIN}/assets/cards/blog.jpg`, alt: `Blog: ${altOf(charted)}` })}
  <body>
    <div class="page index">
      ${masthead(true)}
      <main>
        <h1>What the chain did, and what it did since</h1>
        <ul class="stream">
${stream.map((li) => `          ${li}\n`).join("")}        </ul>
      </main>
      ${footer}
    </div>
    <!-- word --><!-- /word -->
    <script type="module">
      import { index } from "/blog/blog.js";
      ${drawnBy(charted, "blog", "await index();")}
    </script>
  </body>
</html>
`);

// ── The feed (Atom): every post, its summary the post's, updated by its latest update ──

const stamp = (/** @type {string} */ date) => `${date}T00:00:00Z`;
const latest = posts.map((p) => p.updated).sort().at(-1) ?? "1970-01-01";
put("website/blog/feed.xml", `<?xml version="1.0" encoding="utf-8"?>
<feed xmlns="http://www.w3.org/2005/Atom">
<title>Bitview blog</title>
<subtitle>${escape(ABOUT)}</subtitle>
<id>${ORIGIN}/blog/</id>
<link rel="alternate" type="text/html" href="${ORIGIN}/blog/" />
<link rel="self" type="application/atom+xml" href="${ORIGIN}/blog/feed.xml" />
<updated>${stamp(latest)}</updated>
<author><name>Bitview</name></author>
${posts.map((p) => `<entry>
<title>${escape(p.title)}</title>
<id>${ORIGIN}/blog/${p.slug}/</id>
<link rel="alternate" type="text/html" href="${ORIGIN}/blog/${p.slug}/" />
<published>${stamp(p.published)}</published>
<updated>${stamp(p.updated)}</updated>
<summary>${escape(p.short)}${p.updates.map((u) => ` Updated ${u.date}: ${escape(u.note)}`).join("")}</summary>
</entry>
`).join("")}</feed>
`);

// ── The sitemap: the index (changed with its newest update) and every post, each at its latest update ──

put("website/blog/sitemap.xml", `<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
<url><loc>${ORIGIN}/blog/</loc><lastmod>${latest}</lastmod></url>
${posts.map((p) => `<url><loc>${ORIGIN}/blog/${p.slug}/</loc><lastmod>${p.updated}</lastmod></url>\n`).join("")}</urlset>
`);

// (Each post's share card is made by the share-card pipeline, not here; said while one is missing.)
for (const p of posts) if (!existsSync(join(REPO, "website", cardOf(p).slice(ORIGIN.length)))) console.log(`${p.slug}: no share card yet at ${cardOf(p).slice(ORIGIN.length)} (its og:image)`);

stopOnProblems();
console.log(only ? `${only}: its numbers and its page${wide ? ", the blog's index, feed and sitemap," : ""} as ${SERVER} reads them` : `${posts.length} posts, every number as the server reads it`);
