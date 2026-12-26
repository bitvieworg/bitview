// @ts-check
// One app's turn in a place: its picture for a few seconds, then its film. One clock tells all of it, the filling of a pill where there is one; the film follows
// that clock and the clock waits for the film, so there is no second one to disagree.
import { tab } from "./store.js";
import { PLACES, both, file, view } from "./page.js";

/** How long a picture stands before its film, and where there is no film; how long a late film is waited for; how fast a turn ends when nothing more comes (ms). */
export const PICTURE = 4000, RUSH = 300;
const ALONE = 6000, PATIENCE = 2000;
/** How long a poster that lives has (living.js), in ms: Never one round of its water and a little. @type {Record<string, number>} */
const LIVES = { never: 10000 };
/** Each film by its picture's name (`view`), its seconds: one that can't be had is taken out. @type {Map<string, number>} */
const films = new Map(Object.entries(PLACES).flatMap(([app, { film, views }]) => (film ? (views ? Object.values(views) : [app]).map((name) => /** @type {[string, number]} */ ([name, film])) : [])));
/** What an app's film goes by: another light or another shape is another film. */
export const night = matchMedia("(prefers-color-scheme: dark)"), broad = matchMedia("(min-aspect-ratio: 1.2)");
/** (Who saves data gets pictures; so does a phone saving its battery, which refuses the first film.) */
let refused = /** @type {any} */ (navigator).connection?.saveData === true;
export const filmed = (/** @type {string} */ app) => !refused && films.has(view(app));

/**
 * An app's film in its place, loading. It is a `.bin`, so it is read whole and named a film here. Where it isn't there its
 * picture stands, and it isn't asked for again. (Its picture has seconds to stand, and the posters below have none: they come first.) @param {HTMLElement} pic @param {string} app
 */
function load(pic, app) {
  const its = view(app), name = file(`/assets/home/films/${its}-${broad.matches ? "wide" : "tall"}${!both(app) ? "" : night.matches ? "-dark" : "-light"}.bin`), there = pic.querySelector("video");
  if (there?.dataset.film === name) return there;
  unload(pic);
  const video = Object.assign(document.createElement("video"), { muted: true, playsInline: true, preload: "auto", disableRemotePlayback: true }), left = new AbortController();
  video.dataset.film = name;
  video.addEventListener("left", () => left.abort());
  pic.append(video);
  fetch(name, { signal: left.signal, priority: "low" }).then((answer) => {
    if (!answer.ok) throw new Error(`${name}: ${answer.status}`);
    return answer.arrayBuffer();
  }).then((bytes) => { video.src = URL.createObjectURL(new Blob([bytes], { type: "video/mp4" })); }).catch(() => {
    if (left.signal.aborted) return;
    films.delete(its);
    video.dispatchEvent(new Event("error"));
  });
  return video;
}
/** A film out of sight gives its memory back. @param {HTMLElement} pic */
export function unload(pic) {
  const video = pic.querySelector("video");
  if (!video) return;
  video.dispatchEvent(new Event("left"));
  URL.revokeObjectURL(video.src);
  video.removeAttribute("src"), video.load(), video.remove();
}

/**
 * @param {HTMLElement} pic @param {string} app @param {{ picture?: number, pill?: HTMLElement, over: () => void }} on `over`: its time is up
 * @returns {{ run: (is: boolean) => void, end: () => void }} it stands until it is run, and only then asks for its film: the picture's time is the film's to come in. What ended stands on its last frame
 */
export function turn(pic, app, { picture = PICTURE, pill, over }) {
  const has = filmed(app), heard = new AbortController(), whole = has ? picture + Number(films.get(view(app))) * 1000 : LIVES[app] ?? ALONE;
  const clock = (/** @type {number} */ ms) => new Animation(new KeyframeEffect(null, null, ms));
  const fill = pill ? pill.animate({ translate: ["-100%", "0"] }, { duration: whole, fill: "both" }) : clock(whole), first = has ? clock(picture) : null;
  let phase = /** @type {"picture" | "film" | "over"} */ ("picture"), runs = false, patience = 0, film = /** @type {HTMLVideoElement | null} */ (null);
  fill.pause();
  if (!has) unload(pic); // (its picture is another one now, and that one has no film)
  pic.querySelector("video")?.classList.remove("in");

  const late = () => { clearTimeout(patience); patience = setTimeout(rush, PATIENCE); };
  /** Nothing more comes: its pill fills up, and that is its end. */
  function rush() { (fill.playbackRate = Math.max(1, (whole - Number(fill.currentTime)) / RUSH)), fill.play(); }
  function go() {
    clearTimeout(patience);
    if (phase === "over") return;
    if (!runs) return fill.pause(), first?.pause(), film?.pause();
    if (has) film ??= fetched();
    if (phase === "picture") return fill.play(), first?.play();
    if (!filmed(app)) return rush();
    fill.pause();
    late();
    if (film?.src) film.play().catch((error) => {
      if (error.name === "AbortError") return; // (paused before it began)
      refused ||= error.name === "NotAllowedError";
      rush();
    });
  }
  fill.onfinish = () => { phase = "over"; over(); };
  if (first) first.onfinish = () => { phase = "film"; go(); };
  function fetched() {
    const film = load(pic, app), hear = (/** @type {string} */ what, /** @type {() => void} */ then) => film.addEventListener(what, () => { if (phase === "film") then(); }, { signal: heard.signal });
    if (film.currentTime) film.currentTime = 0;
    hear("playing", () => {
      if (film.paused) return;
      clearTimeout(patience);
      fill.currentTime = picture + film.currentTime * 1000;
      fill.play();
      film.requestVideoFrameCallback(() => film.classList.add("in"));
    });
    hear("loadstart", go); // (its bytes came after the picture's time was up)
    hear("waiting", () => { if (!film.paused) fill.pause(), late(); });
    hear("ended", () => fill.finish());
    hear("error", rush);
    return film;
  }
  return {
    run(is) { runs = is; pic.classList.toggle("pours", is); go(); },
    end() { pic.classList.remove("pours"); clearTimeout(patience); heard.abort(); phase = "over"; for (const it of [fill, first]) if (it) (it.onfinish = null), it.cancel(); film?.pause(); },
  };
}
/**
 * What runs here by itself, until the tab is closed: "all"; "one", once the top has been touched: the app one has come to, and none comes after it; "none": paused, as it begins for who asked for less movement.
 * @type {{ is: "all" | "one" | "none" }}
 */
export const wanted = {
  get is() { return /** @type {any} */ (tab.get("moves")) ?? (matchMedia("(prefers-reduced-motion: reduce)").matches ? "none" : "all"); },
  set is(is) { tab.set("moves", is); },
};
/** The button's sign and its name: what it will do. @param {HTMLElement} button @param {boolean} runs */
export function say(button, runs) { button.ariaLabel = runs ? "Pause" : "Play"; button.classList.toggle("stands", !runs); }
