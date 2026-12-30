// @ts-check
// The page's opening: the latest blocks, newest first, each a card with the pool that found it on a black lid over a body in that
// pool's colour, filled as far as the block is full. The block not found yet stands first, a dashed outline counting the wait. When
// it is found, that outline is what turns into the block: lid and body close over it where it stands, then the row makes one step
// and leaves the outline behind, counting from zero.
import * as data from "./data.js";
import { blockFacts, el, grouped, logo, tint, when } from "./kit.js";
import { countryOf } from "/assets/pools/places.js";
import { reduced } from "/modules/bitview-motion/reduced.js";

/** The arrival, in ms: the lid and the body close, the block stands to be read, the row steps. */
const CLOSE = 460, STAND = 380, STEP = 560;
const OUT = "cubic-bezier(0.23, 1, 0.32, 1)", IN_OUT = "cubic-bezier(0.77, 0, 0.175, 1)";
/** More blocks than this at once is a catch-up, never a show. */
const SHOWN = 3;

/** A fee rate in sat/vB: two digits under 1, whole from 10. */
const number = (/** @type {number} */ v) => (v < 1 ? v.toFixed(2) : v < 10 ? v.toFixed(1) : String(Math.round(v)));
const rate = (/** @type {number} */ v) => [number(v), el("small", {}, " sat/vB")];
/** A wait as a clock: minutes and seconds, hours once there are some. */
const clock = (/** @type {number} */ s) => `${s >= 3600 ? `${Math.floor(s / 3600)}:${String(Math.floor(s / 60) % 60).padStart(2, "0")}` : Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}`;

/** The belt: a sideways list of the latest blocks that reads older ones as its end nears; `add` brings in new ones. */
export function belt(/** @type {any[]} */ first, /** @type {(height: number) => Promise<any[]>} */ older) {
  let tip = first[0];
  /** The cards of blocks listed newest first, the first of them older than `before`. */
  const cards = (/** @type {any[]} */ blocks, before = Infinity) => blocks.map((b) => (before = Math.min(before, b.timestamp), card(b, before)));
  /** A block's card. (Miners date their own blocks, not always in order: none is shown as newer than the block after it, found by `before`.) */
  const card = (/** @type {any} */ raw, before = Infinity) => {
    const b = blockFacts(raw), known = b.slug !== "unknown", country = countryOf(b.slug, "office");
    return el("li", {}, el("a", { className: tint(b.slug), href: `/explorer/block/${b.height}`, ariaLabel: `Block ${grouped(b.height)}, found by ${known ? b.name : "a miner with no known pool"}${country ? `, ${country}` : ""}` },
      el("span", { className: "lid" },
        el("span", { className: "who" }, known ? logo(b.slug, b.name, "dark") : null, el("span", { className: "by" }, el("b", {}, b.name), country ? el("small", {}, country) : null)),
        el("span", { className: "row" }, el("span", { className: "go" }, grouped(b.height)), when(Math.min(b.time, before), true))),
      el("span", { className: b.full < 0.5 ? "body light" : "body", style: { "--full": b.full } },
        el("strong", {}, ...(b.empty ? ["Empty"] : rate(b.median))),
        el("span", { className: "row" }, el("span", {}, b.empty ? "no payment" : `${grouped(b.txs)} tx`), el("span", {}, `${b.reward.toFixed(2)} BTC`)))));
  };

  // (The outline is drawn whole from the start and the waiting payments written in when they come: a card that came later would push
  // every block aside.)
  const waited = el("time", {}), height = el("span", {}, grouped(tip.height + 1)), said = el("span", { className: "since" }), queued = el("span", {}, " ");
  const next = el("li", { className: "next" }, el("div", {}, el("span", { className: "lid" }, el("b", {}, "Next block"), height), el("span", { className: "body" }, said, el("strong", {}, waited), queued)));
  // Over the belt, the pace: 6 blocks an hour is what the difficulty is set for, drawn as six slots, one filled for each block.
  const found = first.map((b) => b.timestamp), pace = el("h2", {});
  /** The time the outline counts from: held while a block closes over it. */
  let since = tip.timestamp, lost = false;
  const tick = () => {
    const now = Date.now() / 1000, hour = found.filter((t) => now - t < 3600).length;
    waited.className = now - since < 3600 ? "" : "hours";
    waited.textContent = clock(Math.max(0, Math.floor(now - since)));
    said.textContent = lost ? "No connection. Last block" : "since the last";
    pace.textContent = `${hour === 1 ? "1 block" : `${hour || "No"} blocks`} in the past hour`;
  };
  /** A block the waiting payments would fill after the next: its place, its fee, and when, at ten minutes a block. The last stands for all behind it. */
  const later = (/** @type {any} */ m, /** @type {number} */ n, /** @type {boolean} */ last) => {
    const behind = last ? Math.ceil(m.blockVSize / 1e6) - 1 : 0;
    return el("li", { className: "next later" }, el("div", {}, el("span", { className: "lid" }, el("b", {}, behind > 0 ? `${grouped(behind + 1)} more` : `In ${n + 1} blocks`), el("span", {}, grouped(tip.height + n + 1))),
      el("span", { className: "body" }, el("span", { className: "since" }, behind > 0 ? "waiting" : `about ${(n + 1) * 10} min`), el("strong", {}, number(m.medianFee)), el("span", {}, "sat/vB"))));
  };
  const more = el("li", { className: "more", ariaHidden: "true" }), list = el("ol", { className: "belt", tabIndex: 0, ariaLabel: "The latest blocks, newest first, after the one not found yet" }, next, cards(first), more);
  let oldest = /** @type {number} */ (first.at(-1).height), asking = false;
  new IntersectionObserver(async ([entry]) => {
    if (!entry.isIntersecting || asking || oldest <= 0 || list.children.length > 200) return;
    asking = true;
    const past = await older(oldest - 1).catch((error) => (console.error(error), []));
    if (past.length) more.before(...cards(past, Number(/** @type {HTMLElement} */ (more.previousElementSibling?.querySelector(".ago"))?.dataset.at))), (oldest = past.at(-1).height);
    asking = false;
  }, { root: list, rootMargin: "0px 600px 0px 0px" }).observe(more);
  const gap = () => parseFloat(getComputedStyle(list).columnGap), home = () => next.offsetLeft - parseFloat(getComputedStyle(list).paddingLeft);

  // (The projected blocks stand left of the outline, furthest first: scrolling left shows what waits, right what was found.)
  let placed = false;
  async function expect() {
    // (None stands there while the server can't tell what waits.)
    const told = await data.get("/api/v1/fees/mempool-blocks").catch(data.untold), [soon, ...rest] = told ?? [], was = home(), waiting = rest.map((/** @type {any} */ m, /** @type {number} */ i) => later(m, i + 1, i === rest.length - 1)).reverse();
    for (const li of list.querySelectorAll(".later")) li.remove();
    next.before(...waiting);
    const by = placed ? home() - was : home() - list.scrollLeft;
    if (by) list.scrollLeft += by;
    (placed = true), (start = home());
    queued.textContent = soon ? `${grouped(soon.nTx)} tx in it` : told ? "nothing waits" : "\u00a0";
  }

  // What a finger holds never moves: a finger down, or a row still gliding from one, keeps new blocks out until it rests.
  let down = false, gliding = false;
  /** @type {(() => void) | undefined} */
  let rested;
  /** @type {Animation[]} */
  let playing = [];
  const free = () => !down && !gliding && (rested?.(), (rested = undefined)), rest = () => (down || gliding ? new Promise((done) => (rested = () => done(undefined))) : undefined);
  list.addEventListener("pointerdown", () => ((down = true), playing.forEach((a) => a.pause())));
  for (const type of ["pointerup", "pointercancel"]) addEventListener(type, () => down && ((down = false), playing.forEach((a) => a.play()), setTimeout(free, 80)));
  // (A touch the browser takes for a scroll ends in pointercancel while the finger still moves the row: the scroll says when it ends.)
  list.addEventListener("scroll", () => (gliding = true), { passive: true });
  list.addEventListener("scrollend", () => ((gliding = false), free()));

  // (Kept in cards, not pixels: when a turn of the phone resizes every card, the one at the start stays there.)
  let wide = 0, start = 0;
  new ResizeObserver(() => {
    if (next.offsetWidth === wide) return;
    const at = wide ? (list.scrollLeft - start) / wide : 0;
    (wide = next.offsetWidth), playing.forEach((a) => a.finish()), (start = home()), (list.scrollLeft = start + at * wide);
  }).observe(list);

  /** Whether the outline is on screen, so there is something to turn into the block. */
  const watched = () => list.scrollLeft <= home() + 8 && list.getBoundingClientRect().bottom > 0 && list.getBoundingClientRect().top < innerHeight;
  /** One block in its place, all still. A row scrolled on to older blocks keeps them where they are. */
  function put(/** @type {any} */ block) {
    const away = list.scrollLeft > home() + 8, end = list.scrollWidth;
    next.after(card(block));
    for (const ago of /** @type {NodeListOf<HTMLElement>} */ (list.querySelectorAll(".ago"))) if (Number(ago.dataset.at) > block.timestamp) ago.dataset.at = block.timestamp;
    if (away) list.scrollLeft += list.scrollWidth - end;
    found.push(block.timestamp), (tip = block);
    return /** @type {HTMLElement} */ (next.nextElementSibling);
  }
  /** The outline turns into the block, then the row steps. */
  async function show(/** @type {any} */ block) {
    // (Asked once for all: the outline's own width and gap is the step; a block wider than its outline first pushes the row by the rest.)
    const step = next.offsetWidth + gap(), li = put(block), whole = li.offsetWidth + gap(), after = /** @type {HTMLElement[]} */ ([...list.children].slice([...list.children].indexOf(li) + 1, [...list.children].indexOf(li) + 14));
    height.textContent = grouped(block.height);
    const total = CLOSE + STAND + STEP, a = CLOSE / total, b = (CLOSE + STAND) / total, at = (/** @type {number} */ x) => ({ transform: `translateX(${x}px)` });
    if (reduced()) playing = [li.animate({ opacity: [0, 1] }, { duration: 200, easing: "ease" })];
    else {
      const [lid, body] = /** @type {HTMLElement[]} */ ([.../** @type {HTMLElement} */ (li.firstElementChild).children]);
      li.classList.add("arriving");
      playing = [
        li.animate([at(-step), { ...at(-step), offset: b, easing: IN_OUT }, at(0)], { duration: total }),
        lid.animate({ transform: ["translateY(-101%)", "none"] }, { duration: CLOSE, easing: OUT }), body.animate({ transform: ["translateY(101%)", "none"] }, { duration: CLOSE, easing: OUT }),
        ...after.map((x) => x.animate([{ ...at(-whole), easing: IN_OUT }, { ...at(-step), offset: a }, { ...at(-step), offset: b, easing: IN_OUT }, at(0)], { duration: total })),
      ];
      // (Under the closed block, unseen, the outline starts over.)
      await Promise.all([playing[1].finished, playing[2].finished]);
    }
    (since = block.timestamp), (height.textContent = grouped(block.height + 1)), tick();
    await Promise.all(playing.map((x) => x.finished));
    (playing = []), li.classList.remove("arriving");
  }
  /** @type {Promise<unknown>} */
  let line = Promise.resolve();
  return {
    node: el("section", { className: "opening" }, el("div", { className: "pace" }, pace, el("span", { className: "aim" }, "usually 6")), list),
    /** Fills in what waits, once the belt is on the page, and keeps it and the wait current. */
    start() {
      tick(), expect().catch(console.error);
      let beat = 0;
      const ticking = setInterval(() => (list.isConnected ? 0 : clearInterval(ticking)) || document.hidden || (tick(), ++beat % 15 || playing.length || down || gliding || expect().catch(console.error)), 1000);
    },
    /** Says on the outline that the page has lost the server, so its count isn't read as a long wait. */
    lose(/** @type {boolean} */ now) {
      (lost = now), tick();
    },
    /**
     * New blocks, newest first. Each is shown arriving, one after the other, when the page has watched all along (`live`) and the
     * outline is on screen; else they are put in place. `landed` is called as each stands in the row.
     */
    add(/** @type {any[]} */ blocks, /** @type {boolean} */ live, /** @type {(block: any, seen: boolean) => void} */ landed) {
      return (line = line.then(async () => {
        const fresh = blocks.filter((b) => b.height > tip.height).reverse();
        for (const block of fresh) {
          await rest();
          const seen = live && fresh.length <= SHOWN && watched();
          if (seen) await show(block);
          else put(block), (since = block.timestamp), (height.textContent = grouped(block.height + 1)), tick();
          landed(block, seen);
        }
        if (fresh.length) await expect();
      }).catch(console.error));
    },
  };
}
