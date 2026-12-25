// @ts-check
// What stands on Home, in order, and the HTML of it. scripts/home.mjs writes it into index.html, so the page is there before any script; home.js uses `row` for "Go back to".
import APPS from "./apps.json" with { type: "json" };
import { figures, sentence, unread } from "./lines.js";
import { HILL, PIT } from "/gain-loss/marks.js";

export { APPS };
/** @typedef {keyof typeof APPS} App */
/** The first picture's addresses as the server wrote them, a version in each: asked for at another it would come twice. @type {Map<string, string>} */
const written = new Map([...(globalThis.document?.querySelectorAll(".pic [srcset], .pic [src]") ?? [])].map((it) => { const at = it.getAttribute("srcset") ?? it.getAttribute("src") ?? ""; return [at.replace(/^.*\/home\/|\?.*$/g, ""), at]; }));
/** One of Home's own files: as the page names it, or, from a script, at this release's own address. @param {string} name */
export const file = (name) => written.get(name) ?? (globalThis.document ? import.meta.resolve(`/assets/home/${name}`) : `/assets/home/${name}`);
/** An app's own ground, where its picture ends (`foot`), or what its picture begins with at its top (`sky`, where that is another colour): one for day and one for night when it has a picture for each; else one, dark or pale, and so are the words on it. */
const grounds = (/** @type {App} */ app, where = "foot") => /** @type {string[]} */ ([/** @type {any} */ (APPS[app])[where] ?? APPS[app].foot].flat());
/** The top of its picture by day and by night: what a phone shows behind its clock. @param {App} app */
export const sky = (app, as = (/** @type {string} */ hex) => hex) => { const [day, night = day] = grounds(app, "sky").map(as); return `light-dark(${day}, ${night})`; };
const dark = (/** @type {string} */ hex) => [1, 3, 5].reduce((sum, i, k) => sum + parseInt(hex.slice(i, i + 2), 16) * [0.21, 0.72, 0.07][k], 0) < 128;
/** What dresses an app's place: a class for words on a ground of its own, and the ground. @param {App} app */
export const dressed = (app) => { const [day, night] = grounds(app); return { own: night ? "" : dark(day) ? " own" : " own pale", ground: `--foot: ${night ? `light-dark(${day}, ${night})` : day}` }; };
/** The big place, in its order: a new app comes in second, right after Globe, and the last goes down to its rows. Twelve at most: more would pass in over two minutes, and their pills push the
 * button off a phone. Each has its light on the page under it (`glow`, by day and by night), `hero/NAME-{tall,wide}.webp` (or `-light` and `-dark` of each; but Gain and loss, which is drawn) and `titles/NAME.svg`; and a film,
 * `films/NAME-….bin`, where apps.json says how many seconds it runs. @type {App[]} */
export const BIG = ["globe", "patina", "gain-loss", "oops", "satoshi", "any-second-now", "size", "trail", "hourglass", "pendulum", "exposed", "bedrock"];
/** The subjects, as rows, in their order. An app names its own (apps.json, whose order is the order in every row) and stands in the row of the first, there alone; a card's categories and its related apps come from all of them.
 * `size`: large has two posters across a phone, wide one; small, three, has no words. @type {Record<string, { name: string, line?: string, size: Size }>} */
export const SUBJECTS = {
  value: { name: "price", line: "price", size: "large" },
  answers: { name: "Quick answers", size: "large" },
  mining: { name: "Who makes new bitcoin, and when", size: "wide" },
  history: { name: "Since 2009", size: "large" },
  coins: { name: "Who holds, who spends", size: "large" },
  data: { name: "Dig into the data", size: "wide" },
};
/** How many posters fill a phone's row, and begin to leave it: a row with fewer isn't shown. */
const FILLS = { small: 4, large: 3, wide: 2 };
/** The nearest first: those that share the most subjects, then the rest; as many as fill the widest screen's row. @param {App} app */
export const related = (app) => /** @type {App[]} */ (Object.keys(APPS)).filter((it) => it !== app).map((it) => ({ it, near: APPS[it].subjects.filter((one) => APPS[app].subjects.includes(one)).length })).sort((a, b) => b.near - a.near).slice(0, 8).map(({ it }) => it);
const ROWS = Object.entries(SUBJECTS).map(([subject, row]) => ({ ...row, subject, apps: /** @type {App[]} */ (Object.keys(APPS)).filter((app) => APPS[app].subjects[0] === subject) })).filter(({ size, apps }) => apps.length >= FILLS[size]);
/** @typedef {"small" | "wide" | "large"} Size */

/** The logo and its line, in the ink its place gives it. @param {string} [tag] */
export const logo = (tag = "span") => `<${tag} class="brand"${tag === "a" ? ' href="/" aria-label="Bitview"' : ""}><img src="/assets/logo/logo.svg" alt="">Bitview</${tag}><p>Bitcoin’s numbers, drawn</p>`;
export const CHEVRON = '<svg viewBox="0 0 10 18" aria-hidden="true"><path d="M1.5 1.5 8.5 9l-7 7.5"/></svg>';
export const OPENS = `<span class="opens">${CHEVRON}</span>`;
export const named = (/** @type {App} */ app) => APPS[app].name.replace("The Satoshi ", "");
/** The files of a poster in a row of `of`, by how wide they are (px), and how wide it stands (home.css, `--large-card` and `--wide-card`). */
const FILES = { small: [["small", 400]], large: [["tall-mid", 560], ["tall", 800]], wide: [["wide-mid", 1080], ["wide", 1600]] }, STANDS = { small: "170px", large: "min(44vw, 230px)", wide: "min(88vw, 420px)" };
const picture = (/** @type {App} */ app, /** @type {Size} */ shape, /** @type {number} */ of, first = false) => {
  const files = (/** @type {string} */ of) => `srcset="${FILES[shape].map(([size, wide]) => `${file(`posters/${of}-${size}.webp`)} ${wide}w`).join(", ")}"`, sizes = `sizes="max(${STANDS[shape]}, ${Math.floor(97 / of)}vw)"`;
  const img = `<img ${files(app)} ${sizes} alt="${named(app)}" draggable="false"${first ? "" : ' loading="lazy"'}>`;
  return /** @type {{ day?: boolean }} */ (APPS[app]).day ? `<picture><source media="(prefers-color-scheme: light)" ${files(`${app}-day`)} ${sizes}>${img}</picture>` : img;
};
/** The name of an app's big picture and film: its own, or where they go by what its sentence says (`views`), that one's. Until that is known it is the first's; with nothing to say, its own.
 * @param {App} app @returns {string} */
export const view = (app) => {
  const views = /** @type {{ views?: Record<string, string> }} */ (APPS[app]).views, got = figures(app);
  return views && got !== null ? (got ? views[got[1]] : Object.values(views)[0]) : app;
};
/** Pictures drawn from the very figures their sentence says, so they are true at any hour: how high the hill and how deep the pit, of the larger one (both are as wide, so the larger is the taller), and how far to its side the pendulum hangs (-1 to 1).
 * Until it is known hill and pit are grey and of one size, and the pendulum hangs straight down. (A number new to a picture on the screen moves it there: home.css.) @type {Partial<Record<App, (got: any[]) => string>>} */
const DRAWN = {
  "gain-loss": ([gain, loss]) => { const most = Math.max(gain, loss); return most ? `--gain: ${(gain / most).toFixed(4)}; --loss: ${(loss / most).toFixed(4)}` : ""; },
  pendulum: ([mood]) => `--lean: ${(mood / 50 - 1).toFixed(4)}`,
};
const drawn = (/** @type {string} */ app) => { const got = figures(app); return got ? DRAWN[/** @type {App} */ (app)]?.(got) ?? "" : ""; };
/** The minutes in the eclipse, as its page has them, the same its sentence says. (Not known, or not yet: what everyone asks.) */
const counted = () => { const got = figures("any-second-now"); return got ? `${got[0] ? "" : "<span>under</span>"}<b>${got[0] || 1}</b><span>min since the</span><span>last block</span>` : "<b>?</b>"; };
/** A figure has come: what is drawn from it. @param {HTMLElement} it */
export function draw(it) { const app = it.dataset.drawn ?? ""; it.style.cssText = drawn(app); if (app === "any-second-now") it.innerHTML = counted(); }
/** What lies on an app's picture, or is it. @type {Partial<Record<App, () => string>>} */
const LIVE = {
  "gain-loss": () => `<div class="land" data-drawn="gain-loss" style="${drawn("gain-loss")}"><svg viewBox="-1 -1 2 2" preserveAspectRatio="none"><path class="gain" d="${HILL.d}"/><path class="loss" d="${PIT.d}"/></svg></div>`,
  pendulum: () => `<i class="hang" data-drawn="pendulum" style="${drawn("pendulum")}"></i>`,
  "any-second-now": () => `<p class="disc" data-drawn="any-second-now">${counted()}</p>`,
  // (No film: its page's own falling sand, laid on its picture's neck.)
  hourglass: () => '<i class="sand"><img src="/hourglass/falling.webp" alt=""></i>',
};
/** An app's big picture: upright or wide, by day or by night, as the browser finds the screen; twice as sharp on a large upright one with the points for it (a tablet, a phone unfolded). @param {App} app */
export const still = (app, first = false, name = view(app)) => {
  if (app === "gain-loss") return /** @type {() => string} */ (LIVE[app])();
  const shapes = [["(min-aspect-ratio: 1.2)", "wide", ""], ["(min-width: 600px) and (min-resolution: 2dppx)", "tall", "-sharp"], ["", "tall", ""]], looks = grounds(app)[1] ? [["(prefers-color-scheme: dark)", "-dark"], ["", "-light"]] : [["", ""]];
  const all = shapes.flatMap(([room, shape, sharp]) => looks.map(([light, look]) => ({ media: [room, light].filter(Boolean).join(" and "), src: file(`hero/${name}-${shape}${look}${sharp}.webp`) }))), last = all.pop();
  return `<picture data-view="${name}">${all.map(({ media, src }) => `<source media="${media}" srcset="${src}">`).join("")}<img src="${last?.src}" alt="" draggable="false"${first ? ' fetchpriority="high"' : ""}></picture>${LIVE[app]?.() ?? ""}`;
};
/** The picture there gives way to the one its app's sentence now asks for, once that one is here. @param {HTMLElement} pic @param {App} app @returns {boolean} whether it does */
export function turned(pic, app) {
  const old = pic.querySelector("picture:last-of-type");
  if (!old || /** @type {HTMLElement} */ (old).dataset.view === view(app)) return false;
  old.insertAdjacentHTML("afterend", still(app));
  /** @type {HTMLElement} */ (old.nextElementSibling?.querySelector("img")).addEventListener("load", () => setTimeout(() => old.remove(), 400));
  return true;
}

// (Each has the logo on it, black or white, whichever its sky asks for: all in one place, so a swipe turns its ink with the picture under it.)
// (The first one's picture is here; hero.js brings the others, each a turn ahead.)
const scene = (/** @type {App} */ app, /** @type {number} */ i) => `<div class="scene${i ? "" : " front drawn"}${dressed(app).own}" data-app="${app}" style="--i: ${i}; --glow: light-dark(${/** @type {{ glow?: string[] }} */ (APPS[app]).glow}); ${dressed(app).ground}; --on: ${sky(app, (top) => (dark(top) ? "#fff" : "#0c0d10"))}"><div class="pic">${i ? "" : still(app, true)}</div><div class="top">${logo()}</div></div>`;
/** How many times as wide as it is high a drawing is. */
export const shape = (/** @type {string} */ svg) => { const [, w, h] = /** @type {RegExpMatchArray} */ (svg.match(/viewBox="\S+ \S+ (\S+) (\S+)"/)); return (Number(w) / Number(h)).toFixed(2); };
/** What an app is, in a line with today's figure; pressed, it opens the app's card, and the sign at its end says there is more. @param {App} app @param {"long" | "short"} length */
const words = (app, length) => `<a class="value" href="?about=${app}" data-about="${app}"><span data-line="${app}">${sentence(app, length)}</span>${unread(app, length)}\u00a0<svg class="more" viewBox="0 0 18 18" role="img" aria-label="More about ${named(app)}"><circle cx="9" cy="9" r="7.5"/><path d="M9 8.3v4.4M9 5.4v.1"/></svg></a>`;
const show = (/** @type {App} */ app, /** @type {string} */ art) => `<article class="show${dressed(app).own}" data-app="${app}"><a class="lead" href="/${app}/" data-opens="${app}"><h2 aria-label="${named(app)}">${art.replace("<svg", `<svg style="--shape: ${shape(art)}"`)}</h2>${OPENS}</a>${words(app, "long")}</article>`;
/** (A small one is there to go back to, or beside a card: its picture says it all.) */
const card = (/** @type {App} */ app, /** @type {Size} */ size, /** @type {number} */ of, first = false) => `<li data-app="${app}" style="--still: ${APPS[app].still}"><a class="card" href="/${app}/" data-opens="${app}"><span class="poster"><b aria-hidden="true">${named(app)}</b>${picture(app, size, of, first)}</span></a>${size === "small" ? "" : words(app, size === "wide" ? "long" : "short")}</li>`;
/** A row's name, wherever it is said. @param {{ name: string, line?: string }} row */
export const titled = ({ name, line }) => (line ? sentence(line, "long") : name);
/** A row of posters. @param {{ subject?: string, name: string, line?: string, size: Size, apps: App[] }} row */
export const row = ({ subject = "", name, line, size, apps }) => `<section class="row ${size}"${subject ? ` id="${subject}"` : ""}><h2>${line ? `<span data-line="${line}">${titled({ name, line })}</span>${unread(line, "long")}` : name}</h2><ul style="--of: ${apps.length}">${apps.map((app, i) => card(app, size, apps.length, i < FILLS[size])).join("")}</ul></section>`;

export const PAUSE = '<button class="runs" aria-label="Pause"><svg viewBox="0 0 18 18" aria-hidden="true"><path class="pause" d="M5.5 2.5v13M12.5 2.5v13"/><path class="play" d="M4.5 2.2 15.5 9 4.5 15.8Z"/></svg></button>';
/** @param {Record<string, string>} art each big picture's name as a drawing, in its app's own style */
export const main = (art) => `
  <div class="big"><div class="top" aria-hidden="true">${logo()}</div><div class="stage" style="--last: ${BIG.length - 1}" aria-hidden="true">${BIG.map(scene).join("")}</div><section class="shows" aria-label="Apps">${BIG.map((app) => show(app, art[app])).join("")}</section></div>
  <div class="under"><p class="strip" aria-hidden="true">${BIG.map(() => "<i><b></b></i>").join("")}</p>${PAUSE}</div>
  <div id="again"></div>
${ROWS.map((r) => "  " + row(r)).join("\n")}
`;
