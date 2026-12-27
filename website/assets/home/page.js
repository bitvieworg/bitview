// @ts-check
// What the big place on top of Home shows, in its order, and the HTML of it. scripts/home.mjs writes it into the page, so it is there before any script; hero.js brings each next picture.
/** An app's place: `sky` the colour its picture begins with and `foot` the one it ends in, by day and by night where it has a picture for each;
 * `glow` its light on the page under it; `film` how many seconds its film runs; `says` what stands under its name where the picture itself shows the figure;
 * `shapes` which of its posters stand on which screen (`posters/NAME-SHAPE.webp`), where it isn't as the others' (`SHAPES`). */
/** @typedef {{ sky?: string[], foot: string[], glow: string[], film?: number, says?: string, shapes?: [media: string, shape: string, sharp?: string][] }} Place */
const WIDE = "(min-aspect-ratio: 1.2)", SHARP = "(min-width: 600px) and (min-resolution: 2dppx)";
/** Upright or wide, and twice as sharp on a large upright screen with the points for it (a tablet, a phone unfolded). @type {[media: string, shape: string, sharp?: string][]} */
const SHAPES = [[WIDE, "wide"], [SHARP, "tall", "-sharp"], ["", "tall"]];
/** The first of PLACES opens the page with a light copy of its picture, whole and framed as the picture itself (`posters/NAME-first-SHAPE.webp`: 1600 points across, or 800, at quality 30; never an AVIF, which an iPhone in Lockdown Mode doesn't show),
 * which `sharpen` replaces. @type {[media: string, shape: string][]} */
const FIRST = [[WIDE, "wide"], ["", "tall"]];
/** (No two alike in colour one after the other. None of the ten that stand right under it (scripts/home-top.json); nor Globe nor Gain and loss, each large in the rows; nor Never, which is there for fun.) @type {Record<string, Place>} */
export const PLACES = {
  lost: { foot: ["#e6dfd0", "#0c0a09"], glow: ["#cfc4ae", "#3a332c"] },
  "any-second-now": { sky: ["#2b1514"], foot: ["#08070b"], glow: ["#f2cf9c", "#6b3d17"], film: 8, says: "A new block comes about every 10 minutes" },
  satoshi: { foot: ["#f3f4f6", "#07080a"], glow: ["#d8d3c8", "#4a4034"], film: 8 },
  hourglass: { sky: ["#2a6cbf", "#1a2234"], foot: ["#d9e7fb", "#1a2235"], glow: ["#9cc4f5", "#2b3f70"], shapes: SHAPES.slice(1) },
  oops: { foot: ["#9dbbb0", "#12241f"], glow: ["#9dbbb0", "#1f4a3e"] },
};
export const BIG = Object.keys(PLACES);
/** Those with a picture for each of several answers: which, by the last of what was read for its sentence (one not named here is called as that itself). @type {Record<string, Record<string, string>>} */
const VIEWS = { never: {}, globe: { China: "globe-china", America: "globe-america" }, "gain-loss": {} };

/** What moves on a picture (its own modules) is asked for with the first one that could, never with the page: it stood in the first picture's way. */
const lives = (/** @type {(it: typeof import("./living.js")) => unknown} */ then) => import("./living.js").then(then).catch((error) => console.warn("The pictures stand still:", error));
export const enliven = (/** @type {HTMLElement} */ place) => lives((it) => it.enliven(place));
/** The page's Pause: what moves in the rows stands too. */
export const pause = (/** @type {boolean} */ is) => lives((it) => it.pause(is));

/** What was read for an app's sentence, for the picture that goes by it (home.js). @type {Map<string, any[] | null>} */
export const got = new Map();
/** The first picture's addresses as the server wrote them, a version in each: asked for at another it would come twice. @type {Map<string, string>} */
const written = new Map([...(globalThis.document?.querySelectorAll(".pic [srcset], .pic [src]") ?? [])].map((it) => { const at = it.getAttribute("srcset") ?? it.getAttribute("src") ?? ""; return [at.replace(/\?.*$/, ""), at]; }));
/** One of the site's files: as the page names it, or, from a script, at this release's own address. */
export const file = (/** @type {string} */ path) => written.get(path) ?? (globalThis.document ? import.meta.resolve(path) : path);
const grounds = (/** @type {string} */ app, where = "foot") => /** @type {string[]} */ (/** @type {any} */ (PLACES[app])[where] ?? PLACES[app].foot);
/** The top of its picture by day and by night: what a phone shows behind its clock. */
export const sky = (/** @type {string} */ app) => { const [day, night = day] = grounds(app, "sky"); return `light-dark(${day}, ${night})`; };
const dark = (/** @type {string} */ hex) => [1, 3, 5].reduce((sum, i, k) => sum + parseInt(hex.slice(i, i + 2), 16) * [0.21, 0.72, 0.07][k], 0) < 128;
/** Its foot is dark by day too: the words on it are white. */
export const own = (/** @type {string} */ app) => dark(grounds(app)[0]);
/** It has a picture for day and one for night. */
export const both = (/** @type {string} */ app) => grounds(app).length > 1;
/** What an app's picture is called on a day with these figures; without any, as its app. @param {string} app @param {any[] | null | undefined} its */
export const called = (app, its) => { const views = VIEWS[app]; return views && its ? views[its.at(-1)] ?? its.at(-1) : app; };
/** The name of an app's picture and film, on its card and in the big place. The build wrote on the card which there are (`data-views`) and which one stands (`data-view`): it goes on standing until the figures are known, and where theirs isn't drawn yet. */
export function view(/** @type {string} */ app) {
  const card = VIEWS[app] && /** @type {HTMLElement} */ (document.querySelector(`.p[data-app="${app}"]`)).dataset;
  if (!card) return app;
  const name = got.has(app) ? called(app, got.get(app)) : "";
  return card.views?.split(" ").includes(name) ? name : card.view ?? app;
}

/** The minutes in the eclipse, as its page has them. (Not known yet: the eclipse stands alone.) */
const counted = () => { const [, n, unit = ""] = String(got.get("any-second-now")?.[0] ?? "").match(/(\d+|minute)(.*)/) ?? []; return !n ? "" : `${n === "minute" ? "<span>under</span>" : ""}<b>${n === "minute" ? 1 : n}</b><span>min since the</span><span>last block</span>`; };
/** The three groups that made the most of the week's bitcoin, each in its stack's colour: name and share, the largest first. @param {any[] | null | undefined} its */
export const pins = (its) => (its?.[2] ?? []).map((/** @type {[string, string]} */ [name, part]) => `<i>${name}<b>${part}</b></i>`).join("");
/** A figure has come: what is drawn from it. */
export const draw = (/** @type {HTMLElement} */ it) => { const app = it.dataset.drawn; if (app === "trail") it.style.cssText = got.get("trail")?.at(-1); else it.innerHTML = app === "miners" ? pins(got.get("miners")) : counted(); };
/** An app's big picture, in every shape and light, for the browser to take the screen's. `first`: the light one the page opens with. */
export function still(/** @type {string} */ app, first = false) {
  const looks = !both(app) ? [["", ""]] : [["(prefers-color-scheme: dark)", "-dark"], ["", "-light"]];
  const all = (first ? FIRST : PLACES[app].shapes ?? SHAPES).flatMap(([room, shape, sharp = ""]) => looks.map(([light, look]) => ({ media: [room, light].filter(Boolean).join(" and "), src: `/assets/home/posters/${app}${first ? "-first" : ""}-${shape}${look}${sharp}.webp` }))), last = all.pop();
  return `<picture>${all.map(({ media, src }) => `<source media="${media}" srcset="${file(src)}">`).join("")}<img src="${file(last?.src ?? "")}" alt="" draggable="false"${first ? ' fetchpriority="high"' : ""}></picture>${app === "any-second-now" ? `<p class="disc" data-drawn="any-second-now">${counted()}</p>` : ""}`;
}
/** The light picture the page opened with gives way to the whole one, once that one is here: until then it isn't in the page, where a tap would take it for the picture (grow.js). One that can't come leaves the light one. @param {HTMLElement} pic @param {string} app */
export async function sharpen(pic, app) {
  const old = pic.querySelector("picture"), box = document.createElement("div");
  box.innerHTML = still(app);
  const whole = /** @type {HTMLElement} */ (box.firstElementChild), img = /** @type {HTMLImageElement} */ (whole.querySelector("img"));
  try { await img.decode(); } catch { return; }
  old?.after(whole);
  img.offsetWidth; // (Laid out unseen first, so it fades in.)
  img.classList.add("in");
  setTimeout(() => old?.remove(), 400);
}

export const logo = (tag = "span") => `<${tag} class="brand"${tag === "a" ? ' href="/" aria-label="Bitview"' : ""}><img src="/assets/logo/logo.svg" alt="">Bitview</${tag}><p>Bitcoin’s numbers, drawn</p>`;
const OPENS = '<span class="opens"><svg viewBox="0 0 10 18" aria-hidden="true"><path d="M1.5 1.5 8.5 9l-7 7.5"/></svg></span>';
/** (Each has the logo on it, black or white, whichever its sky asks for: all in one place, so a swipe turns its ink with the picture under it. The first one's picture is here; hero.js brings the others, each a turn ahead.) */
const scene = (/** @type {string} */ app, /** @type {number} */ i) => `<div class="scene${i ? "" : " front drawn"}${own(app) ? " own" : ""}" data-app="${app}" style="--i: ${i}; --glow: light-dark(${PLACES[app].glow}); ${["day", "night"].map((when, k) => { const top = grounds(app, "sky").at(k) ?? grounds(app, "sky")[0]; return `--${when}: ${grounds(app).at(k) ?? grounds(app)[0]}; --${when}-sky: ${top}; --${when}-on: ${dark(top) ? "#fff" : "#0c0d10"}`; }).join("; ")}"><div class="pic">${i ? "" : still(app, true)}</div><div class="top">${logo()}</div></div>`;
/** @param {Record<string, { name: string, title: string, said: string }>} its each app's name, that as a drawing, and its sentence */
export const big = (its) => `<div class="big"><div class="top" aria-hidden="true">${logo()}</div><div class="stage" style="--last: ${BIG.length - 1}" aria-hidden="true">${BIG.map((app, i) => scene(app, i)).join("")}</div><section class="shows" aria-label="Apps">${BIG.map((app) => `<article class="show${own(app) ? " own" : ""}" data-app="${app}"><a class="lead" href="/${app}/" data-opens="${app}"><h2 aria-label="${its[app].name}">${its[app].title}</h2>${OPENS}<p class="value"${PLACES[app].says ? "" : ` data-line="${app}"`}>${PLACES[app].says ?? its[app].said}</p></a></article>`).join("")}</section></div>
<div class="under${own(BIG[0]) ? " own" : ""}"><p class="strip" aria-hidden="true">${BIG.map((_, i) => `<i${i ? "" : ' class="front"'}><b></b></i>`).join("")}</p><button class="runs" aria-label="Pause"><svg viewBox="0 0 18 18" aria-hidden="true"><path class="pause" d="M5.5 2.5v13M12.5 2.5v13"/><path class="play" d="M4.5 2.2 15.5 9 4.5 15.8Z"/></svg></button></div>`;
