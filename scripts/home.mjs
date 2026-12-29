// Home and what hangs on the list of apps. Home is written here (website/index.html: its <style id="rows">, its <main> and the
// lists at its end), whole before any script: the rows and the posters from home-rows.mjs, their sizes, colours and small copies
// from home-pictures.mjs (it also draws the numbers of the ten opened most, home-top.json, behind what stands in front in their
// pictures), the top from home-big.mjs, each name from its app's own page, each line from lines.js with the
// figures the server gives, read as a visitor's browser reads them (kept in home-figures.json, which --check writes the page
// with), and the foot from foot.js. Checked: every page in the repository on it, every picture, title and film it asks for there
// and none beside them; every Studio address any page links to (Studio's facts), every series of the server's in the Catalog and none that has gone, the pool logos' list
// every page draws from (assets/pools/logos.js) against that folder's files; who sponsors Bitview
// (assets/sponsors/list.js) and who uses it (assets/used-by/list.js) against their logos, and written where they're
// shown (docs/README.md, /api's lines, /support's for its sponsors, and /sponsors' wall for its users); what others say of
// it (assets/quotes/list.js), written into /sponsors. With --pictures, every page's
// share card (assets/cards/NAME.jpg, as website/assets/cards.json makes it; Home's own is drawn, as its
// posters are, and checked here); Bitview's icon (the touch icons at /apple-touch-icon.png and its
// -precomposed twin, the installed app's, and the MCP server's) and the favicon at /favicon.ico. Each
// page's head checked as a link to it previews and a search engine reads it, the sitemap (sitemap.xml) written from
// Home's lists, every preloaded file there, every module a page's scripts import preloaded in its head (none twice), fallback fonts kept inline in every page that uses them and the craft rules (balanced headings, pretty text, equal-width digits, a place kept while it builds) in every page, the motion curves in every page that moves on one, the reader's place put right once built in every page that builds after it loads, the stars on GitHub written into every page that counts them, and /about/'s rows of how Bitview grew written from the changelog, as is /self-host/'s and the READMEs' install command, and Terms' and Privacy's numbers, contents and what changed (legal.mjs says how to change a clause). Run it after changing an app, and
// before a release:
//
//   bun scripts/home.mjs [server]              writes Home with the server's figures, Bottoms' stored ranking and Exposed's Who'd be first room (by the server's data), then checks
//   bun scripts/home.mjs --check [server]      fails if Home isn't what it'd be now, the stored ranking reads other
//                                                than the code makes it of that server's data to its day, the room can't
//                                                be made (its markers or its words), or a check fails
//   bun scripts/home.mjs --pictures [server]   also makes the share cards again (a Chromium: CHROMIUM=path, if not found), shot from this checkout's pages with bitview.space's data (server serves only the figures' check); an API answer that fails, fails the run
//   ... --pictures --data URL                    shot with that server's data instead (a page reading what bitview.space doesn't serve yet)
//   bun scripts/home.mjs --icons [server]      also makes Bitview's icon and the favicon again, the cards left
//   ... --pictures --only ID                     that page's card alone, and its pictures on Home where its own code draws them (scripts/pictures/)
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, posix, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { gunzipSync, gzipSync } from "node:zlib";
import { dated, monthYear } from "../modules/bitview-charts/dates.js";
import RECIPE from "../website/assets/cards.json" with { type: "json" };
import { told as bottomsTold, weekOf } from "../website/bottoms/study.js";
import { told as midlinesTold, described } from "../website/midlines/study.js";
import { feesSince } from "../website/oops/fees.js";
import { BLOCK_NAMES, FALLBACKS, REMAKE, launchOf, movedOf, pageAddress, pageFaces, sectionsOf, tags, withBlocks, withoutFallbacks } from "./page-blocks.mjs";
import { everyApp } from "./home-index.mjs";
import { postersIn } from "./home-pictures.mjs";
import { BIG, PLACES, big, both, chosen, logo } from "./home-big.mjs";
import { correction, generate } from "../modules/lean-qr/2.7.3/index.mjs";
import { ADDRESS } from "../website/assets/donate.js";
import { APPS, POSTERS, SUN, drawnOnce, proportions, rows } from "./home-rows.mjs";
import { ROOM_PAGE, withPapers, withRoom } from "./exposed-room.mjs";
import { LEGAL, withLegal } from "./legal.mjs";

const REPO = join(dirname(fileURLToPath(import.meta.url)), "..");
const SITE = join(REPO, "website");
const PROD = "https://bitview.space";
const OPTIONS = ["--check", "--icons", "--pictures", "--only", "--data", "--help"];
const args = process.argv.slice(2), flag = (/** @type {string} */ name) => args.includes(name);
// (Before anything is read or written: `--help` once ran the generator over a shared checkout, 25 December 2026.)
if (flag("--help")) {
  console.log(readFileSync(fileURLToPath(import.meta.url), "utf8").split("\n").filter((line) => line.startsWith("//   ")).map((line) => line.slice(5)).join("\n"));
  process.exit();
}
const unknown = args.find((arg) => arg.startsWith("-") && !OPTIONS.includes(arg));
if (unknown) throw new Error(`${unknown}: not an option (${OPTIONS.join(", ")})`);
const check = flag("--check"), icons = flag("--icons"), pictures = flag("--pictures") && !icons;
const PAGE = join(SITE, "index.html"), HOME = join(SITE, "assets", "home"), FIGURES = join(REPO, "scripts", "home-figures.json");
const onlyAt = args.indexOf("--only"), ONLY = onlyAt >= 0 ? args[onlyAt + 1] : null;
const dataAt = args.indexOf("--data"), DATA = dataAt >= 0 ? args[dataAt + 1] : PROD;
if (!/^https?:\/\//.test(DATA ?? "")) throw new Error(`--data ${DATA ?? ""}: not a server's address`);
const SERVER = args.find((arg, i) => !arg.startsWith("--") && !["--only", "--data"].includes(args[i - 1])) ?? "http://127.0.0.1:3110";

/** Pages that had another name first. (The first Explorer browsed the series, as Catalog does; the one of the blocks took its address later.) @type {Record<string, string>} */
const WAS = { pendulum: "compass", soon: "any-second-now", stack: "dca", catalog: "explorer", globe: "planet" };
/** What git says in the repository. @param {string[]} args */
const git = (...args) => { const { exitCode, stdout, stderr } = Bun.spawnSync(["git", ...args], { cwd: REPO }); if (exitCode !== 0) throw new Error(`git ${args[0]}: ${stderr}`); return String(stdout).trim(); };

let html = readFileSync(PAGE, "utf8");
/** The apps whose pictures on Home their page's own code draws, each with what it needs to know of them (scripts/pictures/APP.js): made with --pictures, as the cards are, so that they show what the page does. (Soon's rays: one square for every place, the sun as large as it.) */
const OWN = { soon: { sun: SUN, over: [["rays", { width: 1200, height: 1200, sun: [0.5, 0.5, 0.5, SUN.tall[3]], rays: 60 }, [1]]] } };
/** How long a shot waits for its page to say drawn, and for one that threw to say it anyway (from its load). */
const DRAW_LIMIT = 60_000, DRAW_GRACE = 5_000;

/** What's wrong, all of it, said at the end. @type {string[]} */
const problems = [];
/** Whether a path is in the website folder (not in a sibling that starts with its name). */
const inSite = (/** @type {string} */ at) => at === SITE || at.startsWith(SITE + "/");

// ── Home, written from its lists ──

const named = /** @type {Record<string, string>} */ ({ amp: "&", lt: "<", gt: ">", quot: '"', apos: "'", nbsp: " ", copy: "©", hellip: "…", mdash: "—", ndash: "–", rsquo: "’", lsquo: "‘", rdquo: "”", ldquo: "“" });
/** Text as a reader sees it: its entities, named or numbered, as characters; its spaces one. An entity it doesn't know, said. */
const plain = (/** @type {string} */ text, /** @type {string} */ where) =>
  text.replace(/&(#x[0-9a-f]+|#\d+|[a-z]+);/gi, (whole, name) => {
    if (name[0] === "#") return String.fromCodePoint(name[1] === "x" || name[1] === "X" ? parseInt(name.slice(2), 16) : Number(name.slice(1)));
    if (name in named) return named[name];
    problems.push(`${where}: an entity this script doesn't know, ${whole} (add it to named)`);
    return whole;
  }).replace(/\s+/g, " ").trim();
/** Text for HTML, an attribute's too. */
const escape = (/** @type {string} */ text) => text.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/"/g, "&quot;");
// (Home's modules import as the browser does, from the site's root.)
Bun.plugin({ name: "site", setup(build) { build.onResolve({ filter: /^\// }, ({ path }) => (path.startsWith(REPO) || !existsSync(join(SITE, path)) ? undefined : { path: join(SITE, path) })); } });
const { called, pins } = /** @type {typeof import("../website/assets/home/page.js")} */ (await import(join(HOME, "page.js")));
const { GROUPS, foot } = /** @type {typeof import("../website/assets/home/foot.js")} */ (await import(join(HOME, "foot.js")));
const { LINES, figures, sentence } = /** @type {typeof import("../website/assets/home/lines.js")} */ (await import(join(HOME, "lines.js")));
/** The name in a page's title: what stands before " · Bitview", and before the colon, where the title goes on to say what the page answers ("Soon: when is the next Bitcoin block? · Bitview"). */
const nameIn = (/** @type {string} */ title) => title.replace(/(?:: .*)? · Bitview$/, "");
/** An app's name, as its page's title has it; Studio's, whose title is of all its places, as its launch tag does. (The Satoshi Trail stands on Home as Trail.) */
const nameOf = (/** @type {string} */ app) => {
  const text = readFileSync(join(SITE, app, "index.html"), "utf8"), title = plain(/<title>([^<]*)<\/title>/i.exec(text)?.[1] ?? "", app);
  return title.endsWith(" · Bitview") ? nameIn(title) : plain(launchOf(text)?.tag["data-app"] ?? "", app);
};
const NAMES = Object.fromEntries(APPS.map((app) => [app, nameOf(app)])), onHome = (/** @type {string} */ app) => NAMES[app].replace("The Satoshi ", "");
const asks = (/** @type {string} */ app) => LINES[app].asks, apps = APPS.map((app) => `/${app}/`);

// ── The figures its sentences say, read from the server as a visitor's browser reads them. The page is written with them and keeps them in home-figures.json, so a check later doesn't ask for the same minute ──

/** @type {Record<string, any[] | null>} */
const said = existsSync(FIGURES) ? JSON.parse(readFileSync(FIGURES, "utf8")) : {};
{
  const real = globalThis.fetch;
  globalThis.fetch = Object.assign((/** @type {any} */ url, /** @type {any} */ init) => {
    if (typeof url !== "string" || !url.startsWith("/")) return real(url, init);
    const file = join(SITE, url);
    return existsSync(file) ? Promise.resolve(new Response(Bun.file(file))) : real(SERVER + url, init);
  }, real);
  await Promise.all(Object.keys(LINES).filter((line) => LINES[line].read).map(async (line) => {
    try { const now = (await figures(line)) ?? null; if (!check || !(line in said)) said[line] = now; }
    catch (error) { problems.push(`Home's line, ${line} (${SERVER}): ${/** @type {Error} */ (error).message}`); }
  }));
  globalThis.fetch = real;
  const now = `{\n${Object.keys(LINES).filter((line) => line in said).map((line) => `${JSON.stringify(line)}: ${JSON.stringify(said[line])}`).join(",\n")}\n}\n`;
  if (!check && (!existsSync(FIGURES) || readFileSync(FIGURES, "utf8") !== now)) writeFileSync(FIGURES, now), console.log("scripts/home-figures.json written");
}
// (Before Home is laid out by them.)
{
  const drawn = Object.keys(OWN).filter((app) => pictures && (!ONLY || app === ONLY));
  if (drawn.length) await browse(new Map(drawn.flatMap((app) => /** @type {[string, string][]} */ ([[`/_pictures/${app}.js`, readFileSync(join(REPO, "scripts", "pictures", `${app}.js`), "utf8")], [`/_pictures/${app}.html`, `<!doctype html><script type="module">import drawing from "./${app}.js"; window.drawing = drawing;</script>`]]))), async (port, origin) => { for (const app of drawn) await makeOwn(port, origin, app); });
}
/** The apps opened most on bitview.space, most first, as counted for the latest numbered release: written anew with the next one, never by the page. @type {string[]} */
const ten = JSON.parse(readFileSync(join(REPO, "scripts", "home-top.json"), "utf8"));
{
  const missing = BIG.filter((app) => !APPS.includes(app)).map((app) => `home-rows.mjs: no ${app}, which home-big.mjs has in the big place`);
  missing.push(...BIG.filter((app) => ten.includes(app)).map((app) => `home-big.mjs: ${app} opens Home and is among the ten right under it (home-top.json)`));
  missing.push(...ten.filter((app) => !APPS.includes(app)).map((app) => `scripts/home-top.json: no app ${app}`));
  for (const app of APPS) {
    if (!LINES[app]) missing.push(`lines.js: no line for ${app}`);
    else if (!asks(app).endsWith("?")) missing.push(`lines.js: ${app}'s question ("asks") is no question: "${asks(app)}"`);
    if (LINES[app]?.read && !(app in said)) missing.push(`lines.js: ${app}'s figures were never read: is ${SERVER} up?`);
    if (!POSTERS[app].made) missing.push(`home-rows.mjs: ${app} doesn't say where its picture comes from (POSTERS, \`made: "page"\`, or why it was made apart)`);
    if (!existsSync(join(HOME, "titles", `${app}.svg`))) missing.push(`titles/${app}.svg: no such file`);
  }
  // When each came, held against the history: within a day of its page's first commit, whatever it was called then. A new look doesn't make an app new.
  if (git("rev-parse", "--is-shallow-repository") === "true") problems.push("home-rows.mjs, `came`: unchecked, this checkout has no history (git fetch --unshallow)");
  else {
    const first = /** @type {Record<string, number>} */ ({}), last = /** @type {Record<string, number>} */ ({}), DAY = 864e5; let at = 0;
    // (Newest first. A page that only moved didn't come: the site stood in showcases/ before.)
    for (const line of git("log", "-M", "--diff-filter=A", "--format=@%ct", "--name-only", "--", "website/*/index.html", "showcases/*/index.html").split("\n")) if (line[0] === "@") at = Number(line.slice(1)) * 1000; else if (line) { const name = line.split("/")[1]; first[name] = at; last[name] ??= at; }
    for (const app of APPS) {
      const { came } = POSTERS[app], when = Date.parse(came), was = Object.values(WAS).includes(app) ? last[app] : first[WAS[app] ?? app]; // (an address another app had first: since it came back)
      if (!/^\d{4}-\d\d-\d\dT\d\d:\d\dZ$/.test(came ?? "") || Number.isNaN(when)) missing.push(`home-rows.mjs: ${app} has no day it came (POSTERS, \`came: "2026-12-27T13:24Z"\`)`);
      else if (Math.abs(when - (was ?? Date.now())) > DAY) missing.push(`home-rows.mjs: ${app} came ${came}, but its page's first commit is of ${new Date(was ?? Date.now()).toISOString().slice(0, 16)}Z (had it another name? add that to WAS in home.mjs)`);
    }
  }
  if (missing.length) throw new Error(`Home can't be written:\n  - ${missing.join("\n  - ")}`);
  const posters = await postersIn(HOME, check, (what) => void problems.push(what)), title = (/** @type {string} */ app) => readFileSync(join(HOME, "titles", `${app}.svg`), "utf8").trim();
  /** (An answer it has no picture for yet leaves the first one standing.) */
  const view = (/** @type {string} */ app) => { const { views } = POSTERS[app], name = views && said[app] ? called(app, said[app]) : app; return !views || views.includes(name) ? name : views[0]; };
  // How wide a text stands at 1 px, from its letters' widths (fallback-fonts.py measures them).
  const faces = ["text", "strong"].map((face) => { const { of, thousandths } = FALLBACKS.fonts[`assets/home/fonts/${face}.woff2`].advances, wide = thousandths.split(" ").map(Number); return new Map([...of].map((letter, i) => [letter, wide[i] / 1000])); });
  const wide = (/** @type {string} */ text, /** @type {boolean} */ strong) => { const face = faces[Number(strong)]; return [...text].reduce((sum, letter) => sum + (face.get(letter) ?? face.get("n") ?? 0), 0); };
  // (Soon's name on its card is another drawing than the one on top.)
  const begins = readFileSync(join(REPO, "scripts", "home-begins.js"), "utf8"), above = BIG.filter((app) => app !== "soon");
  const { css, html: all } = rows({ ten, above, begins, pins: pins(said.miners), named: onHome, view, title, wide, posters, said: (line) => sentence(line, said[line]), written: (line) => sentence(line, LINES[line].today ? null : said[line]), figures: (line) => said[line], wrong: (what) => void problems.push(what) });
  await posters.keep();
  const top = big(posters, Object.fromEntries(BIG.map((app) => [app, { name: onHome(app), title: above.includes(app) ? drawnOnce(title(app), app) : title(app), its: proportions(title(app)), said: sentence(app, said[app], true) }])));
  // (The picture a page begins with where its card grows into it, as the page has it, for grow.js to ask for ahead. One that draws it itself has none.)
  const begin = APPS.filter((app) => POSTERS[app].lies && !(app in OWN)).map((app) => `<template id="begins-${app}">${/<picture>[\s\S]*?<\/picture>/.exec(readFileSync(join(SITE, app, "index.html"), "utf8"))?.[0] ?? (problems.push(`/${app}/ begins with no <picture>, and its card grows into one (lies in home-rows.mjs)`), "")}</template>`).join("");
  const parts = /** @type {[RegExp, string][]} */ ([[/<template id="first">[\s\S]*?<\/script>(\s*<noscript><style>[^<]*<\/style><\/noscript>)?/, chosen(posters, readFileSync(join(REPO, "scripts", "home-day.js"), "utf8"))], [/<style id="rows">[\s\S]*?<\/style>/, `<style id="rows">${css}</style>`], [/<header class="top">[\s\S]*?<\/header>/, `<header class="top">${logo("a")}</header>`], [/<main>[\s\S]*<\/main>/, `<main>\n${top}\n${all}\n${everyApp(APPS, onHome)}${begin}</main>`], [/<nav class="ends"[\s\S]*?<\/nav>/, foot()]]);
  let now = html;
  for (const [place, text] of parts) {
    if (!place.test(now)) throw new Error(`No ${place} in ${PAGE}: is it Home?`);
    now = now.replace(place, () => text);
  }
  if (now !== html) {
    if (check) problems.push("index.html isn't what Home's lists say now: run bun scripts/home.mjs");
    else (writeFileSync(PAGE, now), (html = now), console.log(`index.html written: ${APPS.length} apps`));
  }
  // Every file Home asks for is there: those the page, its style and the share cards' name, those a card puts in their place on another answer, and those a script names by itself. And nothing beside them that no visitor is ever sent.
  const names = (/** @type {string} */ text) => [...text.matchAll(/\/assets\/home\/((?:posters|films)\/[\w./-]+\.\w+)/g)].map(([, file]) => file), looks = (/** @type {string} */ app) => (both(app) ? ["-light", "-dark"] : [""]);
  const cards = [...html.matchAll(/<a class="p [\s\S]*?<\/a>/g)].flatMap(([card]) => { const [, was, all] = /data-view="([^"]+)" data-views="([^"]+)"/.exec(card) ?? [, "", ""]; return names(card).flatMap((file) => [file, ...all.split(" ").filter(Boolean).map((name) => file.replace(`/${was}-`, `/${name}-`))]); });
  const asked = new Set([...names(html), ...["home.css", "share.css"].flatMap((file) => names(readFileSync(join(HOME, file), "utf8"))), ...cards, ...APPS.map((app) => `titles/${app}.svg`), "titles/soon-card.svg",
    ...BIG.filter((app) => PLACES[app].film).flatMap((app) => ["tall", "wide"].flatMap((shape) => looks(app).map((look) => `films/${app}-${shape}${look}.bin`))),
    // (What living.js lays on them.)
    "posters/studio-broad-lamps.webp", ...["end", "side", "under", "sky"].map((part) => `posters/miners-broad-${part}.webp`), ...["never-tall", "miners-broad"].map((name) => `films/${name}.bin`), ...["day", "night"].map((look) => `../../hourglass/today-${look}.bin`)]);
  for (const file of asked) if (!existsSync(join(HOME, file))) problems.push(`Home asks for assets/home/${file}: no such file`);
  for (const folder of ["posters", "posters/small", "posters/ten", "titles", "films"]) for (const file of readdirSync(join(HOME, folder))) if (!["small", "ten"].includes(file) && !asked.has(`${folder}/${file}`)) problems.push(`assets/home/${folder}/${file}: no screen asks for it`);
}

// ── The sitemap: every public page (Home, its apps and every page of ours its end links to), and the pool pages
// Miners keeps a profile for (miners/pools.json: its keys); Studio's places in
// its own, made by the server from studio/studio-facts.json.gz ──

const ORIGIN = "https://bitview.space";
const SITEMAP = join(SITE, "sitemap.xml");
const poolPages = Object.keys(JSON.parse(readFileSync(join(SITE, "miners", "pools.json"), "utf8"))).filter((slug) => slug !== "unknown").map((slug) => `/miners/${slug}/`);
// (Or unlisted, in UNLISTED: served at its address, with its icon, but off Home and the sitemap, until it's ready to be listed.)
const footer = GROUPS.flatMap(([, links]) => links.map(([address]) => address));
const footerPages = footer.filter((href) => /^\/[\w-]+\/$/.test(href));
// (And /mcp, a page the server renders, with no folder here.)
const sitemapPages = [...new Set(["/", ...apps, ...footerPages]), "/mcp", ...poolPages];
const sitemapXml = `<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n${sitemapPages.map((href) => `<url><loc>${ORIGIN}${href}</loc></url>\n`).join("")}</urlset>\n`;
if ((existsSync(SITEMAP) ? readFileSync(SITEMAP, "utf8") : "") !== sitemapXml) {
  if (check) problems.push("sitemap.xml isn't the public pages and Miners' pool pages now: run bun scripts/home.mjs");
  else (writeFileSync(SITEMAP, sitemapXml), console.log(`sitemap.xml written: ${sitemapPages.length} pages`));
}

// ── Exposed's Sources: each paper's line from its row in papers.js (exposed-room.mjs) ──

{
  const was = readFileSync(ROOM_PAGE, "utf8"), now = await withPapers(was);
  if (now !== was) {
    if (check) problems.push("exposed/index.html: the papers' Sources aren't what papers.js's rows say: run bun scripts/home.mjs");
    else (writeFileSync(ROOM_PAGE, now), console.log("exposed/index.html: the papers' Sources written"));
  }
}

// ── Terms' and Privacy's numbers, contents and what changed since the published page, from their clauses (legal.mjs) ──

for (const name of LEGAL) {
  const path = `website/${name}/index.html`, file = join(REPO, path), was = readFileSync(file, "utf8");
  const published = Bun.spawnSync(["git", "show", `origin/prod:${path}`], { cwd: REPO });
  if (published.exitCode !== 0) { problems.push(`${path}: its published page can't be read, so what changed since isn't known: ${published.stderr.toString().trim()}`); continue; }
  const { page: now, problems: stopped } = withLegal(name, was, published.stdout.toString());
  problems.push(...stopped.map((what) => `${path}: ${what}`));
  if (now === was) continue;
  if (check) problems.push(`${path}: its numbers, contents or what changed aren't its clauses' now: run bun scripts/home.mjs`);
  else (writeFileSync(file, now), console.log(`${path}: numbers, contents and what changed written`));
}

// ── Miners' page info (miners/page-info.json.gz): bitviewd writes each address's own head and words into the page it
// serves there, so a search for a pool lands on its page, a link to it previews as that pool, and a reader without
// JavaScript reads what it is. Miners' own from its page's head; one for every pool the server knows (pools-v2.json, each
// id's slug in pool_slug.rs, skipping the ids it reserves), since an address the file doesn't list answers 404, as
// /miners/unknown/ does: blocks no pool is known for, which the page never links to ──

const minersHead = readFileSync(join(SITE, "miners", "index.html"), "utf8").match(/<!-- page-info-head -->([\s\S]*?)<!-- \/page-info-head -->/)?.[1];
if (!minersHead) throw new Error("miners/index.html: no page-info-head slot");
const minersTitle = plain(/<title>([^<]*)<\/title>/.exec(minersHead)?.[1] ?? "", "miners/index.html");
const minersDescription = plain(tags(minersHead, "meta").find((tag) => tag.name === "description")?.content ?? "", "miners/index.html");
const slugAt = [...readFileSync(join(REPO, "crates", "bitview_primitives", "src", "pool_slug.rs"), "utf8").matchAll(/^ *(#\[serde\(skip\)\] )?(?:#\[default\] )?\w+ => "([a-z0-9]+)",$/gm)].map(([, skipped, slug]) => (skipped ? null : slug));
if (slugAt.length !== 256) throw new Error(`pool_slug.rs: ${slugAt.length} slugs read, not one per u8`);
const pools = /** @type {{ id: number, name: string }[]} */ (JSON.parse(readFileSync(join(REPO, "crates", "bitview_primitives", "pools-v2.json"), "utf8")))
  .flatMap(({ id, name }) => (slugAt[id] ? [{ slug: slugAt[id], name }] : []));
const poolName = new Map(pools.map((pool) => [pool.slug, pool.name]));
for (const href of poolPages) if (!poolName.has(href.split("/")[2])) problems.push(`miners/pools.json: ${href} is no pool pools-v2.json names`);
/** A page info's entry: the address `href` under the page at `base`, with its words (and its card, if not the page's on demand).
 * @param {string} base @param {string} href @param {string} title @param {string} description @param {string} markdown @param {string} [image] */
const pageInfoEntry = (base, href, title, description, markdown, image) => {
  const url = `${ORIGIN}${base}${href.slice(1)}`;
  const json_ld = { "@context": "https://schema.org", "@type": "WebPage", name: title, url, description, ...(image && { image }), isPartOf: { "@type": "WebSite", name: "Bitview", url: ORIGIN } };
  return [href, { title, description, canonical: url, json_ld, markdown }];
};
const minersPage = pageInfoEntry.bind(null, "/miners/");
const minersInfo = JSON.stringify(Object.fromEntries([
  minersPage("/", minersTitle, minersDescription, `# ${minersTitle.replace(/ · Bitview$/, "")}\n\n${minersDescription}\n\nPools: ${poolPages.map((href) => `[${poolName.get(href.split("/")[2])}](${ORIGIN}${href})`).join(", ")}.\n`),
  // (True of every miner listed: a pool or a lone miner, mining today or long gone.)
  ...pools.map(({ slug, name }) => {
    const description = `${name} on Bitcoin's chain: the blocks it found and its share of them, the templates they were built on, and what it was paid.`;
    return minersPage(`/${slug}/`, `${name} · Miners · Bitview`, description, `# ${name}\n\n${description}\n\n[Every miner](${ORIGIN}/miners/)\n`);
  }),
]));
const MINERS_INFO = join(SITE, "miners", "page-info.json.gz");
if (!existsSync(MINERS_INFO) || gunzipSync(readFileSync(MINERS_INFO)).toString("utf8") !== minersInfo) {
  if (check) problems.push("miners/page-info.json.gz isn't Miners' head and pools now: run bun scripts/home.mjs");
  else (writeFileSync(MINERS_INFO, gzipSync(minersInfo, { level: 9 })), console.log(`miners/page-info.json.gz written: ${pools.length} pools`));
}

// ── The ranking pages' stored rankings (bottoms/ranking.json, midlines/ranking.json): shown at once while the page
// ranks today's data, and where its reads start. Each page's worker run here on SERVER's data to its last complete day,
// so it's of the release being made. Written when it changed (its day aside); checked by running it again on the data to
// the stored day, so what the chain did since fails nothing, and only a change a reader would see does (the code's
// rules, the server's lines or their values). ──

/** Each ranking page: its folder, how a reader tells two of its rankings apart, and what stops a release on a ranking's numbers (Midlines': a description that doesn't name the method's days). */
const RANKED = [
  { page: "bottoms", told: bottomsTold, wrong: () => "" },
  { page: "midlines", told: midlinesTold, wrong: () => described(readFileSync(join(SITE, "midlines", "index.html"), "utf8")) },
];
/**
 * A fraction to 6 significant digits, never onto a half a coarser rounding reads: digits ending in 5 (then zeros) step
 * one unit toward the value, as 16.01499… stored as 16.0150 would print as 16.02%.
 */
const sixDigits = (/** @type {number} */ x) => {
  const r = Number(x.toPrecision(6));
  if (r === x || !/5$/.test(r.toExponential(5).split("e")[0].replace(".", "").replace(/0+$/, ""))) return r;
  return Number((r + Math.sign(x - r) * 10 ** (Math.floor(Math.log10(Math.abs(r))) - 5)).toPrecision(6));
};
/**
 * A ranking as stored: its fractions to 6 significant digits, its whole numbers as they are (it's on the path to the
 * page's first line: Midlines' gzipped 18.6 -> 9.6 kB, Bottoms' 22.0 -> 15.3); whole if that reads otherwise to `told`,
 * as a number printed through a sum, like Midlines' Score (e^x - 1 of its stored log), can past sixDigits' rule.
 */
const stored = (/** @type {any} */ board, /** @type {(board: any) => string} */ told, /** @type {string} */ page) => {
  const it = JSON.parse(JSON.stringify(board, (_, v) => (typeof v === "number" && !Number.isInteger(v) ? sixDigits(v) : v)));
  if (told(it) === told(board)) return it;
  console.log(`${page}/ranking.json stored whole: to 6 digits a printed number would read otherwise`);
  return board;
};
/** A page's worker run here on SERVER's data up to day `to`, until it's done: its last ranking of today's, as it'd be posted. */
async function ranked(/** @type {string} */ page, /** @type {number} */ to) {
  const real = globalThis.fetch;
  // (The worker asks its own origin, here SERVER, and its own files as a server would answer them, but for the ranking
  // stored with the page: without it, the worker makes the ranking whole from the data, never carried on from the one
  // being checked or replaced. Series are cut at `to`, by week to the last week over by then, so a later run on the same
  // day's data makes the same.)
  const own = (/** @type {URL} */ url) => (!url.pathname.endsWith("/ranking.json") && existsSync(fileURLToPath(url)) ? new Response(Bun.file(fileURLToPath(url))) : new Response(null, { status: 404 }));
  const cut = (/** @type {string} */ path) => {
    const url = new URL(path, SERVER);
    const end = url.searchParams.get("index") === "day1" ? to + 1 : url.searchParams.get("index") === "week1" ? weekOf(to + 1) : null;
    if (end !== null) url.searchParams.set("end", String(Math.min(end, Number(url.searchParams.get("end") ?? end))));
    return url.href;
  };
  globalThis.fetch = Object.assign((/** @type {any} */ url, /** @type {any} */ init) => (url instanceof URL && url.protocol === "file:" ? Promise.resolve(own(url)) : real(typeof url === "string" && url.startsWith("/") ? cut(url) : url, init)), real);
  /** @type {any} */ let last = null;
  // (Put back once the worker is done, for the next page's run; on a failure left in place, so the worker's other asks still run.)
  return new Promise((done, fail) => {
    /** @type {any} */ (globalThis).self = { postMessage: (/** @type {any} */ message) => {
      if (message.type === "ranked" && message.live) last = message;
      else if (message.type === "done") (globalThis.fetch = real), done(last);
      else if (message.type === "failed" || message.type === "missed") fail(new Error(message.why));
    } };
    import(join(SITE, page, "worker.js")).catch(fail);
  });
}
if (!pictures && !icons) {
  // (The server's last complete day, its last still running; or why it couldn't be read, listed for each page below
  // rather than ending the run, whose other checks don't need the server.)
  const complete = await fetch(`${SERVER}/api/series/price_close/day1?start=-1`, { signal: AbortSignal.timeout(10_000) })
    .then((r) => (r.ok ? r.json() : Promise.reject(new Error(`HTTP ${r.status}`))))
    .then((body) => body.start + body.data.length - 2, (/** @type {Error} */ error) => error);
  for (const { page, told, wrong } of RANKED) {
    const file = join(SITE, page, "ranking.json");
    try {
      if (complete instanceof Error || !Number.isInteger(complete)) throw new Error(`the server's last day couldn't be read: ${complete instanceof Error ? complete.message : "no day in its answer"}`);
      const old = existsSync(file) ? JSON.parse(readFileSync(file, "utf8")) : null;
      if (check && !old) throw new Error("it's missing");
      if (check && old.day > complete) throw new Error(`the server's data ends before its day (${old.day}, the server's last complete day ${complete})`);
      const { type, live, day, ...made } = await ranked(page, check ? old.day : complete), now = stored(made, told, page);
      const stop = wrong(now);
      if (stop) throw new Error(`${stop}: the release stops until it's decided`);
      if (check) {
        if (told(old) !== told(now)) problems.push(`${page}/ranking.json is stale: it reads other than the code makes it of ${SERVER}'s data to its day: run bun scripts/home.mjs ${SERVER}`);
      } else if (JSON.stringify(old && { ...old, day: undefined }) !== JSON.stringify({ day: undefined, ...now })) {
        writeFileSync(file, `${JSON.stringify({ day, ...now })}\n`), console.log(`${page}/ranking.json written`);
      }
    } catch (error) {
      problems.push(`${page}/ranking.json ${check ? "unchecked" : "not written"} (${SERVER}): ${/** @type {Error} */ (error).message}`);
    }
  }
  // ── Oops' payments (oops/slips.json), found whole in SERVER's series, about 3,400 small reads one after the other: the
  // page asks for the blocks since. Its first two receipts are pictures of one payment each, named the largest in bitcoin
  // and in dollars: a larger one stops the run. ──
  try {
    const file = join(SITE, "oops", "slips.json"), page = readFileSync(join(SITE, "oops", "index.html"), "utf8");
    const old = existsSync(file) ? JSON.parse(readFileSync(file, "utf8")) : null;
    if (check && !old) throw new Error("it's missing");
    const made = await feesSince(0, async (path) => {
      const response = await fetch(SERVER + path, { signal: AbortSignal.timeout(30_000) });
      if (!response.ok) throw new Error(`${path}: HTTP ${response.status}`);
      return response.json();
    });
    if (old && made.to < old.to) throw new Error(`the server's blocks end before its last (${old.to}, the server's ${made.to})`);
    const inBitcoin = Math.max(...made.rows.map(([, , fee]) => fee)), inDollars = Math.max(...made.rows.map(([, , fee, , , price]) => fee * price));
    for (const largest of [`${inBitcoin} bitcoin`, "$" + Math.round(inDollars).toLocaleString("en-US")])
      if (!page.includes(largest)) problems.push(`oops/index.html doesn't show the largest fee, ${largest}: its picture and words are of a smaller one`);
    if (!check) writeFileSync(file, `{"to":${made.to},"day":"${made.day}","rows":[\n${made.rows.map((row) => JSON.stringify(row)).join(",\n")}\n]}\n`), console.log(`oops/slips.json written: ${made.rows.length} payments up to block ${made.to}`);
    else if (JSON.stringify(old.rows) !== JSON.stringify(made.rows.filter(([, height]) => height <= old.to))) problems.push(`oops/slips.json is stale: it's other than ${SERVER}'s payments up to its block: run bun scripts/home.mjs ${SERVER}`);
  } catch (error) {
    problems.push(`oops/slips.json ${check ? "unchecked" : "not written"} (${SERVER}): ${/** @type {Error} */ (error).message}`);
  }
  // ── The room Exposed's Who'd be first keeps before its data lands, its own words of SERVER's data (exposed-room.mjs).
  // Written when it changed; checked only that it can be made, as what the data did since fails nothing (the page grows
  // the room to its own data's once that lands). ──
  try {
    const was = readFileSync(ROOM_PAGE, "utf8"), now = await withRoom(was, SERVER);
    if (now !== was && !check) writeFileSync(ROOM_PAGE, now), console.log("exposed/index.html: Who'd be first's room written");
  } catch (error) {
    problems.push(`exposed/index.html: Who'd be first's room ${check ? "unchecked" : "not written"} (${SERVER}): ${/** @type {Error} */ (error).message}`);
  }
}

// ── Every app on it ──

// (An app: a folder of the repository's with a page, its name not starting with "_", an unlisted one's.)
const filed = Bun.spawnSync(["git", "ls-files", "--cached", "--others", "--exclude-standard", "*/index.html"], { cwd: SITE });
if (filed.exitCode !== 0) problems.push(`git ls-files failed (${new TextDecoder().decode(filed.stderr).trim()}): the apps on Home unchecked`);
// (Every page git knows or would take, new ones not yet committed included, but one deleted and not yet committed as such.)
const pages = new TextDecoder().decode(filed.stdout).split("\n").filter((file) => file && existsSync(join(SITE, file)));

/** Each block replaced whole between its markers, exactly one of each in its file.
 * @param {string} marker
 * @param {string} source the file it's written from, as the repository names it
 * @param {[string, string][]} blocks each file and its block */
const write = (marker, source, blocks) => {
  for (const [at, block] of blocks) {
    const file = relative(REPO, at), was = readFileSync(at, "utf8");
    // (Each marker on a line of its own; the block indented as the opening one is.)
    const marked = new RegExp(`^( *)<!-- ${marker} -->\\n[\\s\\S]*?^ *<!-- \\/${marker} -->$`, "gm"), found = [...was.matchAll(marked)];
    if (found.length !== 1 || was.split(`<!-- ${marker} -->`).length !== 2) {
      problems.push(`${file}: needs exactly one "<!-- ${marker} -->" and one "<!-- /${marker} -->" after it, each on its own line`);
      continue;
    }
    const indent = found[0][1], lines = [`<!-- ${marker} -->`, ...block.trimEnd().split("\n"), `<!-- /${marker} -->`];
    const now = was.replace(marked, () => lines.map((line) => (line ? indent + line : line)).join("\n"));
    if (now === was) continue;
    if (check) problems.push(`${file}: its "${marker}" block isn't ${source} now: run bun scripts/home.mjs`);
    else (writeFileSync(at, now), console.log(`${file}: "${marker}" written`));
  }
};

// ── Where a donation goes (assets/donate.js), written into its page (the QR code, the address in groups of four, the
// buttons) and the README ──

{
  const uri = `bitcoin:${ADDRESS}`, qr = generate(uri, { minCorrectionLevel: correction.M }), QUIET = 4, side = qr.size + 2 * QUIET;
  // (Each row's runs of dark modules, one path: no seams between them.)
  let path = "";
  for (let y = 0; y < qr.size; y++) for (let x = 0; x < qr.size; x++) if (qr.get(x, y)) {
    const from = x;
    while (qr.get(x + 1, y)) x++;
    path += `M${from + QUIET} ${y + QUIET}h${x + 1 - from}v1H${from + QUIET}z`;
  }
  // (Four to a line at any width and text size: a line can break only after a fourth.)
  const groups = /** @type {string[]} */ (ADDRESS.match(/.{1,4}/g)).map((group, i) => `${i && i % 4 === 0 ? "<wbr>" : ""}<span>${group}</span>`).join("");
  write("donate", "assets/donate.js", [
    [join(SITE, "donate", "index.html"), `<svg class="qr" viewBox="0 0 ${side} ${side}" shape-rendering="crispEdges" role="img" aria-label="QR code of the address"><path fill="#fff" d="M0 0h${side}v${side}H0z"/><path d="${path}"/></svg>
<div class="to">
  <p class="address" id="address" translate="no">${groups}</p>
  <button type="button" id="copy" aria-live="polite">Copy address</button>
  <a class="wallet" href="${uri}">Open in a wallet app</a>
</div>`],
    [join(REPO, "docs", "README.md"), `[Donate bitcoin](${PROD}/donate/), or send it to this address ([QR code](./qr.png)):\n\n\`\`\`text\n${ADDRESS}\n\`\`\``],
  ]);
}

// ── Who sponsors Bitview (assets/sponsors/list.js) and who uses it (assets/used-by/list.js), written where each is
// shown: the README, the API page's line, for sponsors the support page's (each with a link to the sponsors page) and,
// for users, the sponsors page's wall; each list checked against its folder's logos ──

{
  const ASSETS = join(SITE, "assets");
  /** @typedef {import("../website/assets/used-by/list.js").User} Entry */
  /**
   * A list's entries, each with its logo's ratio and its scale (1 unless set), what the writers size it by; or null,
   * and why said, if the list isn't its folder's logos (one may be used-by's, named `../used-by/name.svg`). A dark
   * logo sits in docs/ under the same folder name, beside the README that draws it, or among the site's logos when a
   * page draws it too (/sponsors/ draws its first sponsor's).
   * @param {string} folder
   * @param {Entry[]} entries
   * @param {string | false} short why they're too few for what's written, when they are
   */
  const sized = (folder, entries, short) => {
    const at = join(ASSETS, folder), darkAt = join(REPO, "docs", folder);
    const darkPath = (/** @type {string} */ dark) => [join(at, dark), join(darkAt, dark)].find((path) => existsSync(path)) ?? join(darkAt, dark);
    const names = entries.flatMap(({ logo, dark }) => [logo, dark].filter((file) => file !== undefined));
    const listed = entries.flatMap(({ logo, dark }) => [logo && join(at, logo), dark && darkPath(dark)].filter((path) => path !== undefined));
    const files = new Set([at, darkAt].flatMap((dir) => existsSync(dir) ? readdirSync(dir).filter((file) => file !== "list.js" && !file.startsWith(".")).map((file) => join(dir, file)) : []));
    const name = (/** @type {string} */ path) => relative(REPO, path);
    /** A logo's width over its height, from its file: a PNG's header, an SVG's viewBox; NaN for anything else. */
    const ratio = (/** @type {string} */ path) => {
      const bytes = readFileSync(path);
      if (path.endsWith(".png")) return bytes.readUInt32BE(0) === 0x89504e47 ? bytes.readUInt32BE(16) / bytes.readUInt32BE(20) : NaN;
      const box = bytes.toString().match(/viewBox="[\d.-]+[ ,]+[\d.-]+[ ,]+([\d.]+)[ ,]+([\d.]+)"/);
      return box ? Number(box[1]) / Number(box[2]) : NaN;
    };
    const wrong = [
      ...listed.filter((path, i) => listed.indexOf(path) !== i).map((path) => `${name(path)} listed twice`),
      ...[...files.difference(new Set(listed))].map((path) => `${name(path)} not listed`),
      ...[...new Set(listed)].filter((path) => !existsSync(path)).map((path) => `${name(path)} listed but not there`),
      ...names.filter((file) => !/^(\.\.\/used-by\/)?[a-z0-9-]+\.(png|svg)$/.test(file)).map((file) => `${file} isn't a plain name.png or name.svg`),
      ...(short ? [short] : []),
    ];
    /** @type {Map<string, number>} Each file's ratio by its path, read once every file is there and named as it should be. */
    const ratios = new Map();
    if (!wrong.length) {
      for (const path of listed) ratios.set(path, ratio(path));
      for (const [path, r] of ratios) if (!(r > 0)) wrong.push(`${name(path)} has no size to read (a PNG, or an SVG with a viewBox)`);
      // (About twice the wall's tallest draw, 20 px × 1.35 = 27; the README draws two at 30-31 px, a little under twice.)
      const tallest = 56;
      for (const path of listed) if (path.endsWith(".png") && readFileSync(path).readUInt32BE(20) > tallest) wrong.push(`${name(path)} is taller than ${tallest} px: resample it to ${tallest} px tall`);
      for (const { logo, dark } of entries)
        if (logo && dark && Math.abs(Number(ratios.get(darkPath(dark))) / Number(ratios.get(join(at, logo))) - 1) > 0.01) wrong.push(`${dark} isn't ${logo}'s shape`);
    }
    if (wrong.length) {
      problems.push(`assets/${folder}/list.js isn't the folder's logos: ${wrong.join("; ")}`);
      return null;
    }
    // (No ratio for a name alone: nothing is sized by it.)
    // (dark becomes its path from docs/README.md, wherever it sits.)
    return entries.map(({ scale = 1, dark, ...entry }) => ({ ...entry, scale, dark: dark && relative(join(REPO, "docs"), darkPath(dark)), ratio: Number(entry.logo && ratios.get(join(at, entry.logo))) }));
  };
  // The README: each logo as published, its dark one in GitHub's dark mode, 22 px high at scale 1, about GitHub's
  // text, sized so nothing moves as they load, and centred on the line by
  // `absmiddle` (GitHub keeps `align`; "middle" sits on the baseline); a mark with its name beside it (a line may
  // still break between them: browsers allow a break beside any image, a no-break space included, and GitHub strips
  // the styles that could stop it).
  const readme = (/** @type {string} */ folder, /** @type {NonNullable<ReturnType<typeof sized>>} */ entries) =>
    entries.map(({ name, url, logo, dark, mark, scale, ratio }) => {
      if (!logo) return `<a href="${escape(url)}">${escape(name)}</a>`;
      // (Paths from docs/README.md: the light logos are the site's; dark is already one.)
      const at = (/** @type {string} */ file) => posix.join("../website/assets", folder, file);
      const height = Math.round(22 * scale), width = Math.round(height * ratio);
      const img = `<img src="${at(logo)}" width="${width}" height="${height}" align="absmiddle" alt="${mark ? "" : escape(name)}" />`;
      const picture = dark ? `<picture><source media="(prefers-color-scheme: dark)" srcset="${dark}" />${img}</picture>` : img;
      return `<a href="${escape(url)}">${picture}${mark ? ` ${escape(name)}` : ""}</a>`;
    }).join("&emsp;\n");

  const { SPONSORS } = /** @type {typeof import("../website/assets/sponsors/list.js")} */ (await import(join(ASSETS, "sponsors", "list.js")));
  const sponsors = sized("sponsors", SPONSORS, false);
  if (sponsors) {
    // (Only those sponsoring this month are thanked, the lines otherwise asking for sponsors: run again in the month
    // one starts or has ended.)
    const { SPONSORING } = /** @type {typeof import("../website/sponsors/data.js")} */ (await import(join(SITE, "sponsors", "data.js")));
    const giving = sponsors.filter(({ name }) => SPONSORING.some((s) => s.who === name));
    const links = giving.map(({ name, url }) => `<a href="${escape(url)}" rel="sponsored">${escape(name)}</a>`);
    const named = new Intl.ListFormat("en-GB").format(links);
    // (The sponsors page's address, for every place that asks for sponsors but the site's footer, which lists it by hand.)
    const ask = "Become a sponsor →", page = "/sponsors/";
    write("sponsors", "what assets/sponsors/list.js and sponsors/data.js say this month", [
      [join(REPO, "docs", "README.md"), `${giving.length ? `Sponsored by ${readme("sponsors", giving)}&emsp;` : ""}<a href="${PROD}${page}">${ask}</a>`],
      [join(SITE, "api", "index.html"), `<template id="sponsors"><p class="sponsors">${giving.length ? `<span>Sponsored by ${named}</span>` : ""}<a href="${page}">${ask}</a></p></template>`],
      [join(SITE, "support", "index.html"), `<h2 id="sponsoring">Sponsoring</h2>\n<p>${giving.length ? `Bitview is sponsored by ${named}.` : "Companies can sponsor Bitview."} <a href="${page}">${ask}</a></p>\n<p>Anyone can <a href="/donate/">donate bitcoin</a>.</p>`],
    ]);
  }

  const { USERS, USED_BY } = /** @type {typeof import("../website/assets/used-by/list.js")} */ (await import(join(ASSETS, "used-by", "list.js")));
  const users = sized("used-by", USERS, USERS.length < 3 && "fewer than three users, while the API page's line names two and others");
  if (users) {
    const README_USERS = 12;
    const [a, b] = users.map((user) => escape(user.name));
    write("used by", "website/assets/used-by/list.js", [
      // (The README names the list's first, in its order; the sponsors page's wall has them all.)
      [join(REPO, "docs", "README.md"), `Used by ${readme("used-by", users.slice(0, README_USERS))}&emsp;\n<a href="${PROD}/sponsors/who-builds-on-it/">and ${users.length - README_USERS} more →</a>`],
      [join(SITE, "api", "index.html"), `<template id="used-by"><p class="used-by"><a href="/sponsors/who-builds-on-it/">Used by ${a}, ${b} and others →</a></p></template>`],
      // The sponsors page's wall: every user with a logo in the page's ink, a mark beside its name at one height, a wordmark alone
      // at its scale; then the others' names, softer, in a line.
      [join(SITE, "sponsors", "index.html"), `<p class="users-h" id="users-h">${USED_BY}</p>\n<ul class="users" aria-labelledby="users-h">${users.filter((user) => user.logo).map(({ name, url, logo, mark, scale, ratio }) => {
        const style = `--logo: url(/assets/used-by/${logo}); --scale: ${mark ? 1 : scale}; aspect-ratio: ${+ratio.toFixed(3)}`;
        return `<li><a href="${escape(url)}"${mark ? "" : ` aria-label="${escape(name)}"`}><span class="mark" style="${style}"></span>${mark ? `<span>${escape(name)}</span>` : ""}</a></li>`;
      }).join("")}</ul>\n<ul class="users names" aria-labelledby="users-h">${users.filter((user) => !user.logo).map(({ name, url }) => `<li><a href="${escape(url)}">${escape(name)}</a></li>`).join("")}</ul>`],
    ]);
  }
}

// ── Bitview in others' words (assets/quotes/list.js), written into the sponsors page: each quote, who says it, and its day,
// the link to where it stands; and `quoted`, the same for its section's Markdown ──

const { QUOTES } = /** @type {typeof import("../website/assets/quotes/list.js")} */ (await import(join(SITE, "assets", "quotes", "list.js")));
const quoted = QUOTES.map(({ who, what, at, url, text }) => `> ${text.replaceAll("\u00a0", " ")}\n>\n> ${who}, ${what}, [${dated(at, true)}](${url})\n\n`).join("");
write("quotes", "website/assets/quotes/list.js", [[join(SITE, "sponsors", "index.html"), `<div class="quotes">\n${QUOTES.map(({ who, what, where, at, url, text }) => {
  const day = dated(at, true), words = escape(text).replace(/\[.+?\]/g, "<i>$&</i>").replaceAll("\u00a0", "&nbsp;");
  return `<figure><blockquote>${words}</blockquote><figcaption><b>${escape(who)}</b><span>${escape(what)}</span><a href="${escape(url)}" aria-label="${escape(who)} ${escape(where)}, ${day}">${day}</a></figcaption></figure>`;
}).join("\n")}\n</div>`]]);

// ── How Bitview grew, written into /about/ from the changelog (its first release, the first from the mono repository,
// where the project took the name Bitview, and its latest, with the count) and when work began (sponsors/data.js):
// the page ships its four rows, never the whole changelog. The latest release also names the install command ──

{
  const CHANGELOG = join(REPO, "docs", "CHANGELOG.md");
  const { START } = /** @type {typeof import("../website/sponsors/data.js")} */ (await import(join(SITE, "sponsors", "data.js")));
  const dated = [...readFileSync(CHANGELOG, "utf8").matchAll(/^## \[(v[^\]]+)\]\(https:\/\/github\.com\/[^/]+\/([^/]+)\/[^)]*\) - (\d{4}-\d{2}-\d{2})$/gm)]
    .map(([, version, repo, date]) => ({ version, repo, date })).reverse();
  const first = dated[0], moved = dated.find((release) => release.repo === "mono"), latest = dated.at(-1);
  if (!first || !moved || !latest) problems.push(`docs/CHANGELOG.md: no dated release${first ? " from the mono repository" : ""}, so /about/'s rows of how it grew aren't written`);
  else {
    const row = (/** @type {string} */ when, /** @type {string} */ what) => `<li><span>${monthYear(when.slice(0, 7))}</span><span>${what}</span></li>`;
    write("grew", "docs/CHANGELOG.md", [[join(SITE, "about", "index.html"), [
      row(START, "Work on it begins."),
      row(first.date, `${first.version}, the first release in the <a href="/changes/">changelog</a>.`),
      row(moved.date, `${moved.version}: the project takes the name Bitview.`),
      row(latest.date, `${latest.version}, the latest of the changelog’s ${dated.length} releases.`),
    ].join("\n")]]);
    // The install command, as /self-host/, /dev/ and the READMEs give it, built from the latest release's tag while crates.io
    // holds an older one. Once a release's packages are published, it is `cargo install --locked bitviewd` again.
    const native = 'RUSTFLAGS="-C target-cpu=native"';
    const cargo = ["cargo install --locked bitviewd", `--tag ${latest.version} --git`, "https://github.com/bitvieworg/bitview"];
    const fence = (/** @type {string[]} */ ...then) => ["```bash", `rustup update && ${native} ${cargo.join(" ")}`, ...then, "```"].join("\n");
    const spans = [native, ...cargo].map((part, i, all) => `<span class="c">${part}${i < all.length - 1 ? " \\" : ""}</span>`);
    write("install", "docs/CHANGELOG.md", [
      [join(SITE, "self-host", "index.html"), `      <div class="term" id="cmd"><span class="p">$ </span>rustup update && \\\n${spans.join("\n")}\n<span class="p">$ </span>bitviewd<button type="button" id="copy">Copy</button></div>`],
      [join(SITE, "dev", "index.html"), `          <button type="button" class="cmd" data-copy="${cargo.join(" ")}"><code>${cargo.join(" ").replace(/(?<=\w)\//g, "/<wbr />")}</code><span data-ack>copy</span></button>`],
      [join(REPO, "docs", "README.md"), fence("bitviewd")],
      [join(REPO, "crates", "bitviewd", "README.md"), fence()],
    ]);
  }
}

// ── Every page, read once: Home, every app's page and the 404 (a write below keeps its text current) ──

/** Absolute path → text. */
const sources = new Map();
for (const at of new Set([PAGE, join(SITE, "404.html"), ...pages.map((file) => join(SITE, file))]))
  if (existsSync(at)) sources.set(at, at === PAGE ? html : readFileSync(at, "utf8"));
const label = (/** @type {string} */ at) => relative(SITE, at);

// ── Every file a page preloads, there (a font or module renamed would leave the hint asking for nothing) ──

for (const [at, page] of sources) {
  for (const { rel, href } of tags(page, "link"))
    if ((rel === "preload" || rel === "modulepreload") && href?.startsWith("/") && !existsSync(join(SITE, href.split("?")[0]))) problems.push(`${label(at)}: preloads ${href}, no such file`);
}
// ── Every face a page declares, against scripts/fallback-fonts.json (page-blocks.mjs writes them into the pages' fallback fonts) ──

const sha256 = new Map();
for (const [at, page] of sources) {
  const faces = pageFaces(page);
  for (const { file, key, cover } of faces) {
    if (!existsSync(join(SITE, file))) { problems.push(`${label(at)}: loads /${file}, no such file`); continue; }
    if (!sha256.has(file)) sha256.set(file, new Bun.CryptoHasher("sha256").update(readFileSync(join(SITE, file))).digest("hex"));
    if (!FALLBACKS.faces[key]) problems.push(`${label(at)}: declares ${key}, not in scripts/fallback-fonts.json: ${REMAKE}`);
    else if (FALLBACKS.fonts[file].sha256 !== sha256.get(file)) problems.push(`${label(at)}: loads ${file}, changed since scripts/fallback-fonts.json: ${REMAKE}`);
    else if (cover === undefined && FALLBACKS.faces[key].bands.length) problems.push(`${label(at)}: loads ${file} among its family's files as scripts/fallback-fonts.json doesn't hold: ${REMAKE}`);
  }
  // (A family's fallback faces hold nothing until the page's stacks name them, after the family.)
  const named = withoutFallbacks(page);
  for (const { family, key } of faces)
    if (FALLBACKS.faces[key]?.bands.length && !named.includes(`"${family} Fallback"`) && !problems.at(-1)?.includes(`"${family} Fallback"`))
      problems.push(`${label(at)}: loads ${family} and names no "${family} Fallback" in its font stacks`);
}

for (const [at, was] of sources) {
  const { page: now, problems: stopped } = withBlocks(was, at);
  problems.push(...stopped.map((what) => `${label(at)}: ${what}`));
  if (now === was) continue;
  if (check) problems.push(`${label(at)}: its inline blocks (${BLOCK_NAMES.join(", ")}) are stale: run bun scripts/home.mjs`);
  else (writeFileSync(at, now), sources.set(at, now), at === PAGE && (html = now), console.log(`${label(at)}: inline blocks written`));
}
// ── Each page's sections at addresses of their own, /<page>/<name>/ (page-blocks.mjs's sectionsOf): its page info
// (page-info.json.gz beside it), the head the server writes at each, from the page's own head and headings: the
// section's heading (or, written live, its name in words), the words after it, the page's card; and the page's moved.txt,
// every address it had, each opening one of its own for good, so a shared link never 404s ──

const LISTED = '<meta name="routes" content="listed" />';
/** Markup as words, as its text reads: parted by a line break, and where one element ends on the next one's start. @param {string} markup @param {string} where */
const wordsOf = (markup, where) => plain(markup.replace(/<br\b[^>]*>|(?<=<\/\w+>)(?=<\w)/gi, " ").replace(/<[^>]*>/g, ""), where);
/** A section's markup without what a reader isn't told: what's aria-hidden, what a `room` stacks, unseen, under its
 * first child to keep the tallest wording's height, and the touch wording written beside the pointer's. @param {string} markup */
const told = (markup) => new HTMLRewriter().on('[aria-hidden="true"], .room > :not(:first-child), .for-touch', { element: (e) => void e.remove() }).transform(markup);
/** A paragraph a script has yet to finish, never a description: written live (data-say), a number's room in it unseen
 * (`unsaid`, data-room), or a dash where one goes. */
const UNFILLED = /data-say|data-room|\bclass="[^"]*\bunsaid\b|<(\w+)\b[^>]*>\s*[–—]\s*<\/\1>/;
/** A number not yet written, as room is kept for one (00.0%, 0.00M, 0,000, Sep 00, 0000): no true value is written so. */
const PLACEHOLDER = /(?<![\w.,:])(?:0(?:0|,\d)(?![\d,]*:)|0\.0+(?!\d))/;
/** A description's length at most: a search result's. A first sentence that fits, else cut at a word. @param {string} text */
const short = (text) => {
  const sentence = /^.{20,200}?[.?!](?=\s|$)/.exec(text)?.[0];
  return sentence ?? (text.length <= 200 ? text : `${text.slice(0, 200).replace(/\s+\S*$/, "")}…`);
};
/** Each sectioned page's address → its sections' names and the old addresses its moved.txt sends on. @type {Map<string, { names: Set<string>, moved: Set<string>, page: string }>} */
const sectioned = new Map();
for (const [at, page] of sources) {
  if (!inSite(at) || !at.endsWith("/index.html")) continue;
  /** @type {ReturnType<typeof sectionsOf>} */
  let sections;
  // (A page whose sections can't be read is said where its place block is written.)
  try { sections = sectionsOf(page); } catch { continue; }
  const where = label(at), folder = dirname(at), base = pageAddress(at), infoFile = join(folder, "page-info.json.gz"), movedFile = join(folder, "moved.txt");
  const wrong = (/** @type {string} */ what) => problems.push(`${where}: ${what}`);
  // (A page that had sections keeps its tag and page info with none now: the addresses it had open on through its
  // moved.txt, which the server reads only beside page info. One that lost its tag with them, its page info left with
  // no routes tag beside it, would stop bitviewd at start; a page whose app makes its addresses (Studio's, Miners')
  // has page info of its own, Studio's as its facts.)
  if (!sections.length && !page.includes(LISTED)) {
    if (existsSync(infoFile) && !/<meta name="routes"/.test(page)) wrong(`has page-info.json.gz, from sections it had, and no routes tag: its head declares ${LISTED} again, and this run names the addresses it had for its moved.txt`);
    continue;
  }
  if (!page.includes(LISTED)) { wrong(`has sections, or had them, each at an address of its own, so its head declares ${LISTED}`); continue; }
  const head = /<!-- page-info-head -->([\s\S]*?)<!-- \/page-info-head -->/.exec(page)?.[1];
  if (!head || !page.includes("<!-- page-info-body --><!-- /page-info-body -->")) { wrong("has sections, or had them, so its head's title, description, canonical and og: words sit in a page-info-head slot, and its body has an empty page-info-body slot"); continue; }
  // (Served at /<page>/<name>/ too, a URL relative to the page's address would name a file under the section's.)
  const relativeUrls = [
    ...page.matchAll(/\s(?:src|href|poster|action)\s*=\s*["']([^"'#?$][^"']*)["']/gi),
    // (JSDoc's import() names a type, never a file fetched.)
    ...page.replace(/<!--[\s\S]*?-->|\/\*\*[\s\S]*?\*\//g, "").matchAll(/(?:\bimport\s*\(|\bfrom|\bimport|\bfetch\s*\(|\bnew\s+(?:Shared)?Worker\s*\()\s*["'`](\.{1,2}\/[^"'`]*)["'`]/g),
  ].map(([, url]) => url).filter((url) => !/^(?:\/|[a-z][a-z\d+.-]*:)/i.test(url));
  if (sections.length && relativeUrls.length) wrong(`names files relative to its address, which a section's address moves: ${[...new Set(relativeUrls)].join(", ")} (write them from the site's root)`);
  for (const { name } of sections) if (existsSync(join(folder, name))) wrong(`a section named ${name}, as a file or folder beside the page is: its address would be the file's`);
  const title = wordsOf(/<title>([^<]*)<\/title>/.exec(head)?.[1] ?? "", where), description = wordsOf(tags(head, "meta").find((tag) => tag.name === "description")?.content ?? "", where);
  const card = tags(page, "meta").find((tag) => tag.property === "og:image")?.content, name = nameIn(title);
  if (!title || !description || !card) { wrong("has sections, and its head no title, description or og:image for theirs"); continue; }
  const entry = pageInfoEntry.bind(null, base);
  const heads = sections.map(({ name: section, heading, after }) => {
    // (A heading written live, by data-say or into an empty <data>, is a number of the day: the section's name in words stays true.)
    const said = /data-say|<data\b[^>]*><\/data>/.test(heading) ? "" : wordsOf(heading, where), written = said || section[0].toUpperCase() + section.slice(1).replaceAll("-", " ");
    const words = [...told(after).matchAll(/<p\b([^>]*)>([\s\S]*?)<\/p>/g)].filter(([, inside, text]) => !UNFILLED.test(inside + text)).map(([, , text]) => wordsOf(text, where)).find((text) => text.length >= 20 && !PLACEHOLDER.test(text));
    return { section, title: `${written} · ${title.replace(/: .*(?= · Bitview$)/, "")}`, description: words ? short(words) : description, quotes: after.includes('<div class="quotes">') ? quoted : "" };
  });
  // (The page's own JSON-LD, a post's, is its address's in place of a WebPage: the server writes over the slot.)
  const own = /<script type="application\/ld\+json">([\s\S]*?)<\/script>/.exec(head)?.[1];
  const root = entry("/", title, description, `# ${name}\n\n${description}\n\n${heads.map(({ section, title }) => `- [${title.replace(/ · Bitview$/, "")}](${ORIGIN}${base}${section}/)`).join("\n")}\n`);
  if (own) root[1].json_ld = JSON.parse(own);
  // (Each section's card is its page's until a page styles one per section: the page's own card shows the page's top.)
  const info = JSON.stringify(Object.fromEntries([
    root,
    ...heads.map(({ section, title, description, quotes }) => entry(`/${section}/`, title, description, `# ${title.replace(/ · Bitview$/, "")}\n\n${description}\n\n${quotes}[${name}](${ORIGIN}${base})\n`, card)),
  ]));
  const now = new Set(Object.keys(JSON.parse(info)));
  /** @type {ReturnType<typeof movedOf>} */
  let rows;
  try { rows = movedOf(at); } catch (error) { wrong(/** @type {Error} */ (error).message); continue; }
  sectioned.set(base, { names: new Set(sections.map(({ name }) => name)), moved: new Set(rows.map(([from]) => from)), page });
  // (To an address whole, never a point in it: the address would keep a hash, which the browser scrolls to on a reload.)
  for (const [from, to] of rows) if (now.has(from) || !now.has(to)) wrong(`moved.txt: ${from} → ${to}: an old address that's still one, or a new one that isn't`);
  // (Every address it had, from its page info as last written: one gone stops the run until moved.txt says where it opens now.)
  const had = existsSync(infoFile) ? Object.keys(JSON.parse(gunzipSync(readFileSync(infoFile)).toString("utf8"))) : [];
  const gone = had.filter((address) => !now.has(address) && !rows.some(([from]) => from === address));
  if (gone.length) { wrong(`addresses it had and has no more: ${gone.map((address) => `${base}${address.slice(1)}`).join(", ")}. Add a line to ${relative(SITE, movedFile)} for each, the old address and where it opens now, tab-separated (/old/\t/new/, or / for the page): a shared link never 404s`); continue; }
  if (!existsSync(infoFile) || gunzipSync(readFileSync(infoFile)).toString("utf8") !== info) {
    if (check) wrong("page-info.json.gz isn't its sections now: run bun scripts/home.mjs");
    else (writeFileSync(infoFile, gzipSync(info, { level: 9 })), console.log(`${where}: page-info.json.gz written, ${sections.length} sections`));
  }
}
// Every link on the site to a sectioned page's part names one: a section, an address it had (moved.txt), or, a hash, a
// point of the page.
for (const [at, page] of sources)
  for (const { href } of tags(page, "a")) {
    const [, path, hash] = /^(?:https:\/\/bitview\.space)?(\/[^?#]*\/)(?:\?[^#]*)?(?:#(.*))?$/.exec(href ?? "") ?? [];
    let base = path, name;
    if (!sectioned.has(base)) [, base, name] = /^(.*\/)([^/]+)\/$/.exec(path ?? "") ?? [];
    const target = sectioned.get(base);
    if (!target) continue;
    if (name && !target.names.has(name) && !target.moved.has(`/${name}/`)) problems.push(`${label(at)}: links ${href}, no section of ${base}`);
    if (hash && !target.names.has(hash) && !target.moved.has(`/${hash}/`) && !new RegExp(`\\sid="${hash}"`).test(target.page)) problems.push(`${label(at)}: links ${href}, nothing on ${base}`);
  }
const folders = pages.map((file) => file.split("/")[0]).filter((name) => !name.startsWith("_"));
const UNLISTED = ["/ledger/"];
for (const href of UNLISTED) if ([...apps, ...footer].includes(href)) problems.push(`${href}: on Home and in UNLISTED (take it out of UNLISTED)`);
for (const name of folders)
  if (![...apps, ...footer, ...UNLISTED].includes(`/${name}/`))
    problems.push(`/${name}/: a page not on Home (an app: a poster in POSTERS and a place in ROWS, scripts/home-rows.mjs; another page: GROUPS in assets/home/foot.js; or add it to UNLISTED, or name its folder _${name} to keep it off)`);

// ── The missing page's list: every public page but the front one and the pools', by the name Home gives it (an app's
// from its own page, another page's in foot.js) and one line (an app's question on
// Home's list from A to Z, another page's description's first sentence): what its search finds and its guess corrects to ──

{
  const at = join(SITE, "404.html"), was = /** @type {string} */ (sources.get(at)), marked = /<!-- pages -->[\s\S]*?<!-- \/pages -->/;
  const links = Object.fromEntries(GROUPS.flatMap(([, links]) => links));
  const items = sitemapPages.filter((href) => href !== "/" && !poolPages.includes(href)).map((href) => {
    const app = href.slice(1, -1), page = join(SITE, href, "index.html");
    // (/mcp is the server's own page: no file here has its description.)
    const about = APPS.includes(app) ? asks(app) : href === "/mcp" ? "Bitview for Claude, Codex, Cursor, Gemini CLI and other MCP clients." : short(plain(/<meta\s+name="description"\s+content="([^"]*)"/.exec(sources.get(page) ?? "")?.[1] ?? "", href));
    if (!about) problems.push(`${href}: no description, which the missing page lists it by`);
    return `<li><a href="${href}"><b>${escape(NAMES[app] ?? links[href])}</b> <span>${escape(about)}</span></a></li>`;
  });
  if (!marked.test(was)) problems.push(`404.html: no "<!-- pages -->" block for its list`);
  const now = was.replace(marked, () => `<!-- pages -->\n        ${items.join("\n        ")}\n        <!-- /pages -->`);
  if (now !== was) {
    if (check) problems.push("404.html: its list isn't the public pages now: run bun scripts/home.mjs");
    else (writeFileSync(at, now), sources.set(at, now), console.log(`404.html: its list written, ${items.length} pages`));
  }
}

// ── The stars on GitHub ──

// (How many have starred the repository, as GitHub says now, written into every page's count, a link's
// <b class="stars-count">: pages never ask GitHub themselves, so nothing waits on it, moves as it answers or fails, and no
// node tells it who reads them. Two figures and a "+", rounded down, so a count stays true as more star it. When GitHub
// doesn't answer it's a problem the run reports and fails on, and no count is written, stale or empty; never checked,
// as it moves on its own.)
/** A count as two figures and a "+", rounded down: 176 "170+", 1,234 "1.2k+", 47,321 "47k+", 1,250,000 "1.2M+". */
const atLeast = (/** @type {number} */ n) => {
  const power = n >= 1e6 ? 2 : n >= 1e3 ? 1 : 0, value = n / 1000 ** power;
  const step = 10 ** (Math.floor(Math.log10(Math.max(value, 1))) - 1);
  return `${+(Math.floor(value / step + 1e-9) * step).toFixed(1)}${["", "k", "M"][power]}+`;
};
if (!check) {
  const url = "https://api.github.com/repos/bitvieworg/bitview";
  const stars = await fetch(url, { signal: AbortSignal.timeout(10_000) })
    .then(async (res) => (res.ok ? (await res.json())?.stargazers_count : Promise.reject(new Error(`answered ${res.status}`))))
    .then((n) => (typeof n === "number" ? n : Promise.reject(new Error("answered without a stargazers_count"))))
    .catch((/** @type {Error} */ error) => (problems.push(`the stars on GitHub: ${url}: ${error.message}; no page's count written`), null));
  if (stars !== null) {
    const shown = atLeast(stars), count = `<b class="stars-count">${shown}</b>`, written = [];
    for (const [at, was] of sources) {
      const now = was.replace(/<b class="stars-count">[^<]*<\/b>/g, count);
      if (now !== was) (writeFileSync(at, now), sources.set(at, now), written.push(label(at)), at === PAGE && (html = now));
    }
    console.log(`The stars on GitHub: ${stars}, written as ${shown}${written.length ? ` into ${written.join(", ")}` : ", as every page has it"}`);
  }
}

// ── Every app's icon ──

// (Bitview's cube (assets/favicon/app-icon.svg) at 512 px, at the root, where iOS and link previews ask for it, and the
// manifest names it; the MCP server's too, MCP_ICON. Made with --pictures or --icons.)
const MCP_ICON = join(REPO, "crates", "bitview_server", "mcp", "logo.png");
/** The touch icons at the root, Bitview's own icon: iOS asks for the precomposed one first, then the other, and link
 * previews for either. */
const TOUCH_ICONS = ["apple-touch-icon.png", "apple-touch-icon-precomposed.png"];

// ── Each page's head: its address, and how a link to it previews ──

/** Every page's share card's making (assets/cards/NAME.jpg, made with --pictures; with the brand, not in the page's
 * folder, which a server route can shadow, as /api/ is the API's), by its folder: each app's in website/assets/cards.json,
 * and every other page whose og:image names its folder's card (a blog post's, assets/cards/blog/SLUG.jpg), its page's
 * own card where it styles one, else a plain crop of it as it opens. bitviewd makes its cards on demand by the same (`pages` in bitview_website's cards.rs); card.js's
 * `finish` says what `own` and `draws` mean. */
const CARDS = {
  ...Object.fromEntries(readdirSync(SITE, { recursive: true, encoding: "utf8" })
    .filter((file) => file.endsWith(`${posix.sep}index.html`))
    .map((file) => file.slice(0, -`${posix.sep}index.html`.length))
    .filter((name) => readFileSync(join(SITE, name, "index.html"), "utf8").includes(`<meta property="og:image" content="${ORIGIN}/assets/cards/${name}.jpg"`))
    .map((name) => [name, { url: `/${name}/` }])),
  ...RECIPE.pages,
};
// (Every page served, not just the rows' (an unlisted draft's folder starts with "_"): its canonical address and its
// preview's its own on bitview.space, wherever it's served from (a mini's own host, someone's own server: one page, not
// copies); its preview named, described and pictured, the picture its card, shown large. Studio's address is
// each place's, set as it opens, so it isn't checked.)
for (const href of folders.map((name) => `/${name}/`)) {
  const file = join(SITE, href, "index.html");
  const page = readFileSync(file, "utf8"), head = page.slice(0, page.indexOf("</head>")), url = `${ORIGIN}${href}`;
  const meta = Object.fromEntries(tags(head, "meta").map((tag) => [tag.property ?? tag.name, tag.content]));
  const wrong = (/** @type {string} */ what) => problems.push(`${href}: ${what}`);
  if (href !== "/studio/") {
    if (tags(head, "link").find((tag) => tag.rel === "canonical")?.href !== url) wrong(`its canonical link isn't ${url}`);
    if (meta["og:url"] !== url) wrong(`its og:url isn't ${url}`);
  }
  for (const key of ["og:type", "og:site_name", "og:title", "og:description", "og:image:alt"]) if (!meta[key]) wrong(`no ${key}`);
  if (meta["twitter:card"] !== "summary_large_image") wrong("its twitter:card isn't summary_large_image");
  if (meta.robots?.includes("noindex")) wrong("a noindex robots meta on a listed page (a preview's: take it out)");
  if (meta["og:image:width"] !== `${RECIPE.width}` || meta["og:image:height"] !== `${RECIPE.height}` || meta["og:image:type"] !== "image/jpeg") wrong(`its og:image isn't said a ${RECIPE.width}×${RECIPE.height} JPEG`);
  const image = meta["og:image"]?.startsWith(`${ORIGIN}/`) ? join(SITE, meta["og:image"].slice(ORIGIN.length)) : null;
  const name = href.slice(1, -1);
  if (!(name in CARDS)) wrong("no card's making in CARDS");
  else if ("own" in CARDS[name] && !readdirSync(join(SITE, name)).some((file) => /\.(?:html|css)$/.test(file) && readFileSync(join(SITE, name, file), "utf8").includes("--card: own;")))
    wrong("its card is its own in CARDS, but no file of its says --card: own; under [data-card]");
  else if (image !== join(SITE, "assets", "cards", `${name}.jpg`)) wrong(`its og:image isn't its card, ${ORIGIN}/assets/cards/${name}.jpg`);
}

// ── `--card` is card mode's flag alone: a page colour of that name is taken over in its card (docs/share-cards.md) ──

for (const file of new Bun.Glob("**/*.{html,css,js}").scanSync(SITE)) {
  const text = readFileSync(join(SITE, file), "utf8");
  for (const [use] of text.matchAll(/--card:(?!\s*(?:own|crop)\b)[^;}"\n]*|var\(--card\s*[,)]/g))
    problems.push(`${file}: ${use.trim()} uses --card, card mode's flag; give the page's own value another name (--surface)`);
}

// ── Every way into Studio a page has (this one's, and every other app's), one of its addresses (its page facts, which its sitemap is made from) ──

const studioFacts = JSON.parse(gunzipSync(readFileSync(join(SITE, "studio", "studio-facts.json.gz"))).toString("utf8"));
const studioAddresses = new Set([studioFacts.home, ...studioFacts.sections, ...studioFacts.presets].map(({ address }) => address.replace(/^\/presets\//, "")));
// ── No description says a number not yet written: every page's, section's and Studio address's ──

/** @type {[string, string][]} Where each description is, and its words. */
const descriptions = [
  ...[...sources].map(([at, page]) => /** @type {[string, string]} */ ([label(at), tags(page, "meta").find((tag) => tag.name === "description")?.content ?? ""])),
  ...[...new Bun.Glob("**/page-info.json.gz").scanSync(SITE)].flatMap((file) => Object.entries(JSON.parse(gunzipSync(readFileSync(join(SITE, file))).toString("utf8")))
    .map(([address, { description }]) => /** @type {[string, string]} */ ([`${file}: ${address}`, description]))),
  ...[studioFacts.home, ...studioFacts.sections, ...studioFacts.presets].map(({ address, description }) => /** @type {[string, string]} */ ([`studio ${address}`, description])),
];
for (const [where, description] of descriptions)
  if (PLACEHOLDER.test(description)) problems.push(`${where}: its description holds a placeholder, "${description}"`);
// (Each address whole, to its quote, space, a sentence's comma or semicolon, or the view after its "#": a chart renamed by a
// suffix isn't taken for its former self; one made in the page from a template isn't read.)
const studioPaths = [...new Set([...sources.values()].flatMap((page) => [...page.matchAll(/\/studio\/presets\/([^"'`\s<>),;#]*)/g)].map(([, path]) => path)).filter((path) => !path.includes("${")))];
for (const path of studioPaths) if (!studioAddresses.has(path)) problems.push(`/studio/presets/${path}: not one of Studio's addresses, exactly (a chart or section renamed?)`);

// ── The pool logos every page draws from (assets/pools/logos.js, written by crates/bitview_primitives/pools.sh), the folder's ──

{
  const { LOGOS, LIGHT } = await import(join(SITE, "assets", "pools", "logos.js"));
  const files = new Set(readdirSync(join(SITE, "assets", "pools")).filter((file) => file.endsWith(".svg")));
  const listed = new Set([...[...LOGOS].map((slug) => `${slug}.svg`), ...[...LIGHT].map((slug) => `${slug}.light.svg`)]);
  if (files.symmetricDifference(listed).size) problems.push("assets/pools/logos.js isn't the folder's logos: run crates/bitview_primitives/pools.sh");
}

// ── The places Exposed says Bitview doesn't look for a key, against the server's own list (`unchecked` in its answer) ──

{
  const [, places = ""] = /pub enum Unchecked \{([\s\S]*?)\n\}/.exec(readFileSync(join(REPO, "crates", "bitview_api", "src", "addr_exposed.rs"), "utf8")) ?? [];
  const served = new Set([...places.matchAll(/^ {4}(\w+),$/gm)].map(([, name]) => name.toLowerCase()));
  const named = new Set([...readFileSync(ROOM_PAGE, "utf8").matchAll(/data-unchecked="(\w+)"/g)].map(([, name]) => name));
  if (!served.size) problems.push("addr_exposed.rs: no Unchecked places read (this script reads them)");
  for (const name of served.symmetricDifference(named)) problems.push(`exposed/index.html: ${name}, a place the server ${served.has(name) ? "doesn't check and the page doesn't name" : "doesn't give and the page names"} (Unchecked in addr_exposed.rs)`);
}

// ── The sponsors page's data (website/sponsors/data.js) against the sponsors list, which its script takes on trust ──

{
  const { SPONSORS } = /** @type {typeof import("../website/assets/sponsors/list.js")} */ (await import(join(SITE, "assets", "sponsors", "list.js")));
  const { END, GOAL, SUPPORT, TODAY } = /** @type {typeof import("../website/sponsors/data.js")} */ (await import(join(SITE, "sponsors", "data.js")));
  const at = "website/sponsors/data.js", first = SUPPORT.find((s) => s.kind === "sponsor"), grantEnd = SUPPORT.findLast((s) => s.kind === "grant")?.to;
  if (first && !SPONSORS.find((s) => s.name === first.who)?.logo) problems.push(`${at}: the first sponsor, ${first.who}, isn't in assets/sponsors/list.js with a logo`);
  // (A listed sponsor with no row would never be thanked: the month to start from is its row's.)
  for (const { name } of SPONSORS) if (!SUPPORT.some((s) => s.kind === "sponsor" && s.who === name)) problems.push(`${at}: ${name}, in assets/sponsors/list.js, has no sponsor row`);
  for (const s of SUPPORT) if (s.part && !GOAL.some((p) => p.name === s.part)) problems.push(`${at}: ${s.who} gives to ${s.part}, not a part of GOAL`);
  // (The page sets this month before the month after the last grant, and the funding chart runs to END past both.)
  if (!grantEnd || TODAY > grantEnd || grantEnd >= END) problems.push(`${at}: this month, ${TODAY}, must be at most the last grant's end, ${grantEnd}, and that before END, ${END}`);
}

// ── The Catalog's names (its subjects/*.json) against the server's: a number it leaves out can't be found there, one that has gone opens on nothing ──

const listed = async (/** @type {number} */ page) => { const r = await fetch(`${SERVER}/api/series/list?page=${page}`, { signal: AbortSignal.timeout(30_000) }); if (!r.ok) throw new Error(`page ${page} of its list answers ${r.status}`); return r.json(); };
try {
  const first = await listed(0), rest = await Promise.all(Array.from({ length: first.max_page }, (_, i) => listed(i + 1)));
  const served = new Set([first, ...rest].flatMap(({ series }) => series)), at = join(SITE, "catalog", "subjects");
  const named = new Set(readdirSync(at).flatMap((file) => JSON.parse(readFileSync(join(at, file), "utf8")).groups.flatMap((/** @type {any} */ group) => group.papers.flatMap((/** @type {any} */ paper) => paper.numbers.map((/** @type {any[]} */ [id]) => id)))));
  const some = (/** @type {Set<string>} */ ids) => `${ids.size} (${[...ids].slice(0, 10).join(", ")}${ids.size > 10 ? ", …" : ""})`, missing = served.difference(named), gone = named.difference(served);
  if (missing.size) problems.push(`catalog/subjects: names nothing for ${some(missing)} of ${SERVER}'s ${served.size} series: give each its place`);
  if (gone.size) problems.push(`catalog/subjects: ${some(gone)} no longer on ${SERVER}: take them out`);
} catch (error) {
  problems.push(`catalog/subjects unchecked (${SERVER}): ${/** @type {Error} */ (error).message}`);
}

if (onlyAt >= 0 && !(ONLY && ["bitview", ...Object.keys(CARDS)].includes(ONLY))) throw new Error(`--only ${ONLY ?? ""}: not a page (${["bitview", ...Object.keys(CARDS)].join(", ")})`);

// ── Its share card, named in its head: a drawn picture, under a new name each time (X keeps one by its address) ──

{
  const [, file] = /<meta property="og:image" content="https:\/\/bitview\.space\/(assets\/home\/[^"]+\.jpg)"/.exec(html) ?? [];
  if (!file || !existsSync(join(SITE, file))) problems.push(`The page's og:image isn't a picture of assets/home/: ${file}`);
  else {
    // (A JPEG's size stands in its first frame's header, after FF C0: its height, then its width.)
    const jpeg = readFileSync(join(SITE, file)), at = jpeg.indexOf(Buffer.from([0xff, 0xc0])), size = at < 0 ? "no plain JPEG" : `${jpeg.readUInt16BE(at + 7)}×${jpeg.readUInt16BE(at + 5)}`;
    if (size !== `${RECIPE.width}×${RECIPE.height}`) problems.push(`${file}: ${size}, not ${RECIPE.width}×${RECIPE.height}`);
  }
}

if (pictures || icons) await makePictures();
// (Bitview's icon, the favicon, and every card, once any were made.)
for (const file of ["favicon.ico", ...TOUCH_ICONS]) if (!existsSync(join(SITE, file))) problems.push(`No ${file}: run with --icons`);
for (const name of Object.keys(CARDS)) if (!existsSync(join(SITE, "assets", "cards", `${name}.jpg`))) problems.push(`${name}: no card, assets/cards/${name}.jpg: run with --pictures --only ${name}`);

if (problems.length) {
  console.error(`${problems.length} to see to:\n${problems.map((p) => `  - ${p}`).join("\n")}`);
  process.exit(1);
}
console.log(`In step: ${apps.length} apps and ${footerPages.length} other pages, ${studioPaths.length} ways into Studio, ${Object.values(LINES).filter(({ read }) => read).length} figures read.`);

/** This checkout's website on a free port, the way bitviewd serves it (a folder's index.html; an app's own address with no
 * file, as /studio/presets/…, its nearest folder's page), and every other path (the API, /version) from DATA, prod unless
 * --data says. Pictures are this checkout's pages with the data readers see; SERVER's own node may be behind or at another
 * tip, and its numbers would be in every card. A worker's fetches are relative, so only an origin of its own can send them
 * there. An API answer that fails is said, the first of each page asking (it would be pictured failing). `own`: pages made
 * here (an icon), each at its path, on the site's origin for its files. */
function serveSite(/** @type {Map<string, string>} */ own) {
  /** The pages already said to be asking what fails. @type {Set<string>} */
  const failing = new Set();
  return Bun.serve({ port: 0, idleTimeout: 120, async fetch(req) {
    const { pathname, search } = new URL(req.url), path = decodeURIComponent(pathname);
    const made = own.get(path);
    if (made !== undefined) return new Response(made, { headers: { "content-type": `text/${path.endsWith(".js") ? "javascript" : "html"}; charset=utf-8` } });
    let file = resolve(SITE, "." + path);
    if (inSite(file) && !existsSync(file) && !path.startsWith("/api/") && !/\.[a-z0-9]+$/i.test(path))
      for (let dir = dirname(file); dir.startsWith(SITE + "/"); dir = dirname(dir)) if (existsSync(join(dir, "index.html"))) { file = dir; break; }
    if (inSite(file) && existsSync(file)) {
      if (statSync(file).isDirectory()) file = join(file, "index.html");
      if (existsSync(file)) return new Response(Bun.file(file));
    }
    // (A POST goes through as one: /dev's MCP call is a POST.)
    const post = req.method !== "GET" && req.method !== "HEAD";
    const r = await fetch(DATA + pathname + search, { method: req.method, headers: Object.fromEntries(["content-type", "accept"].flatMap((name) => (req.headers.has(name) ? [[name, /** @type {string} */ (req.headers.get(name))]] : []))), body: post ? await req.arrayBuffer() : undefined }).catch((error) => new Response(error.message, { status: 502 }));
    const by = req.headers.get("referer")?.replace(/^https?:\/\/[^/]+/, "") ?? "?";
    if (!r.ok && pathname.startsWith("/api/") && !failing.has(by)) failing.add(by), problems.push(`${DATA} answers ${r.status} for ${pathname}${search}, asked by ${by}: its picture would show the page failing`);
    // (fetch hands the body decoded: its encoding and length go with it. A server's own address goes too: the pages'
    // client would go there from then on, past this proxy, its --data and its check.)
    const headers = new Headers(r.headers);
    headers.delete("content-encoding"), headers.delete("content-length"), headers.delete("bitview-origin");
    return new Response(r.body, { status: r.status, headers });
  } });
}

/** The cards and icons: a Chromium, headless, each page's screen as a dark one with less motion. */
async function makePictures() {
  // (Bitview's icon at 512 px, the favicon at 16, 32 and 48, clear around it: pages of their own.)
  const icon = readFileSync(join(SITE, "assets", "favicon", "app-icon.svg"), "utf8").replace("<svg", '<svg width="512" height="512"');
  const favicon = readFileSync(join(SITE, "assets", "favicon", "favicon.svg"), "utf8"), sizes = [16, 32, 48];
  const own = new Map([
    ["/_pictures/icon.html", `<!doctype html><style>body { margin: 0 } svg { display: block }</style>${icon}`],
    ...sizes.map((size) => [`/_pictures/favicon-${size}.html`, `<!doctype html><style>html, body { margin: 0; background: transparent } svg { display: block }</style>${favicon.replace("<svg", `<svg width="${size}" height="${size}"`)}`]),
  ]);
  await browse(/** @type {Map<string, string>} */ (own), async (port, origin) => {
    // (Bitview's icon, at 512 px: a home screen's 180, a manifest's 512.)
    if (!ONLY || ONLY === "bitview") {
      const tab = await screen(port, `${origin}/_pictures/icon.html`, [512, 512], 1);
      try {
        const shot = await tab.send("Page.captureScreenshot", { format: "png", clip: { x: 0, y: 0, width: 512, height: 512, scale: 1 } });
        for (const file of [MCP_ICON, ...TOUCH_ICONS.map((icon) => join(SITE, icon))]) writeFileSync(file, Buffer.from(shot.data, "base64"));
        console.log(`made the MCP server's logo.png, ${TOUCH_ICONS.join(" and ")}`);
      } finally {
        await tab.close();
      }
    }
    // (The favicon at /favicon.ico, for what asks there rather than reading a page's: each size a PNG in one ICO.)
    if (!ONLY || ONLY === "bitview") {
      const pngs = [];
      for (const size of sizes) {
        const tab = await screen(port, `${origin}/_pictures/favicon-${size}.html`, [64, 64], 1);
        try {
          await tab.send("Emulation.setDefaultBackgroundColorOverride", { color: { r: 0, g: 0, b: 0, a: 0 } });
          pngs.push(Buffer.from((await tab.send("Page.captureScreenshot", { format: "png", clip: { x: 0, y: 0, width: size, height: size, scale: 1 } })).data, "base64"));
        } finally {
          await tab.close();
        }
      }
      writeFileSync(join(SITE, "favicon.ico"), ico(sizes, pngs));
      console.log("made favicon.ico");
    }
    // (Every page's share card: its own screen, as it opens, finished by card.js as bitviewd's are. One that isn't made keeps its
    // old picture, and is said by name: its reason a problem, the run failing, the cards after it still made.)
    const shot = Object.entries(pictures ? CARDS : {}).filter(([name]) => !ONLY || name === ONLY), missed = [], started = performance.now();
    for (const [name, recipe] of shot) {
      try {
        // (Made all the same, to be seen: the run fails.)
        for (const word of await makeCard(port, origin, name, recipe)) problems.push(`${name}'s card: ${word}`);
        console.log(`made cards/${name}.jpg`);
      } catch (error) {
        missed.push(name);
        problems.push(`${name}'s card: ${/** @type {Error} */ (error).message}`);
      }
    }
    if (shot.length) console.log(`cards: ${shot.length - missed.length} of ${shot.length} made in ${((performance.now() - started) / 1000).toFixed(1)} s${missed.length ? `; NOT made, their old picture kept: ${missed.join(", ")}` : ""}`);
  });
}

/** A Chromium, headless, on this checkout's website (`serveSite`), for as long as `work` takes. @param {Map<string, string>} own @param {(port: string, origin: string) => Promise<void>} work */
async function browse(own, work) {
  const binary = process.env.CHROMIUM ?? ["/Applications/Chromium.app/Contents/MacOS/Chromium", "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", "/usr/bin/chromium", "/usr/bin/google-chrome"].find(existsSync);
  if (!binary) return void problems.push("No Chromium for --pictures or --icons: set CHROMIUM to one");
  const site = serveSite(own), origin = String(site.url).replace(/\/$/, "");
  const profile = mkdtempSync(join(tmpdir(), "home-pictures-"));
  /** @type {ReturnType<typeof Bun.spawn> | null} */
  let browser = null;
  try {
    browser = Bun.spawn([binary, "--headless=new", "--remote-debugging-port=0", `--user-data-dir=${profile}`, "--hide-scrollbars", "about:blank"], { stderr: "ignore", stdout: "ignore" });
    let port = "";
    for (let tries = 0; !port && tries < 100; tries++) {
      await Bun.sleep(100);
      if (existsSync(join(profile, "DevToolsActivePort"))) port = readFileSync(join(profile, "DevToolsActivePort"), "utf8").split("\n")[0];
    }
    if (!port) return void problems.push("The Chromium for --pictures didn't start");
    await work(port, origin);
  } catch (error) {
    problems.push(`--pictures: ${/** @type {Error} */ (error).message}`);
  } finally {
    browser?.kill();
    await browser?.exited;
    await site.stop(true);
    rmSync(profile, { recursive: true, force: true });
  }
}

/** One page's share card made and written (assets/cards/NAME.jpg): its own screen as it opens, finished by card.js as bitviewd's are.
 * Returns the words of it that break the card's rules (it is written all the same, to be seen). Throws why it isn't made. */
async function makeCard(/** @type {string} */ port, /** @type {string} */ origin, /** @type {string} */ name, /** @type {{ url: string, draws?: string, own?: boolean }} */ recipe) {
  const tab = await screen(port, `${origin}${recipe.url}`, [RECIPE.width, RECIPE.height], RECIPE.density, { card: true });
  try {
    const head = readFileSync(join(SITE, name, "index.html"), "utf8");
    const title = nameIn(/<title>([^<]*)<\/title>/.exec(head)?.[1] ?? "");
    const read = await tab.send("Runtime.evaluate", { expression: `import("/assets/card.js").then((card) => card.finish(${JSON.stringify(recipe)}, ${JSON.stringify(title)}))`, awaitPromise: true, returnByValue: true });
    if (read.exceptionDetails) throw new Error(`its finish failed: ${thrownBy(read.exceptionDetails)}`);
    const { jpeg, own, broken = [] } = read.result.value;
    if (own === false) throw new Error("its page's card style isn't on (no --card: own under [data-card]), so it would be the plain crop: not made");
    if (!own && "draws" in recipe && !String(jpeg).startsWith("data:image/jpeg;base64,")) throw new Error(`wasn't drawn: it isn't a JPEG (${String(jpeg).slice(0, 32)})`);
    const data = jpeg ? jpeg.slice(jpeg.indexOf(",") + 1) : (await tab.send("Page.captureScreenshot", { format: "jpeg", quality: RECIPE.quality, clip: { x: 0, y: 0, width: RECIPE.width, height: RECIPE.height, scale: 1 / RECIPE.density } })).data;
    const file = join(SITE, "assets", "cards", `${name}.jpg`);
    mkdirSync(dirname(file), { recursive: true });
    writeFileSync(file, Buffer.from(data, "base64"));
    return broken;
  } finally {
    await tab.close();
  }
}

/** An app's pictures on Home, drawn by its page's own code, by day and by night: upright and wide, each still whole and light (`first`), the upright one twice as sharp too, and what the page lays over them by a figure (`over`). Their ground is the page's. */
async function makeOwn(/** @type {string} */ port, /** @type {string} */ origin, /** @type {string} */ app) {
  const head = readFileSync(join(SITE, app, "index.html"), "utf8"), { sun, over } = /** @type {any} */ (OWN)[app];
  const SHAPES = [["tall", { width: 800, height: 1200, sun: sun.tall, rays: 0 }, [1, 2]], ["wide", { width: 1280, height: 720, sun: sun.wide, rays: 0 }, [1]], ...over];
  await Promise.all([["light", false], ["dark", true]].map(async ([look, night]) => {
    const ground = tags(head, "meta").find((tag) => tag.name === "theme-color" && tag.media?.includes(String(look)))?.content;
    if (!ground) throw new Error(`/${app}/: no theme-color for ${look}, which is the ground of its picture on Home`);
    const tab = await screen(port, `${origin}/_pictures/${app}.html`, [64, 64], 1);
    try {
      for (const [shape, of, sizes] of SHAPES) for (const sharp of sizes) {
        const { exceptionDetails, result } = await tab.send("Runtime.evaluate", { expression: `drawing(${JSON.stringify({ ...of, sharp, night, ground })}).toDataURL("image/png")`, returnByValue: true });
        if (exceptionDetails) throw new Error(`${app}'s picture: ${thrownBy(exceptionDetails)}`);
        const png = Buffer.from(result.value.slice(result.value.indexOf(",") + 1), "base64"), keep = async (/** @type {string} */ name, /** @type {number} */ quality) => { await Bun.write(join(HOME, "posters", `${app}-${name}.webp`), await new Bun.Image(png).webp({ quality }).bytes()); };
        await keep(`${shape}-${look}${sharp > 1 ? "-sharp" : ""}`, 86);
        if (sharp === 1 && shape in sun) await keep(`first-${shape}-${look}`, 30);
      }
    } finally {
      await tab.close();
    }
  }));
  console.log(`made ${app}'s pictures on Home`);
}

/** An ICO of PNGs, one a size (each square): its header, a directory entry each (256 px said as 0), then the PNGs. */
function ico(/** @type {number[]} */ sizes, /** @type {Buffer[]} */ pngs) {
  const head = Buffer.alloc(6 + 16 * pngs.length);
  head.writeUInt16LE(1, 2);
  head.writeUInt16LE(pngs.length, 4);
  let offset = head.length;
  pngs.forEach((png, i) => {
    const at = 6 + 16 * i;
    head.writeUInt8(sizes[i] % 256, at);
    head.writeUInt8(sizes[i] % 256, at + 1);
    head.writeUInt16LE(1, at + 4);
    head.writeUInt16LE(32, at + 6);
    head.writeUInt32LE(png.length, at + 8);
    head.writeUInt32LE(offset, at + 12);
    offset += png.length;
  });
  return Buffer.concat([head, ...pngs]);
}

/** What a page threw, as the inspector says it (`Runtime.exceptionThrown`, or a failed evaluate): its description, or the value thrown if it
 * wasn't an Error, and where. */
function thrownBy(/** @type {{ exception?: { description?: string, value?: unknown }, text: string, url?: string, lineNumber?: number }} */ { exception, text, url, lineNumber }) {
  return `${exception?.description ?? (exception && "value" in exception ? JSON.stringify(exception.value) : text)}${url ? ` (${url}:${(lineNumber ?? 0) + 1})` : ""}`;
}

/** A promise that rejects with what `error` makes after `ms`; its timer holds nothing open (a pending Bun.sleep keeps a finished run alive for its whole length). */
function giveUp(/** @type {number} */ ms, /** @type {() => Error} */ error) {
  return new Promise((_, no) => setTimeout(() => no(error()), ms).unref());
}

/** A page in a new tab, as a phone-free desk sees it, dark, less motion. Handed
 * over as it's drawn, a frame later: loaded, then its root without `data-drawing` (which a page that builds after it
 * loads has from its markup until all it shows is final, as the network's quiet doesn't see what a worker reads or a
 * page computes; one without it is drawn as it loads), then its fonts in. One not there after a minute, or five seconds after it threw, fails, loudly, with what it threw. */
async function screen(/** @type {string} */ port, /** @type {string} */ url, /** @type {number[]} */ [width, height], /** @type {number} */ density, /** @type {{ card?: boolean }} */ { card = false } = {}) {
  const target = await (await fetch(`http://127.0.0.1:${port}/json/new?about:blank`, { method: "PUT" })).json();
  const ws = new WebSocket(target.webSocketDebuggerUrl);
  const close = () => (ws.close(), fetch(`http://127.0.0.1:${port}/json/close/${target.id}`));
  // (A target made is closed again if anything after it fails: the browser keeps no tab of a failed run.)
  try {
    const deadline = (/** @type {Promise<any>} */ promise, /** @type {string} */ what, ms = 30_000) => Promise.race([promise, giveUp(ms, () => new Error(`${what}: no answer in ${ms / 1000} s`))]);
    await deadline(new Promise((ok, no) => (ws.addEventListener("open", ok, { once: true }), ws.addEventListener("error", () => no(new Error("its inspector refused")), { once: true }))), "its inspector");
    let id = 0;
    /** Each command waiting: its answer's and its failure's. @type {Map<number, [(value: any) => void, (error: Error) => void]>} */
    const waiting = new Map();
    const loaded = Promise.withResolvers(), crashed = Promise.withResolvers();
    /** What the page threw, uncaught, as it built (a section's draw that throws leaves its page never drawn). @type {string[]} */
    const thrown = [];
    ws.addEventListener("message", (event) => {
      const message = JSON.parse(String(event.data)), pending = message.id && waiting.get(message.id);
      if (message.method === "Page.loadEventFired") loaded.resolve(undefined);
      if (message.method === "Runtime.exceptionThrown") {
        thrown.push(thrownBy(message.params.exceptionDetails).split("\n")[0]);
        crashed.resolve(undefined);
      }
      if (!pending) return;
      waiting.delete(message.id);
      if (message.error) pending[1](new Error(message.error.message));
      else pending[0](message.result ?? {});
    });
    ws.addEventListener("close", () => {
      for (const [, [, no]] of waiting) no(new Error(`${url}: its inspector closed`));
      waiting.clear();
    });
    const send = (/** @type {string} */ method, params = {}, ms = 30_000) => deadline(new Promise((ok, no) => {
      waiting.set(++id, [ok, no]);
      ws.send(JSON.stringify({ id, method, params }));
    }), method, ms);
    await send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: density, mobile: false });
    await send("Emulation.setTimezoneOverride", { timezoneId: "UTC" });
    await send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: card ? RECIPE.theme : "dark" }, { name: "prefers-reduced-motion", value: "reduce" }] });
    await send("Page.enable");
    await send("Runtime.enable");
    // (A card: data-card on its root as the parser makes it, before the page's first script or paint.)
    if (card) await send("Page.addScriptToEvaluateOnNewDocument", { source: RECIPE.mark });
    const went = await send("Page.navigate", { url });
    if (went.errorText) throw new Error(`${url}: ${went.errorText}`);
    // (Drawn within DRAW_LIMIT, or said why not: a page that threw has DRAW_GRACE, from its load, to draw anyway, then is named with what it threw.)
    let stage = "load";
    const why = (/** @type {string} */ what) => new Error(`${url}: ${what}${thrown.length ? `; its page threw: ${thrown[0]}${thrown.length > 1 ? ` (and ${thrown.length - 1} more)` : ""}` : ""}`);
    const drawn = await Promise.race([
      loaded.promise.then(() => (stage = "draw", send("Runtime.evaluate", { awaitPromise: true, returnByValue: true, expression: `import("/assets/card.js").then((card) => card.drawn())` }, DRAW_LIMIT + 1000))),
      giveUp(DRAW_LIMIT, () => why(`not drawn in ${DRAW_LIMIT / 1000} s (${stage === "load" ? "its load never finished" : "its drawn check never finished"})`)),
      Promise.all([loaded.promise, crashed.promise]).then(() => giveUp(DRAW_GRACE, () => why(`not drawn ${DRAW_GRACE / 1000} s after it threw`))),
    ]);
    if (drawn.exceptionDetails) throw why(`its drawn check failed: ${thrownBy(drawn.exceptionDetails)}`);
    return { send, close };
  } catch (error) {
    await close().catch(() => {});
    throw error;
  }
}
