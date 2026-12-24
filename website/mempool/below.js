// @ts-check
// What lies below the first screen: every payment of each group, in the look it is given (form.js). Here is all that isn't look: what a group is, when it's made anew,
// which group one is in, and where yours is. Nothing runs while one scrolls: the browser says when a group comes into view.
import { amountsMean } from "./cards.js";
import { toneOf } from "./colours.js";
import { lowest, ordinary, rateAt } from "./fees.js";
import { dollars, fee } from "./words.js";
/** @import { Group } from "./cards.js" @import { Payment, Look } from "./server.js" */

/** All a look is given. `note`: what the amounts mean. `count`: all that are shown, those of `rest` too. `lowest`: the fee of the very last one. `up`: goes to yours on the first screen.
 * Each part one can be in has `data-at`, what the header says of it, and yours the class `you`.
 * @typedef {{ groups: Group[], rest: (NonNullable<Look["rest"]> & Pick<Group, "you">) | null, count: number, note: string, lowest: string, up: () => void }} Below */
/** `draw`: one part after the other. @typedef {{ draw: (below: Below) => Generator<Element> }} Form */
/** What the page knows: the queue, each group's time, and yours if it stands anywhere.
 * @typedef {{ lists: Payment[][], starts: number[], rest: Look["rest"], times: string[], you: null | { place: number, says: string, time: string, name: string } }} State */

const NAMES = ["Next to go", "Second to go", "Third to go", "Fourth to go", "Fifth to go", "Sixth to go", "Seventh to go"];
const GONE = "A block just went. See it ↑";

/** @param {Form} form @param {{ up: () => void }} page */
export function below(form, { up }) {
  const $ = (/** @type {string} */ id) => /** @type {HTMLElement} */ (document.getElementById(id)), root = $("below"), here = $("here"), whereto = $("whereto");
  /** What is drawn, and what is to be drawn once nobody reads. @type {State | null} */ let shown = null;
  /** @type {State | null} */ let next = null;
  let reading = false, gone = false;
  /** The group one is in, and the width all is drawn for. @type {Element | null} */ let at = null;
  let wide = 0;
  /** The last making begun: an older one stops. */ let turn = 0;

  const says = (/** @type {string} */ text) => { here.dataset.at = here.textContent = text; };
  const parts = new IntersectionObserver((seen) => {
    for (const { target, isIntersecting } of seen) if (isIntersecting) {
      at = target;
      if (!gone) says(/** @type {HTMLElement} */ (target).dataset.at ?? "");
    }
  }, { rootMargin: "-25% 0px -74% 0px" });
  /** Tells of one thing how it is now: a slow phone hands over several moments at once, the last one last.
   * @param {(now: IntersectionObserverEntry) => void} then @param {IntersectionObserverInit} where */
  const watch = (then, where) => new IntersectionObserver((seen) => then(seen[seen.length - 1]), where);
  // Yours: in view, or above what one sees, told by a line that no flick can jump over.
  const mine = watch(({ isIntersecting }) => whereto.classList.toggle("seen", isIntersecting), { rootMargin: "-60px 0px -20px" });
  const passed = watch(({ isIntersecting }) => { if (shown?.you) whereto.textContent = `${shown.you.name} ${isIntersecting ? "↓" : "↑"}`; }, { rootMargin: "-60px 0px 10000000px" });
  watch(({ intersectionRatio }) => {
    reading = intersectionRatio < 0.97;
    document.body.classList.toggle("into", intersectionRatio < 0.9);
    if (reading) return;
    says("");
    gone = false;
    if (next) show(next);
  }, { threshold: [0.9, 0.97] }).observe($("front"));
  whereto.onclick = () => root.querySelector(".you")?.scrollIntoView({ block: "center", behavior: matchMedia("(prefers-reduced-motion: reduce)").matches ? "auto" : "smooth" });
  here.onclick = () => { if (gone) up(); };

  /** One who reads keeps what they read; only groups that weren't there yet come in. It's made a group at a time and put there all at once: a phone would stand still for the whole.
   * @param {State} state @param {() => boolean} [stops] asked between two groups @returns {Promise<boolean>} whether what is there is as new as it can be */
  async function show(state, stops = () => false) {
    if (reading && shown) {
      next = state;
      const { lists } = shown;
      if (document.querySelector(".level") || !lists.some((list, k) => !list.length && state.lists[k]?.length)) return true;
      state = { ...shown, lists: lists.map((list, k) => (list.length ? list : (state.lists[k] ?? []))) };
    } else next = null;
    const mine = ++turn, was = reading, all = /** @type {Element[]} */ ([]);
    for (const part of draw(state)) {
      all.push(part);
      await new Promise((then) => setTimeout(then));
      if (mine !== turn) return false;
      if (reading !== was || stops()) { next = state; return false; }
    }
    keep(() => put(state, all));
    return true;
  }
  /** Whatever is made anew, one stays where one is: the group one is in keeps its top. @param {() => void} change @param {number} [top] or stands there afterwards */
  function keep(change, top) {
    const all = () => [...root.querySelectorAll("[data-at]")], k = reading && at ? all().indexOf(at) : -1, was = k < 0 ? 0 : (top ?? all()[k].getBoundingClientRect().top);
    change();
    if (k >= 0) scrollBy({ top: all()[k].getBoundingClientRect().top - was, behavior: "instant" });
  }
  /** @param {State} state */
  function draw({ lists, starts, rest, times, you }) {
    /** Yours, if it stands between two places. @param {number} from @param {number} to @param {boolean} last with nobody behind it @returns {Group["you"]} */
    const yours = (from, to, last) => (you && you.place >= from && (you.place < to || last) ? { part: (you.place - from) / (to - from || 1), says: you.says, time: you.time } : null);
    /** @type {Group[]} */ const groups = lists.map((list, k) => {
      const from = starts[k], to = starts[k + 1], last = k === lists.length - 1 && !rest;
      return {
        k,
        name: NAMES[k],
        list: list.map((p) => { const usd = dollars(p.value) ?? 0; return { ...p, usd, tone: toneOf(usd) }; }),
        time: times[k],
        high: k ? rateAt(from + 1) : Infinity,
        low: rateAt(Math.max(from + 1, to - 1)),
        you: yours(from, to, last),
      };
    }).filter(({ k }) => starts[k + 1] > starts[k]); // (with nobody waiting there is no group at all)
    return form.draw({ groups, rest: rest && { ...rest, you: yours(starts[lists.length], starts[lists.length + 1], true) }, count: lists.reduce((sum, list) => sum + list.length, rest?.count ?? 0), note: amountsMean(lists), lowest: fee(lowest() * ordinary()), up });
  }
  /** @param {State} state @param {Element[]} all */
  function put(state, all) {
    turn++;
    shown = state;
    wide = innerWidth;
    for (const watching of [parts, mine, passed]) watching.disconnect();
    root.replaceChildren(...all);
    for (const part of root.querySelectorAll("[data-at]")) parts.observe(part);
    const own = root.querySelector(".you");
    whereto.hidden = !own;
    if (own) { mine.observe(own); passed.observe(own); }
  }
  /** Drawn again for another width, whoever reads; the group one was in then begins at the top. */
  function lay() {
    const state = shown;
    if (state && innerWidth !== wide) keep(() => put(state, [...draw(state)]), 70);
  }
  return {
    show,
    lay,
    get reading() { return reading; },
    /** Says that a block went while one reads. */
    gone() { gone = true; says(GONE); },
  };
}
