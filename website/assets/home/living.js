// @ts-check
// The big pictures live. `enliven(place)`, once for each: a place is what holds a picture, whatever its size and corners (a card's .p, the top's .pic), in the element that names the app (data-app).
// One thing moves in each. Its first moment is the picture itself, so where nothing may move the picture stands and is whole.
//   it moves while enough of it is on the screen, the page is seen, nobody asked for less movement or pressed Pause (pause) and, in the top, its turn runs (.pours, turn.js)
import { wanted } from "./turn.js";

const less = matchMedia("(prefers-reduced-motion: reduce)");
/** @typedef {{ place: HTMLElement, img: HTMLImageElement, name: string, signal: AbortSignal, lives: (part: number, tell: (moves: boolean) => void) => void }} Poster `name`: its file's, without its width; `signal`: another picture has come, or another app */
const film = () => import("./film.js"), MOVES = /** @type {Record<string, () => Promise<{ default: (it: Poster) => void }>>} */ ({ hourglass: film, never: film, miners: () => import("./harbour.js"), trail: () => import("./wind.js"), studio: () => import("./desk.js") });
let paused = wanted.is === "none"; // (asked for before a reload too)
const told = new EventTarget();
/** The page's own Pause: everything stands where it is, or goes on. @param {boolean} is */
export function pause(is) { paused = is; told.dispatchEvent(new Event("change")); }
/** Nothing that moves asks for a byte before the page has all it needs to stand. */
const stands = new Promise((go) => (document.readyState === "complete" ? go(0) : addEventListener("load", go, { once: true })));

/** The picture that lives in a place, and the end of what moves on it: another picture laid over it lives in its stead. @type {WeakMap<HTMLElement, { img: HTMLImageElement, end: AbortController }>} */
const alive = new WeakMap();
/** @param {HTMLElement} place */
export async function enliven(place) {
  const move = MOVES[/** @type {HTMLElement | null} */ (place.closest("[data-app]"))?.dataset.app ?? ""], img = /** @type {HTMLImageElement | null} */ (place.querySelector("picture:last-of-type img, :scope > img:last-of-type")), was = alive.get(place);
  if (!move || !img || was?.img === img) return;
  was?.end.abort();
  const it = { img, end: new AbortController() };
  alive.set(place, it);
  await Promise.all([stands, near(place)]);
  const { default: begin } = await move();
  let name = "";
  // (Another picture may come, as the window turns or the day ends: what moves on it is laid anew.)
  const dress = async () => {
    try { await img.decode(); } catch { return; } // (turned while it came: the next one's load dresses it)
    const now = /** @type {string} */ (img.currentSrc.split("/").pop()?.replace(/(-\d+)?\.webp.*/, ""));
    if (now === name || alive.get(place) !== it) return;
    name = now; it.end.abort(); it.end = new AbortController(); place.querySelectorAll(".over, .lives").forEach((one) => one.remove());
    const { signal } = it.end;
    begin({ place, img, name, signal, lives: (part, tell) => lives(place, part, tell, signal) });
  };
  img.addEventListener("load", dress); dress();
}
/** When nobody has scrolled for a fifth of a second, and no picture is on its way out or back (grow.js). */
export const rest = () => new Promise((go) => { let last = setTimeout(done, 200); const on = () => { clearTimeout(last); last = setTimeout(done, 200); }; function done() { if (document.querySelector(".grow")) return on(); removeEventListener("scroll", on, true); go(0); } addEventListener("scroll", on, { capture: true, passive: true }); });
/** When a place is within a screen of being seen. @param {Element} place */
const near = (place) => new Promise((go) => { const eye = new IntersectionObserver(([it]) => { if (it.isIntersecting) { eye.disconnect(); go(0); } }, { rootMargin: "100% 100%" }); eye.observe(place); });
/** @param {HTMLElement} place @param {number} part how much of it must show @param {(moves: boolean) => void} tell told each time that changes @param {AbortSignal} signal its end */
function lives(place, part, tell, signal) {
  const turns = place.matches(".pic");
  let shows = false, was = false;
  const look = () => { const is = !signal.aborted && !paused && shows && !document.hidden && !less.matches && (!turns || place.classList.contains("pours")); if (is !== was) tell(was = is); };
  const eye = new IntersectionObserver((all) => { shows = all[all.length - 1].intersectionRatio >= part; look(); }, { threshold: [0, part] }), turn = new MutationObserver(look);
  eye.observe(place); if (turns) turn.observe(place, { attributeFilter: ["class"] });
  document.addEventListener("visibilitychange", look, { signal }); for (const it of [less, told]) it.addEventListener("change", look, { signal });
  signal.addEventListener("abort", () => { eye.disconnect(); turn.disconnect(); look(); });
}

/**
 * Lays `what` over a part of a poster's picture, wherever its place cuts it: it reads the picture's own object-fit: cover and object-position. (In a shadow, so no page's rules for pictures and films reach it.)
 * @param {{ img: HTMLImageElement, signal?: AbortSignal }} it @param {number[]} size the picture's, in the points the part is told in @param {number[]} box the part: x, y, width, height @param {HTMLElement} what @param {(k: number) => void} [seated] told how large one of those points is on the page, each time that changes
 */
export function over({ img, signal }, [W, H], [x, y, w, h], what, seated) {
  const frame = document.createElement("span"), cut = document.createElement("div");
  frame.className = "over"; /** @type {any} */ (frame).takes = [x / W, y / H, w / W, h / H]; cut.style.cssText = "position:absolute;overflow:hidden"; what.style.cssText += ";position:absolute;display:block";
  frame.style.cssText = "position:absolute;inset:0;pointer-events:none"; frame.attachShadow({ mode: "open" }).append(cut); cut.append(what); (img.closest("picture") ?? img).after(frame);
  const seat = () => {
    const w0 = img.offsetWidth, h0 = img.offsetHeight, k = Math.max(w0 / W, h0 / H), its = getComputedStyle(img), [px, py] = its.objectPosition.split(" ").map((v) => parseFloat(v) / 100);
    if (!w0) return; // (put away for a moment, as the page turns)
    cut.style.cssText += `;left:${img.offsetLeft}px;top:${img.offsetTop}px;width:${w0}px;height:${h0}px;mask:${its.mask}`; // (it fades where its picture does)
    what.style.cssText += `;left:${(w0 - W * k) * px + x * k}px;top:${(h0 - H * k) * py + y * k}px;width:${w * k}px;height:${h * k}px`;
    seated?.(k);
  };
  const sized = new ResizeObserver(seat); sized.observe(img); seat();
  signal?.addEventListener("abort", () => sized.disconnect());
  return frame;
}
/** @param {string} file */
export async function sheet(file) {
  const it = new Image();
  it.src = import.meta.resolve(`/assets/home/posters/${file}`);
  await it.decode();
  return it;
}
