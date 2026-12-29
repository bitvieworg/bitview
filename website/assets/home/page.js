// @ts-check
// What the big place on top of Home and the cards show, and what is drawn on them from a figure. (Which apps stand on top, and the HTML of it: scripts/home-big.mjs.)
/** The apps on top, in today's order (scripts/home-day.js). */
export const BIG = [...(globalThis.document?.querySelectorAll(".scene") ?? [])].map((it) => String(/** @type {HTMLElement} */ (it).dataset.app));
/** Those with a picture for each of several answers: which, by the last of what was read for its sentence (one not named here is called as that itself). @type {Record<string, Record<string, string>>} */
const VIEWS = { never: {}, globe: { China: "globe-china", America: "globe-america" }, "gain-loss": {} };

/** What moves on a picture (its own modules) is asked for with the first one that could, never with the page: it stood in the first picture's way. */
const lives = (/** @type {(it: typeof import("./living.js")) => unknown} */ then) => import("./living.js").then(then).catch((error) => console.warn("The pictures stand still:", error));
export const enliven = (/** @type {HTMLElement} */ place) => lives((it) => it.enliven(place));
/** The page's Pause: what moves in the rows stands too. */
export const pause = (/** @type {boolean} */ is) => lives((it) => it.pause(is));

/** What was read for an app's sentence, for the picture that goes by it (home.js). @type {Map<string, any[] | null>} */
export const got = new Map();
/** What an app's picture is called on a day with these figures; without any, as its app. @param {string} app @param {any[] | null | undefined} its */
export const called = (app, its) => { const views = VIEWS[app]; return views && its ? views[its.at(-1)] ?? its.at(-1) : app; };
/** The name of an app's picture and film, on its card. The build wrote on the card which there are (`data-views`) and which one stands (`data-view`): it goes on standing until the figures are known, and where theirs isn't drawn yet. */
export function view(/** @type {string} */ app) {
  const card = VIEWS[app] && /** @type {HTMLElement} */ (document.querySelector(`.p[data-app="${app}"]`)).dataset;
  if (!card) return app;
  const name = got.has(app) ? called(app, got.get(app)) : "";
  return card.views?.split(" ").includes(name) ? name : card.view ?? app;
}

/** The minutes in the sun, as its page has them, and as many rays (home.css, --min). (Not known yet: it stands alone.) */
const counted = () => { const [, n, unit = ""] = String(got.get("any-second-now")?.[0] ?? "").match(/(\d+|minute)(.*)/) ?? []; document.documentElement.style.setProperty("--min", String(+n || "")); return !n ? "" : `${n === "minute" ? "<span>under</span>" : ""}<b>${n === "minute" ? 1 : n}</b><span>min since the</span><span>last block</span>`; };
/** The three groups that made the most of the week's bitcoin, each in its stack's colour: name and share, the largest first. @param {any[] | null | undefined} its */
export const pins = (its) => (its?.[2] ?? []).map((/** @type {[string, string]} */ [name, part]) => `<i>${name}<b>${part}</b></i>`).join("");
/** A figure has come: what is drawn from it. */
export const draw = (/** @type {HTMLElement} */ it) => { const app = it.dataset.drawn; if (app === "trail") it.style.cssText = got.get("trail")?.at(-1); else it.innerHTML = app === "miners" ? pins(got.get("miners")) : counted(); };
/**
 * An app's whole picture, out of its scene's template. Where the light one stands with which the page opened, it comes once it is here: until then it isn't in the page, where a tap would take it for the picture (grow.js). One that can't come leaves the light one.
 * @param {HTMLElement} pic
 */
export async function whole(pic) {
  const light = pic.querySelector("picture"), it = /** @type {HTMLElement} */ (document.importNode(/** @type {any} */ (pic.querySelector("template")).content.lastElementChild, true)), img = /** @type {HTMLImageElement} */ (it.querySelector("img"));
  if (!light) return pic.prepend(it);
  try { await img.decode(); } catch { return; }
  light.after(it);
  enliven(pic); // (what moves goes by the whole one's name)
  img.offsetWidth; // (Laid out unseen first, so it fades in.)
  img.classList.add("in");
  await Promise.allSettled(img.getAnimations().map((it) => it.finished)); // (Not by a clock: a phone with much to do begins to fade late, and nothing stood there.)
  light.remove();
}
