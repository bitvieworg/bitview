// @ts-check
// The big place runs by itself, app after app, each for its turn (turn.js); a swipe comes at any time and begins the turn of the app it brings.
import { BIG, enliven, pause, whole } from "./page.js";
import { broad, night, say, turn, unload, wanted } from "./turn.js";

/** @param {HTMLElement} big @param {HTMLElement} under the strip of pills and the button @param {MediaQueryList} reduced @param {Promise<any>} first what must be there before the pictures beside the one in front are asked for (a swipe asks for them at once) */
export function hero(big, under, reduced, first) {
  const find = (/** @type {string} */ s, from = big) => /** @type {HTMLElement} */ (from.querySelector(s)), shows = find(".shows"), stage = find(".stage"), button = find(".runs", under), strip = find(".strip", under);
  const scenes = /** @type {NodeListOf<HTMLElement>} */ (stage.querySelectorAll(".scene")), pills = /** @type {NodeListOf<HTMLElement>} */ (under.querySelectorAll(".strip i")), last = BIG.length - 1;
  const pic = (/** @type {number} */ i) => find(".pic", scenes[i]), after = (/** @type {number} */ i) => (i === last ? 0 : i + 1);
  let width = shows.clientWidth, front = -1, seen = true, atTop = true, finger = false, over = false, asked = -1, now = /** @type {ReturnType<typeof turn> | null} */ (null), ready = false, melts = /** @type {Animation[]} */ ([]), due = false, soon = 0;
  /** Whether the scroll itself draws the curtain; where it doesn't, each step of it says where a scene stands. */
  const drawn = CSS.supports("animation-timeline: --swipe");

  function begin() {
    now?.end();
    over = due = false;
    bring(front); if (!melts.length) around();
    now = turn(pic(front), BIG[front], {
      pill: find("b", pills[front]), stands: first,
      over: () => { over = true; settle(); },
    });
    go();
    raise();
  }
  /**
   * The curtain goes up while all stands still, so nothing is left to do when a finger lands: any change on the stage costs an iPhone two or three frames. Each picture is drawn first (`ahead`), and
   * behind the curtain only then: Safari showed one just brought at the wrong place.
   */
  const raise = () => { clearTimeout(soon); soon = setTimeout(() => { if (!melts.length && rests() && !ready) { ready = true; draw(); } }, 350); };
  /** The pictures one may come to next: here before they are asked for, but not while one gives way: it takes those frames. */
  const around = () => first.then(() => { for (const i of [after(front), front - 1]) bring(i); });
  /** Behind a phone's clock the page goes on as the picture begins, until its picture has passed under the clock: further down an iPhone shows this colour wherever it hasn't drawn the page yet. */
  const behind = () => { const [day, night] = ["day", "night"].map((when) => scenes[front].style.getPropertyValue(`--${when}-sky`)); document.documentElement.style.backgroundColor = atTop ? `light-dark(${day}, ${night})` : ""; };
  const paused = () => wanted.is === "none";
  /** The keyboard is in it: it stands, so that Enter opens what one has read. (Asked of the page each time: an arrow that goes off under the keyboard tells nobody.) */
  const focused = () => big.querySelector(":focus-visible") !== null;
  const go = () => { behind(); say(button, !paused()); now?.run(!paused() && seen && !focused() && !melts.length && !document.hidden); };
  /** What waits for the end of a swipe, of a melt or of a touch is asked for again at each of them: the app whose pill was pressed, the turn of the one a swipe has brought, and the next once a turn is up. */
  function settle() {
    if (melts.length || !rests()) return;
    if (asked >= 0) melt(asked);
    else if (due) { ready = false; begin(); draw(); }
    else if (over && !finger && !paused()) next();
  }
  function bring(/** @type {number} */ i) { if (scenes[i] && !scenes[i].querySelector("picture")) whole(pic(i)); if (scenes[i]) enliven(pic(i)); }

  /** By itself nothing travels: the one gives way where it stands. */
  const next = () => melt(after(front));
  /** Asked for, the one beside comes by a glide, as under a finger; any other melts in: a glide over all between would be a rush (and so does one that had to wait, `settle`). */
  function show(/** @type {number} */ i) {
    if (Math.abs(i - front) === 1 && !reduced.matches) return shows.scrollTo({ left: i * width, behavior: "smooth" });
    melt(i);
  }
  /**
   * The words go; then the next picture lies where this one was, and this one, still as it was, clears over it, while the next one's words come. Only then does the next begin to move: its first
   * moment is the picture that came. A finger ends it at once. @param {number} i
   */
  async function melt(i) {
    if (melts.length) return;
    bring(i);
    clearTimeout(soon); ready = false; draw();
    const old = scenes[front], from = front, out = shows.animate({ opacity: [1, 0] }, { duration: 220, easing: "ease-in", fill: "forwards" });
    melts = [out];
    await Promise.allSettled([out.finished, pic(i).querySelector("img")?.decode()]);
    if (!finger && front === from && rests() && (asked < 0 || asked === i)) {
      old.classList.add("clears"); // (over the others, wherever the swipe under it now stands)
      shows.scrollTo({ left: i * width, behavior: "instant" });
      draw();
      pic(from).classList.add("pours");
      melts = [old.animate({ opacity: [1, 0] }, { duration: reduced.matches ? 300 : 1000, easing: "cubic-bezier(.4,0,.5,1)", fill: "forwards" }), shows.animate({ opacity: [0, 0, 1] }, { duration: reduced.matches ? 300 : 800, easing: "ease-out" })];
      out.cancel();
      await melts[0].finished;
      old.classList.remove("clears"); pic(from).classList.remove("pours"); melts[0].cancel(); draw();
    } else out.cancel();
    melts = [];
    go();
    settle();
    // (One thing after another: together they took three frames.)
    for (const then of [tidy, around, raise]) { await new Promise((done) => setTimeout(done, 250)); if (!melts.length) then(); }
  }
  /** Where the swipe stands says who is in front. */
  function arrive() {
    const i = Math.min(last, Math.max(0, Math.round(shows.scrollLeft / width))); // (the width it was last laid at: a turn of the screen changes no app)
    if (i === front) return;
    front = i;
    if (i === asked) asked = -1;
    behind();
    scenes.forEach((scene, k) => scene.classList.toggle("front", k === i));
    pills.forEach((pill, k) => pill.classList.toggle("front", k === i));
    under.classList.toggle("own", scenes[i].classList.contains("own"));
    // (Turned by the arrow keys: Enter opens the app one sees.)
    const at = /** @type {HTMLElement | null} */ (document.activeElement), its = at?.closest(".show"), shown = shows.children[i];
    if (its && its !== shown) /** @type {HTMLElement} */ (shown.querySelector(".lead")).focus({ preventScroll: true });
    // (Under way its turn waits for the end of the swipe: films, pictures and the pill together took it five frames, half-way.)
    if (rests()) begin(); else due = true;
  }
  const rests = () => Math.abs(shows.scrollLeft / width - front) < 0.02;
  /** Only what the swipe has brought to the screen is drawn: the one app, or on the way from one to the next the two. */
  function draw() {
    arrive();
    const at = shows.scrollLeft / width, on = rests() ? [front] : [Math.floor(at), Math.ceil(at)], moves = ready || on.length > 1;
    scenes.forEach((scene, i) => {
      const clears = scene.classList.contains("clears"), beside = !clears && rests() && (i === after(front) || i === front - 1), ahead = beside && !ready;
      scene.classList.toggle("ahead", ahead);
      scene.classList.toggle("drawn", on.includes(i) || beside || clears);
      // (At rest too, under the curtain's own animation: where a scroll moves nothing, as in a WebKit without a window, the next picture stayed over this one.)
      if (!moves || !drawn || rests()) scene.style.setProperty("--off", String(ahead || clears ? 0 : i - (moves && drawn ? front : at)));
    });
    on.forEach(bring);
    stage.classList.toggle("moves", moves);
  }
  shows.addEventListener("scroll", draw, { passive: true });
  // (A finger that lands before it is up: now. Made with its first movement, the next picture came three frames after its words, and at once.)
  shows.addEventListener("touchstart", () => { clearTimeout(soon); if (!ready) { ready = true; draw(); } }, { passive: true });
  /** What is out of reach gives its memory back, its picture too: an open Duo held 60 MB more with every app that had passed. (Not one that still clears: it would be seen to jump.) */
  const tidy = () => scenes.forEach((_, i) => { if (i !== front) unload(pic(i)); if (Math.abs(i - front) > 1 && i !== after(front)) for (const it of pic(i).querySelectorAll("picture, .over")) it.remove(); });
  shows.addEventListener("scrollend", () => {
    if (melts.length) return;
    raise();
    tidy();
    settle();
  });
  // Nothing turns by itself while a finger is on the page.
  for (const kind of ["touchstart", "touchend", "touchcancel"]) addEventListener(kind, (e) => {
    finger = /** @type {TouchEvent} */ (e).touches.length > 0;
    for (const it of melts) it.finish();
    if (finger) asked = -1; else settle();
  }, { passive: true });

  for (const kind of ["focusin", "focusout"]) big.addEventListener(kind, go);
  /** The strip is one button, as high as a finger: a press goes to the app of the nearest pill. (For a mouse and a finger alone: the keyboard has the arrows.) */
  strip.addEventListener("click", ({ clientX }) => {
    const far = [...pills].map((pill) => { const { left, right } = pill.getBoundingClientRect(); return Math.abs(clientX - (left + right) / 2); }), i = far.indexOf(Math.min(...far));
    if (i === front) return;
    asked = i;
    if (!melts.length && rests()) show(i); else for (const it of melts) it.finish();
  });
  big.addEventListener("click", () => { asked = -1; }); // (an arrow pressed after a pill)
  button.addEventListener("click", () => { wanted.is = paused() ? "all" : "none"; go(); pause(paused()); settle(); });
  new IntersectionObserver((all) => { const part = all[all.length - 1].intersectionRatio; seen = part >= 0.4; atTop = part >= 0.75; go(); }, { threshold: [0.4, 0.75] }).observe(big);
  document.addEventListener("visibilitychange", go);
  // (A film in a page the browser keeps is emptied, and lay black over its picture: it is put away, and the turn begins anew.)
  addEventListener("pagehide", () => { now?.end(); unload(pic(front)); });
  addEventListener("pageshow", (e) => (e.persisted ? begin() : go()));
  for (const it of [night, broad]) it.addEventListener("change", begin);
  new ResizeObserver(() => { if (shows.clientWidth !== width) (width = shows.clientWidth), (shows.scrollLeft = front * width); }).observe(shows);
  draw();
  first.then(() => { if (pic(0).querySelector("picture")) whole(pic(0)); });
}
