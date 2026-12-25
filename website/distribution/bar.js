// @ts-check
// The floating switch: a press picks, a finger slides the pill, which counts as it goes and springs to rest on letting go.
import { spring, velocityTracker, rubber } from "/modules/bitview-motion/physics.js";
import { motionTime } from "/modules/bitview-motion/clock.js";
import { reduced } from "/modules/bitview-motion/reduced.js";

/** @param {HTMLElement} el @param {(k: number) => void} pick */
export function floatingSwitch(el, pick) {
  const pill = /** @type {HTMLElement} */ (el.querySelector(".pill")), buttons = /** @type {HTMLElement[]} */ ([...el.querySelectorAll("[role=radio]")]), most = buttons.length - 1;
  let on = 0, at = 0, frame = 0;
  const place = (/** @type {number} */ to) => { at = to; pill.style.translate = `${to * 100}% 0`; };
  const within = (/** @type {number} */ k) => Math.max(0, Math.min(most, k));
  function choose(/** @type {number} */ k, tell = true) {
    if (k === on) return;
    on = k; buttons.forEach((b, j) => { b.ariaChecked = String(j === k); b.tabIndex = j === k ? 0 : -1; });
    if (tell) pick(k);
  }
  function rest(velocity = 0, bounce = 0) {
    cancelAnimationFrame(frame);
    if (reduced()) return place(on);
    const s = spring({ from: at, to: on, velocity, duration: 340, bounce, rest: .002 }), since = motionTime();
    frame = requestAnimationFrame(function step(now) { const t = since(now), end = s.done(t); place(end ? on : s.at(t)); if (!end) frame = requestAnimationFrame(step); });
  }
  /** @type {{ id: number, x: number, from: number, slid: boolean, trail: ReturnType<typeof velocityTracker> } | null} */ let finger = null;
  el.addEventListener("pointerdown", (e) => {
    if (e.button || finger) return;
    el.setPointerCapture(e.pointerId); el.classList.add("held");
    finger = { id: e.pointerId, x: e.clientX, from: at, slid: false, trail: velocityTracker() };
  });
  el.addEventListener("pointermove", (e) => {
    if (finger?.id !== e.pointerId || (!finger.slid && Math.abs(e.clientX - finger.x) < 4)) return;
    if (!finger.slid) { cancelAnimationFrame(frame); Object.assign(finger, { slid: true, from: at, x: e.clientX }); }
    const to = finger.from + (e.clientX - finger.x) / pill.offsetWidth;
    finger.trail.add(e.timeStamp, to);
    place(within(to) + rubber(to - within(to), .5)); choose(within(Math.round(to)));
  });
  const lift = (/** @type {PointerEvent} */ e) => {
    if (finger?.id !== e.pointerId) return;
    const { slid, trail } = finger; finger = null; el.classList.remove("held");
    if (e.type === "pointerup" && !slid) { const box = el.getBoundingClientRect(); choose(within(Math.floor((e.clientX - box.left) / box.width * buttons.length))); return rest(); }
    const v = slid ? trail.velocity(e.timeStamp) : 0;
    if (e.type === "pointerup") choose(within(Math.round(at + v * 90)));
    rest(v, .2);
  };
  el.addEventListener("pointerup", lift); el.addEventListener("pointercancel", lift);
  buttons.forEach((b, k) => {
    b.onclick = (e) => { if (!e.detail) { choose(k); place(k); } }; // (A keyboard's or a screen reader's press has no pointer behind it.)
    b.onkeydown = (e) => { const by = { ArrowRight: 1, ArrowLeft: -1 }[e.key]; if (by) { e.preventDefault(); const to = (k + by + buttons.length) % buttons.length; buttons[to].focus(); choose(to); place(to); } };
  });
  return { set: (/** @type {number} */ k) => { choose(k, false); place(k); } };
}
