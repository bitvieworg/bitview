// @ts-check
// Home: the sentences, the arrows and keys, the way out and back; what runs by itself is hero.js's. What stands on the page is page.js's; how it looks and moves is home.css's.
import APPS from "./apps.json" with { type: "json" };
import { cards, name } from "./card.js";
import { hero } from "./hero.js";
import { readAll, sentence } from "./lines.js";
import { draw, row } from "./page.js";
import { always, tab } from "./store.js";

const $ = (/** @type {string} */ s) => /** @type {HTMLElement} */ (document.querySelector(s)), all = (/** @type {string} */ s) => /** @type {NodeListOf<HTMLElement>} */ (document.querySelectorAll(s));
const big = $(".big"), shows = $(".shows"), under = $(".under"), reduced = matchMedia("(prefers-reduced-motion: reduce)");
const upTo = (/** @type {Event} */ e, /** @type {string} */ s) => /** @type {HTMLElement | null} */ (/** @type {Element} */ (e.target).closest?.(s) ?? null);
const left = /** @type {any} */ (globalThis).left;

const place = hero(big, under, reduced), card = cards(place, reduced, () => { dressRows($(".about")); rest($(".about")); });
let above = true;
new IntersectionObserver(([it]) => { above = it.isIntersecting; }).observe(under);

// ── The sentences ──

// (Read anew every minute the page is seen, and as soon as it is seen again: "right now" is said of the live price.)
let reads = false, readAt = 0;
function read() {
  if (reads || document.hidden || Date.now() - readAt < 30_000) return;
  reads = true;
  readAt = Date.now();
  readAll((app) => {
    place.tell(app);
    card.tell(app);
    for (const it of all(`[data-drawn="${app}"]`)) draw(it);
    for (const it of all(`[data-line="${app}"]`)) { const now = sentence(app, it.closest(".show, .wide") ? "long" : "short"); if (it.innerHTML !== now) it.innerHTML = now; }
  }).finally(() => { reads = false; if (!readAt) read(); }); // (a line that came back meanwhile: what hung on the lost one is asked for again)
}
read();
setInterval(read, 60_000);
document.addEventListener("visibilitychange", read);
addEventListener("pageshow", read);
addEventListener("online", () => { readAt = 0; read(); });

// ── A mouse or a keyboard: an arrow at each side of the big picture and of every row, and the arrow keys. (A finger swipes: no arrow there.) ──

/** The arrows of what scrolls in a box; one that has nowhere to go is off. @param {HTMLElement} box @param {HTMLElement} scroller @param {number} share how much of what is seen one press moves */
function arrows(box, scroller, share) {
  // (Pressed again on the way, it goes on from where it is going, not from where it is: five quick presses are five.)
  let aim = /** @type {number | null} */ (null);
  scroller.addEventListener("scrollend", () => { aim = null; });
  const [before, after] = [-1, 1].map((way) => {
    const b = document.createElement("button");
    b.className = `arrow ${way < 0 ? "before" : "after"}`;
    b.ariaLabel = way < 0 ? "Previous" : "Next";
    b.innerHTML = /** @type {Element} */ (document.querySelector(".opens svg")).outerHTML;
    b.addEventListener("click", () => {
      aim = Math.min(scroller.scrollWidth - scroller.clientWidth, Math.max(0, (aim ?? scroller.scrollLeft) + way * share * scroller.clientWidth));
      scroller.scrollTo({ left: aim, behavior: reduced.matches ? "instant" : "smooth" });
    });
    return b;
  });
  const set = () => { before.disabled = scroller.scrollLeft < 2; after.disabled = scroller.scrollLeft > scroller.scrollWidth - scroller.clientWidth - 2; };
  scroller.addEventListener("scroll", set, { passive: true });
  new ResizeObserver(set).observe(scroller);
  box.append(before, after);
}
// The keys turn the big picture while it is on the screen; on a row they go from poster to poster.
addEventListener("keydown", (e) => {
  const way = e.key === "ArrowLeft" ? -1 : e.key === "ArrowRight" ? 1 : 0, card = upTo(e, ".row li");
  if (!way || e.metaKey || e.ctrlKey || e.altKey || e.shiftKey) return;
  if (card) /** @type {HTMLElement | null} */ ((way < 0 ? card.previousElementSibling : card.nextElementSibling)?.querySelector("a") ?? null)?.focus();
  else if (above && !document.querySelector("dialog[open]")) $(way < 0 ? ".big > .before" : ".big > .after").click();
  else return;
  e.preventDefault();
});

// ── "Go back to": the apps last opened from here, newest first, once they fill a phone's row; but none that stands right beside it, in the big picture one comes to or in the next row. Written when one comes to the page, never when one comes back to it: it stands as it was left ──

const KEY = "opened", opened = () => /** @type {import("./page.js").App[]} */ ((always.get(KEY) ?? "").split(",").filter((app) => Object.hasOwn(APPS, app)));
const beside = [...all(".scene.front, #again + .row li")].map((it) => it.dataset.app), again = opened().filter((app) => !beside.includes(app)).slice(0, 8);
if (!left && again.length > 2) $("#again").innerHTML = row({ name: "Go back to", size: "small", apps: again });
addEventListener("pagehide", () => tab.set("home-place", JSON.stringify({ top: scrollY, lines: [...all("main [data-line]")].map((it) => it.dataset.line).join(), said: [...all("main [data-line]")].map((it) => it.innerHTML), along: [...all(".shows, .row ul")].map((it) => it.scrollLeft), again: $("#again").innerHTML.replace(/<button.*?<\/button>/g, "").replaceAll(' class="in"', "") })));

// ── A press answers in the next frame, and lets go when the finger turns out to swipe (the browser then cancels it) ──

let held = /** @type {Element | null} */ (null);
const press = (/** @type {Element | null} */ link) => { held?.classList.remove("held"), (held = link), held?.classList.add("held"); };
addEventListener("pointerdown", (e) => { if (e.isPrimary && !e.button) press(upTo(e, "a, button")); const app = /** @type {HTMLElement | null} */ (held)?.dataset.about; if (app) name(app); });
for (const end of ["pointerup", "pointercancel"]) addEventListener(end, () => press(null));
/** The words under a picture open its app's card over the page, unless a new tab was asked for. */
addEventListener("click", (e) => {
  const words = upTo(e, "[data-about]");
  if (!words || e.metaKey || e.ctrlKey || e.shiftKey) return;
  e.preventDefault();
  card.open(/** @type {import("./page.js").App} */ (words.dataset.about), /** @type {HTMLElement} */ (words.parentElement));
});
/** Whether an app was asked for, and has not come yet. */
let leaving = false, asked = /** @type {HTMLElement | null} */ (null);
/** A picture opens its app. */
addEventListener("click", (e) => {
  if (e.defaultPrevented || !e.isTrusted) return; // (the link pressed by the page itself, below)
  const link = upTo(e, "[data-opens]");
  if (!link) return;
  const app = link.dataset.opens ?? "";
  always.set(KEY, [app, ...opened().filter((a) => a !== app)].join());
  if (e.metaKey || e.ctrlKey || e.shiftKey) return;
  if (link.closest(".every")) return void (/** @type {any} */ (globalThis).tapped = null); // (A name has no picture to grow, or to shrink back into.)
  press(link);
  leaving = true;
  // What is named `poster` here goes on as the picture named so on the page that opens; until a page is there, a poster grows over the screen, whatever it opens.
  const poster = link.matches(".card"), from = poster ? link : $(link.closest(".about") ? ".about .pic" : ".scene.front .pic"), picture = /** @type {HTMLElement} */ (from.querySelector("video.in") ?? from.querySelector("img, .land"));
  asked = picture;
  /** @type {any} */ (globalThis).tapped = from.querySelector("img, .land"); // (what the app shrinks back into: a film is gone by then)
  if (!poster || reduced.matches) return void (picture.style.viewTransitionName = "poster");
  // (Safari starts no animation once a page is asked for: the poster stood still until the app came. So it is asked for in the frame after the poster has begun to grow;
  // by its link: after `location.assign` from there Safari 27.2 keeps no size or place for this page, works out a scale of 0/0 on the way Back, and ends it, twice: "A problem repeatedly occurred".)
  e.preventDefault();
  const copy = grow(picture);
  copy.getAnimations()[0].ready.then(() => requestAnimationFrame(() => { if (leaving) link.click(); }), () => {});
});
/** A copy of the poster, grown until it covers the screen. @param {HTMLElement} poster */
function grow(poster) {
  const { x, y, width, height } = poster.getBoundingClientRect(), copy = /** @type {HTMLElement} */ (poster.cloneNode());
  copy.className = "grows";
  /** (Again when the screen is turned meanwhile: it covered the screen as it had been.) */
  const cover = () => { copy.style.cssText = `left: ${x}px; top: ${y}px; width: ${width}px; height: ${height}px; view-transition-name: poster; --to: ${(innerWidth - width) / 2 - x}px ${(innerHeight - height) / 2 - y}px; --much: ${Math.max(innerWidth / width, innerHeight / height)}`; };
  cover(), (onresize = cover);
  (poster.closest("dialog") ?? document.body).append(copy);
  return copy;
}
/** The picture is put back, when the page is left as when it isn't after all. */
function release() {
  leaving = false;
  for (const it of all(".grows")) it.remove();
  asked?.style.removeProperty("view-transition-name");
}
/** The app is no longer waited for. (Stopped, or while it is still asked for no animation runs: a card closed meanwhile lay over the page for good.) */
const stay = () => { if (leaving) stop(), release(); };
/** The poster covers the screen, and still no app: a press gives the page back, whatever lies beneath. (Once a page is asked for, WebKit tells of no animation's end, and a press falls through the poster grown.) */
addEventListener("click", (e) => {
  const poster = document.querySelector(".grows");
  if (!poster || !e.isTrusted) return;
  e.preventDefault();
  e.stopImmediatePropagation();
  if (poster.getAnimations()[0]?.playState !== "running") stay();
}, true);
for (const it of ["pagehide", "pageshow"]) addEventListener(it, release);
addEventListener("popstate", stay);
addEventListener("keydown", (e) => { if (e.key === "Escape") stay(); });
addEventListener("pageshow", () => press(null));

/** A row's arrows. @param {HTMLElement} within */
function dressRows(within) { for (const it of /** @type {NodeListOf<HTMLElement>} */ (within.querySelectorAll(".row"))) arrows(it, /** @type {HTMLElement} */ (it.querySelector("ul")), 0.8); }
arrows(big, shows, 1);
dressRows($("main"));
// Every poster is here before one comes to it. The first screen and what every row shows at once are asked for with the page; once those are in, the ones a row is swiped to. (Left to the browser, those came under the finger.)
function rest(/** @type {HTMLElement} */ within) { for (const it of within.querySelectorAll(".row img[loading]")) it.removeAttribute("loading"); }
document.readyState === "complete" ? rest($("main")) : addEventListener("load", () => rest($("main")));
