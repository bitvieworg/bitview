// @ts-check
// The years under a finger: a rail with a mark for each, now at its end, and one knob to push along it.
import { FLICK_RATE, velocityTracker } from "/modules/bitview-motion/physics.js";
import { FIRST } from "./data.js";

/** Every fourth year has its number. */
const NUMBERED = 4;

/** @param {HTMLElement} box @param {number} count how many years, now after them @param {{ t: number, seek: (t: number) => void, settle: (t: number, velocity?: number) => void }} globe */
export function drawYears(box, count, globe) {
  const rail = /** @type {HTMLElement} */ (box.querySelector(".rail")), knob = document.createElement("b"), large = document.createElement("output");
  rail.replaceChildren(...Array.from({ length: count + 1 }, (_, i) => {
    const mark = document.createElement("i");
    mark.style.left = `${(i / count) * 100}%`;
    // (The last years' numbers would run into "Now".)
    mark.textContent = i === count ? "Now" : i % NUMBERED === 0 && i < count - 2 ? String(FIRST + i) : "";
    return mark;
  }), knob);
  rail.append(large);
  box.ariaValueMin = "0";
  box.ariaValueMax = String(count);
  let held = /** @type {{ off: number, from: number, moved: boolean } | undefined} */ (undefined);
  function slid(/** @type {number} */ t) {
    const i = Math.round(t), name = i === count ? "Now" : String(FIRST + i);
    const step = rail.offsetWidth / count;
    rail.style.setProperty("--at", `${(t / count) * 100}%`);
    // (The year it is at has its number under the knob; those it would run into give way. Large over the finger while it moves.)
    knob.dataset.year = name;
    [...rail.querySelectorAll("i")].forEach((mark, k) => mark.classList.toggle("near", Math.abs(k - i) * step < 42));
    large.textContent = name;
    box.toggleAttribute("data-moving", !!held?.moved || t % 1 !== 0);
    box.ariaValueNow = String(i);
    box.ariaValueText = name;
  }
  const tOf = (/** @type {number} */ clientX) => {
    const { left, width } = rail.getBoundingClientRect();
    return Math.min(count, Math.max(0, ((clientX - left) / width) * count));
  };

  // The knob keeps the distance it was taken at; pressed elsewhere, it comes to the finger, then follows it.
  const speed = velocityTracker();
  box.addEventListener("pointerdown", (event) => {
    if (!event.isPrimary) return;
    const off = globe.t - tOf(event.clientX), near = Math.abs(off) * (rail.offsetWidth / count) < 30;
    held = { off: near ? off : 0, from: event.clientX, moved: false };
    speed.reset();
    box.setPointerCapture(event.pointerId);
    if (!near) globe.settle(Math.round(tOf(event.clientX)));
  });
  box.addEventListener("pointermove", (event) => {
    if (!held || !event.isPrimary) return;
    speed.add(event.timeStamp, event.clientX);
    if ((held.moved ||= Math.abs(event.clientX - held.from) > 4)) globe.seek(tOf(event.clientX) + held.off);
  });
  const letGo = (/** @type {PointerEvent} */ event) => {
    if (!held || !event.isPrimary) return;
    const { moved } = held;
    held = undefined;
    if (moved) {
      const v = event.type === "pointerup" ? speed.velocity(event.timeStamp) / (rail.offsetWidth / count) : 0;
      globe.settle(Math.min(count, Math.max(0, Math.round(globe.t + (v / FLICK_RATE) * 0.35))), v);
    }
  };
  box.addEventListener("pointerup", letGo);
  box.addEventListener("pointercancel", letGo);
  box.addEventListener("keydown", (event) => {
    const now = Math.round(globe.t), to = { ArrowLeft: now - 1, ArrowDown: now - 1, ArrowRight: now + 1, ArrowUp: now + 1, Home: 0, End: count }[event.key];
    if (to === undefined) return;
    event.preventDefault();
    globe.settle(Math.min(count, Math.max(0, to)));
  });
  slid(globe.t);
  return { slid };
}
