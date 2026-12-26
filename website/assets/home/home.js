// @ts-check
// Home: the sentences, the pictures as one comes to them, the arrows and keys, the way out and back; what runs by itself is hero.js's. What stands in the big place is page.js's; how it looks and moves is home.css's.
import { always, tab } from "./store.js";
import { hero } from "./hero.js";
import { BIG, draw, got, view } from "./page.js";
import { enliven } from "./living.js";

const $ = (/** @type {string} */ s) => /** @type {HTMLElement} */ (document.querySelector(s)), all = (/** @type {string} */ s, from = /** @type {ParentNode} */ (document)) => /** @type {NodeListOf<HTMLElement>} */ (from.querySelectorAll(s));
const big = $(".big"), shows = $(".shows"), under = $(".under"), reduced = matchMedia("(prefers-reduced-motion: reduce)");
const upTo = (/** @type {Event} */ e, /** @type {string} */ s) => /** @type {HTMLElement | null} */ (/** @type {Element} */ (e.target).closest?.(s) ?? null);
const left = /** @type {any} */ (globalThis).left;

/** What the first screen shows has come: the top's next pictures and figures wait for it. */
const first = Promise.withResolvers();
let stands = false;
first.promise.then(() => { stands = true; });
const place = hero(big, under, reduced, first.promise);
let above = true;
new IntersectionObserver(([it]) => { above = it.isIntersecting; }).observe(under);

// ── The sentences: read as one comes near, and anew every minute the page is seen. One that can't be read leaves the figure that stands ──

/** Which were asked for, and when each has been said, or couldn't be. */
const told = /** @type {Map<string, Promise<void>>} */ (new Map());
const tell = (/** @type {string} */ app) => { told.set(app, say(app)); };
async function say(/** @type {string} */ app) {
  try {
    const { figures, sentence } = await import("./lines.js"); // (asked for with the first sentence: with its dozen modules it stood in the first picture's way)
    const its = await figures(app), card = sentence(app, its), top = sentence(app, its, true);
    for (const it of all(`[data-line="${app}"]`)) { const words = it.matches(".value") ? top : card; if (it.innerHTML !== words) it.innerHTML = words; }
    got.set(app, its ?? null);
    for (const it of all(`[data-drawn="${app}"]`)) draw(it);
    for (const it of all(`[data-views][data-app="${app}"]`)) look(it);
    place.tell(app);
    if (app === "rate") await flaps();
    if (app === "calendar") await squares();
  } catch (error) { console.warn(`${app}: its figure couldn't be read`, error); }
}
/** Rate's board shows what its caption says, whatever that is: the last known figure, the one the page was left with, a new one. */
async function flaps() {
  const { show } = await import("./board.js"), figure = $('[data-line="rate"] b').textContent ?? "";
  for (const it of all(".board")) show(it, figure);
}
/** A card whose picture goes by its figures takes the one they ask for: before any was asked for just its name, else the other once it is whole. @param {HTMLElement} card */
function look(card) {
  const { app = "", view: was } = card.dataset, name = view(app), old = /** @type {HTMLElement} */ (card.querySelector("picture:last-of-type, :scope > img:last-of-type"));
  if (name === was) return;
  const as = (/** @type {string} */ text) => text.replace(new RegExp(`/${was}([^/?]*\\.webp)(\\?[^\\s",]*)?`, "g"), `/${name}$1`); // (its file, never a folder; and a version that was the other's)
  card.dataset.view = name, card.dataset.again = as(card.dataset.again ?? "");
  if (!card.matches(".on")) return void (old.outerHTML = as(old.outerHTML));
  old.insertAdjacentHTML("afterend", as(old.outerHTML));
  const next = /** @type {HTMLElement} */ (old.nextElementSibling), img = next.querySelector("img") ?? next;
  img.style.visibility = "", img.classList.remove("in"); // (the other's: this one is yet to come)
  img.addEventListener("load", () => { old.remove(); enliven(card); }, { once: true });
  img.addEventListener("error", () => next.remove(), { once: true });
}
/** Calendar's squares are drawn by the page, over its picture, from the days its caption is read from: on New Year's morning too the last row is the year's. Without them the picture stands. */
const squared = /** @type {WeakMap<HTMLElement, any[]>} */ (new WeakMap());
async function squares() {
  const [{ draw: drawn }, { days }, { over }] = await Promise.all([import("./squares.js"), import("./lines.js"), import("./living.js")]), closes = await days();
  for (const card of all(".p.calendar.on:not(.grow *)")) {
    const img = /** @type {HTMLImageElement} */ (card.querySelector("img")), { naturalWidth: w, naturalHeight: h, currentSrc } = img, [of, on] = squared.get(card) ?? [];
    if (!w || (of === closes && on === currentSrc)) continue;
    squared.set(card, [closes, currentSrc]);
    card.querySelector(".over")?.remove();
    const canvas = document.createElement("canvas");
    over({ place: card, img, name: "calendar", lives() {} }, [w, h], [0, 0, w, h], canvas);
    drawn(canvas, closes, w < h ? "tall" : "wide");
  }
}
const again = () => { if (!document.hidden) for (const app of told.keys()) tell(app); };
setInterval(again, 60_000);
document.addEventListener("visibilitychange", again);
addEventListener("online", again);

// ── The pictures: the big one has the line to itself; then a row's, when it is less than half a screen away: first what it shows, then what it is swiped to ──

/** One that doesn't come leaves its tiny copy standing; one asked for anew, as when the screen is turned meanwhile, comes all the same. */
const comes = async (/** @type {HTMLElement} */ card) => {
  // (Its figures say which picture: they are waited for, a little, so that one is fetched and not two. Not on the first screen: there the one the page was written with comes at once.)
  if (card.dataset.views && stands) await Promise.race([told.get(card.dataset.app ?? ""), new Promise((done) => setTimeout(done, 1500))]);
  const img = /** @type {HTMLImageElement} */ (card.querySelector("img")), there = () => img.complete && img.naturalWidth > 0, lives = () => { enliven(card); if (card.matches(".calendar")) squares().catch(() => {}); }; // (days that can't be read are its caption's to tell)
  card.classList.add("on");
  if (card.querySelector(".board")) flaps();
  img.loading = "eager"; // (lazy until here: unseen, it would be fetched all the same)
  img.addEventListener("error", () => { img.style.visibility = "hidden"; }); // (or its broken frame lay over the tiny copy)
  img.addEventListener("load", () => { img.style.visibility = ""; lives(); });
  if (there()) lives();
  else await new Promise((done) => { for (const it of ["load", "error"]) img.addEventListener(it, done, { once: true }); });
};
const near = new IntersectionObserver(async (rows) => {
  const come = rows.filter((it) => it.isIntersecting).map((it) => it.target), cards = come.flatMap((row) => [...all(".p", row)]), shown = cards.filter((it) => it.getBoundingClientRect().left < innerWidth);
  for (const row of come) if (near.unobserve(row), row.querySelector("h2 [data-line]")) told.has("price") || tell("price");
  for (const some of [shown, cards.filter((it) => !shown.includes(it))]) {
    for (const { dataset: { app = "" } } of some) told.has(app) || tell(app);
    await Promise.all(some.map(comes));
    first.resolve(null);
  }
}, { rootMargin: "50% 0%" });
/** @param {ParentNode} [within] */
const dress = (within = document) => { for (const it of all(".row", within)) arrows(it, /** @type {HTMLElement} */ (it.querySelector("ul"))), near.observe(it); };

// ── A mouse or a keyboard: an arrow at each side of the big picture and of every row, and the arrow keys. (A finger swipes: no arrow there.) ──

/** The arrows of what scrolls in a box; one that has nowhere to go is off. @param {HTMLElement} box @param {HTMLElement | null} scroller @param {number} [share] how much of what is seen one press moves */
function arrows(box, scroller, share = 0.8) {
  if (!scroller) return;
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
  const way = e.key === "ArrowLeft" ? -1 : e.key === "ArrowRight" ? 1 : 0, card = upTo(e, ".row .p");
  if (!way || e.metaKey || e.ctrlKey || e.altKey || e.shiftKey) return;
  if (card) { const its = [...all(".p", /** @type {Element} */ (card.closest(".row")))]; its[its.indexOf(card) + way]?.focus(); }
  else if (above) $(way < 0 ? ".big > .before" : ".big > .after").click();
  else return;
  e.preventDefault();
});

// ── "Go back to": the apps last opened from here, newest first, once they fill a phone's row; but none that stands right beside it, in the big picture one comes to or in the next row. Written when one comes to the page, never when one comes back to it: it stands as it was left ──

const KEY = "opened", opened = () => (always.get(KEY) ?? "").split(",").filter((app) => app && document.querySelector(`main .p[data-app="${CSS.escape(app)}"]`));
/** An app's poster once more, small: its upright picture and its name. */
function small(/** @type {string} */ app) {
  const card = /** @type {HTMLElement} */ ($(`main .row:not(#again *) .p[data-app="${app}"]`).cloneNode(true)), [night, day] = (card.dataset.again ?? "").split(" ");
  card.classList.remove("held"), card.removeAttribute("style"), card.querySelector(".t")?.remove(), card.querySelector(".n")?.remove(), card.querySelector(".over")?.remove();
  /** @type {Element} */ (card.querySelector("picture, :scope > img")).outerHTML = day ? `<picture><source media="(prefers-color-scheme: light)" srcset="${day}"><img src="${night}" alt="" draggable="false"></picture>` : `<img src="${night}" alt="" draggable="false">`;
  return `<li>${card.outerHTML}</li>`;
}
const beside = new Set([...all(".scene.front, #again + .row .p")].map((it) => it.dataset.app)), back = opened().filter((app) => !beside.has(app)).slice(0, 8);
if (!left && back.length > 2) $("#again").innerHTML = `<section class="row small-again"><h2>Go back to</h2><ul>${back.map(small).join("")}</ul></section>`;
// (Of the page itself alone: a card on its way to its app lies over it in a copy of all it stood in, grow.js.)
addEventListener("pagehide", () => {
  const page = $("body > main"), lines = [...all("[data-line]", page)];
  tab.set("home-place", JSON.stringify({ top: scrollY, lines: lines.map((it) => it.dataset.line).join(), said: lines.map((it) => it.innerHTML), along: [...all(".shows, .row ul", page)].map((it) => it.scrollLeft), again: $("#again").innerHTML.replace(/<button.*?<\/button>/g, "") }));
});

arrows(big, shows, 1);
/** @type {HTMLImageElement} */ (document.querySelector(".scene.front .pic img")).decode().catch(() => {}).then(() => { tell(BIG[0]); dress(); return first.promise; }).then(() => BIG.forEach((app) => told.has(app) || tell(app)));

// ── A press answers in the next frame, and lets go when the finger turns out to swipe (the browser then cancels it) ──

let held = /** @type {Element | null} */ (null);
const press = (/** @type {Element | null} */ link) => { held?.classList.remove("held"), (held = link), held?.classList.add("held"); };
addEventListener("pointerdown", (e) => { if (e.isPrimary && !e.button) press(upTo(e, "a, button")); });
for (const end of ["pointerup", "pointercancel"]) addEventListener(end, () => press(null));
/** An app opened from here comes back in "Go back to". How its picture grows into it, and back, is grow.js's, fetched once the first screen stands: until then a picture is a plain link. */
addEventListener("click", (e) => {
  const app = upTo(e, "[data-opens]")?.dataset.opens;
  if (app) always.set(KEY, [app, ...opened().filter((a) => a !== app)].join());
}, true);
addEventListener("pageshow", () => press(null));
first.promise.then(() => import("./grow.js"));
