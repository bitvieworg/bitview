// @ts-check
// One app's turn in a place: its picture, then its film, as soon as that is there, whose last moment stands until the turn is up. The filling of a pill, where there is one, is the turn's clock: while the turn runs, it stands only for a film that doesn't when it should.
import { tab } from "./store.js";

/** How long a picture stands at least before its film; from when on the pill waits for a film that is late; how long a picture stands where there is no film; how long a late film is waited for; how fast a turn ends when nothing more comes (ms). */
const SOON = 1500, PICTURE = 4000, ALONE = 6000, PATIENCE = 2000, RUSH = 300;
/** Each film by its app, its seconds: one that can't be had is taken out. @type {Map<string, number>} */
const films = new Map([.../** @type {NodeListOf<HTMLElement>} */ (document.querySelectorAll("[data-film]"))].map(({ dataset: { app, film } }) => [String(app), Number(film)]));
/** What an app's film goes by: another light or another shape is another film. */
export const night = matchMedia("(prefers-color-scheme: dark)"), broad = matchMedia("(min-aspect-ratio: 1.2)");
/** (Who saves data gets pictures; so does a phone saving its battery, which refuses the first film.) */
let refused = /** @type {any} */ (navigator).connection?.saveData === true;
export const filmed = (/** @type {string} */ app) => !refused && films.has(app);

/**
 * An app's film in its place, loading. It is a `.bin`, so it is read whole and named a film here. Where it isn't there its
 * picture stands, and it isn't asked for again. (Its picture has seconds to stand, and the posters below have none: they come first; and so does the page's first screen, `first`.) @param {HTMLElement} pic @param {string} app @param {Promise<any>} first
 */
function load(pic, app, first) {
  const both = /** @type {any} */ (pic.querySelector("template")).content.querySelector("[media*=dark]"), name = import.meta.resolve(`/assets/home/films/${app}-${broad.matches ? "wide" : "tall"}${!both ? "" : night.matches ? "-dark" : "-light"}.bin`), there = pic.querySelector("video");
  if (there?.dataset.film === name) return there;
  unload(pic);
  const video = Object.assign(document.createElement("video"), { muted: true, playsInline: true, preload: "auto", disableRemotePlayback: true }), left = new AbortController();
  video.dataset.film = name;
  video.addEventListener("left", () => left.abort());
  pic.append(video);
  first.then(() => fetch(name, { signal: left.signal, priority: "low" })).then((answer) => {
    if (!answer.ok) throw new Error(`${name}: ${answer.status}`);
    return answer.arrayBuffer();
  }).then((bytes) => { video.src = URL.createObjectURL(new Blob([bytes], { type: "video/mp4" })); }).catch(() => {
    if (left.signal.aborted) return;
    films.delete(app);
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
 * picture --SOON--> soon: the film begins once it is there --PICTURE--> film: it runs, or is waited for --the pill is full--> over
 * @param {HTMLElement} pic @param {string} app @param {{ pill?: HTMLElement, over: () => void, stands: Promise<any> }} on `over`: its time is up; `stands`: the page's first screen does
 * @returns {{ run: (is: boolean) => void, end: () => void }} it stands until it is run, and only then asks for its film. What ended stands on its last frame
 */
export function turn(pic, app, { pill, over, stands }) {
  const has = filmed(app), heard = new AbortController(), whole = has ? PICTURE + Number(films.get(app)) * 1000 : ALONE;
  const clock = (/** @type {number} */ ms) => new Animation(new KeyframeEffect(null, null, ms));
  const fill = pill ? pill.animate({ translate: ["-100%", "0"] }, { duration: whole, fill: "both" }) : clock(whole);
  let phase = /** @type {"picture" | "soon" | "film" | "over"} */ ("picture"), next = /** @type {Animation | null} */ (null), runs = false, on = false, patience = 0, film = /** @type {HTMLVideoElement | null} */ (null);
  fill.pause();
  if (!has) unload(pic); // (its picture is another one now, and that one has no film)
  pic.querySelector("video")?.classList.remove("in");

  const until = (/** @type {number} */ ms, /** @type {typeof phase} */ then) => { next = clock(ms); next.onfinish = () => { next = null; phase = then; if (then === "soon") until(PICTURE - SOON, "film"); go(); }; };
  if (has) until(SOON, "soon");
  /** The pill, and what comes next by the clock. */
  const time = (/** @type {"play" | "pause"} */ does) => { fill[does](); next?.[does](); };
  const waits = () => { time("pause"); clearTimeout(patience); patience = setTimeout(rush, PATIENCE); };
  /** Nothing more comes: its pill fills up, and that is its end. (Not before the picture has had its time.) */
  function rush() { if (phase === "film") (fill.playbackRate = Math.max(1, (whole - Number(fill.currentTime)) / RUSH)), fill.play(); }
  function go() {
    clearTimeout(patience);
    if (phase === "over") return;
    if (!runs) return time("pause"), film?.pause();
    if (has) film ??= fetched();
    if (phase === "film" && !on) { if (!filmed(app)) return rush(); waits(); } else time("play");
    if (phase !== "picture" && film?.src && !film.ended) film.play().catch((error) => {
      if (error.name === "AbortError") return; // (paused before it began)
      refused ||= error.name === "NotAllowedError";
      rush();
    });
  }
  fill.onfinish = () => { phase = "over"; over(); };
  function fetched() {
    const film = load(pic, app, stands), hear = (/** @type {string} */ what, /** @type {() => void} */ then) => film.addEventListener(what, () => { if (phase === "soon" || phase === "film") then(); }, { signal: heard.signal });
    if (film.currentTime) film.currentTime = 0;
    hear("playing", () => {
      if (film.paused) return;
      on = true; clearTimeout(patience);
      time("play");
      film.requestVideoFrameCallback(() => film.classList.add("in"));
    });
    hear("loadstart", go); // (its bytes came after its first moment)
    hear("waiting", () => { if (film.paused) return; on = false; if (phase === "film") waits(); });
    hear("error", () => { on = false; rush(); });
    return film;
  }
  return {
    run(is) { runs = is; pic.classList.toggle("pours", is); go(); },
    end() { pic.classList.remove("pours"); clearTimeout(patience); heard.abort(); phase = "over"; for (const it of [fill, next]) if (it) (it.onfinish = null), it.cancel(); film?.pause(); },
  };
}
/**
 * What runs here by itself, until the tab is closed: "all", or "none": paused, as it begins for who asked for less movement.
 * @type {{ is: "all" | "none" }}
 */
export const wanted = {
  get is() { return /** @type {any} */ (tab.get("moves")) ?? (matchMedia("(prefers-reduced-motion: reduce)").matches ? "none" : "all"); },
  set is(is) { tab.set("moves", is); },
};
/** The button's sign and its name: what it will do. @param {HTMLElement} button @param {boolean} runs */
export function say(button, runs) { button.ariaLabel = runs ? "Pause" : "Play"; button.classList.toggle("stands", !runs); }
