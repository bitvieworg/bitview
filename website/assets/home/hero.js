// @ts-check
// The big place runs by itself, app after app, each for its turn (turn.js); a swipe comes at any time and begins the turn of the app it brings.
import { BIG, sky, still, turned } from "./page.js";
import { RUSH, broad, night, say, turn, unload, wanted } from "./turn.js";

/** @param {HTMLElement} big @param {HTMLElement} under the strip of pills and the button @param {MediaQueryList} reduced */
export function hero(big, under, reduced) {
  const find = (/** @type {string} */ s, from = big) => /** @type {HTMLElement} */ (from.querySelector(s)), shows = find(".shows"), stage = find(".stage"), button = find(".runs", under), strip = find(".strip", under);
  const scenes = /** @type {NodeListOf<HTMLElement>} */ (stage.querySelectorAll(".scene")), pills = /** @type {NodeListOf<HTMLElement>} */ (under.querySelectorAll(".strip i")), last = BIG.length - 1;
  const pic = (/** @type {number} */ i) => find(".pic", scenes[i]), after = (/** @type {number} */ i) => (i === last ? 0 : i + 1);
  let width = shows.clientWidth, front = -1, seen = true, covered = false, finger = false, over = false, focused = false, now = /** @type {ReturnType<typeof turn> | null} */ (null);

  function begin() {
    now?.end();
    over = false;
    for (const i of [front, after(front), front - 1]) bring(i);
    now = turn(pic(front), BIG[front], {
      pill: find("b", pills[front]),
      over: () => { over = true; if (!finger) next(); },
    });
    go();
  }
  /** Behind a phone's clock the page goes on as the picture begins; under a card, card.js says how. */
  const behind = () => { document.documentElement.style.backgroundColor = seen ? sky(BIG[front]) : ""; };
  const go = () => { if (!covered) behind(); now?.run(wanted.is && seen && !covered && !focused && !document.hidden); };
  function bring(/** @type {number} */ i) { if (scenes[i] && !scenes[i].querySelector("picture")) pic(i).insertAdjacentHTML("afterbegin", still(BIG[i])); }

  const next = () => show(after(front));
  /** The one beside comes by a glide; any other, as the first after the last, by a fade: a glide over all between would be a rush. */
  function show(/** @type {number} */ i) {
    if (Math.abs(i - front) === 1 && !reduced.matches) return shows.scrollTo({ left: i * width, behavior: "smooth" });
    bring(i);
    const parts = [stage, shows], out = parts.map((it) => it.animate({ opacity: [1, 0] }, { duration: RUSH / 2, fill: "forwards" }));
    out[0].onfinish = () => {
      shows.scrollTo({ left: i * width, behavior: "instant" });
      for (const it of out) it.cancel();
      for (const it of parts) it.animate({ opacity: [0, 1] }, RUSH);
    };
  }
  /** Where the swipe stands says who is in front. */
  function arrive() {
    const i = Math.min(last, Math.max(0, Math.round(shows.scrollLeft / width))); // (the width it was last laid at: a turn of the screen changes no app)
    if (i === front) return;
    front = i;
    scenes.forEach((scene, k) => scene.classList.toggle("front", k === i));
    pills.forEach((pill, k) => pill.classList.toggle("front", k === i));
    under.classList.toggle("own", scenes[i].classList.contains("own"));
    // (Turned by the arrow keys: Enter opens the app one sees.)
    const at = /** @type {HTMLElement | null} */ (document.activeElement), its = at?.closest(".show"), shown = shows.children[i];
    if (its && its !== shown) /** @type {HTMLElement} */ (shown.querySelector(at?.matches(".lead") ? ".lead" : ".value")).focus({ preventScroll: true });
    begin();
  }
  const rests = () => Math.abs(shows.scrollLeft / width - front) < 0.02;
  /** Only what the swipe has brought to the screen is drawn: the one app, or on the way from one to the next the two. */
  function draw() {
    arrive();
    const at = shows.scrollLeft / width, on = rests() ? [front] : [Math.floor(at), Math.ceil(at)];
    scenes.forEach((scene, i) => scene.classList.toggle("drawn", on.includes(i)));
    stage.classList.toggle("moves", on.length > 1);
  }
  shows.addEventListener("scroll", draw, { passive: true });
  shows.addEventListener("scrollend", () => {
    // (What is out of reach gives its memory back, its picture too: an open Duo held 60 MB more with every app that had passed.)
    scenes.forEach((_, i) => { if (i !== front) unload(pic(i)); if (Math.abs(i - front) > 1 && i !== after(front)) pic(i).replaceChildren(); });
    if (over && !finger) begin(); // (a glide stopped by a finger, and gone back: the same app once more)
  });
  // Nothing turns by itself while a finger is on the page.
  for (const kind of ["touchstart", "touchend", "touchcancel"]) addEventListener(kind, (e) => {
    finger = /** @type {TouchEvent} */ (e).touches.length > 0;
    if (!finger && over && rests()) next();
  }, { passive: true });

  // The keyboard is in it: it stands, so that Enter opens what one has read.
  for (const kind of ["focusin", "focusout"]) big.addEventListener(kind, (e) => { focused = kind === "focusin" && /** @type {Element} */ (e.target).matches(":focus-visible"); go(); });
  /** The strip is one button, as high as a finger: a press goes to the app of the nearest pill. (For a mouse and a finger alone: the keyboard has the arrows.) */
  strip.addEventListener("click", ({ clientX }) => {
    const far = [...pills].map((pill) => { const { left, right } = pill.getBoundingClientRect(); return Math.abs(clientX - (left + right) / 2); }), i = far.indexOf(Math.min(...far));
    if (i !== front) show(i);
  });
  button.addEventListener("click", () => { wanted.is = !wanted.is; say(button, wanted.is); go(); });
  new IntersectionObserver(([it]) => { seen = it.isIntersecting; go(); }, { threshold: 0.4 }).observe(big);
  document.addEventListener("visibilitychange", go);
  // (A film in a page the browser keeps is emptied, and lay black over its picture: it is put away, and the turn begins anew.)
  addEventListener("pagehide", () => { now?.end(); unload(pic(front)); });
  addEventListener("pageshow", (e) => (e.persisted ? begin() : go()));
  for (const it of [night, broad]) it.addEventListener("change", begin);
  new ResizeObserver(() => { if (shows.clientWidth !== width) (width = shows.clientWidth), (shows.scrollLeft = front * width); }).observe(shows);
  say(button, wanted.is);
  draw();
  return {
    behind,
    /** Something lies over the page, or no longer does. */
    cover(/** @type {boolean} */ is) { covered = is; say(button, wanted.is); go(); },
    /** What an app's sentence says has come: its picture may be another one now. */
    tell(/** @type {string} */ app) { const i = BIG.indexOf(/** @type {typeof BIG[number]} */ (app)); if (i >= 0 && turned(pic(i), BIG[i]) && i === front) begin(); },
  };
}
