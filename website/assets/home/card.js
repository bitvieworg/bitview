// @ts-check
// An app's card: its poster grown over the whole screen, in the app's own colours. Its picture, then its film; one sentence, one number, the way in; under them its subjects
// and what is near it. It has an address (?about=trail): the browser's Back closes it, and so do Escape, the arrow at the top left and a pull down.
import APPS from "./apps.json" with { type: "json" };
import { number } from "./lines.js";
import { CHEVRON, PAUSE, SUBJECTS, dressed, file, named, related, row, shape, still, titled, turned } from "./page.js";
import { broad, filmed, night, say, turn, unload, wanted } from "./turn.js";

/** @typedef {import("./page.js").App} App */
/** Its picture stands this long before its film (ms): whoever opened it asked for this one. How far down, or how fast (px a ms), a pull lets go. */
const PICTURE = 2500, FAR = 110, FAST = 0.5;
/** Each app's name as a drawing, asked for as the finger comes down. @type {Map<string, Promise<string>>} */
const names = new Map();
export function name(/** @type {string} */ app) {
  let svg = names.get(app);
  if (!svg) {
    names.set(app, (svg = fetch(file(`titles/${app}.svg`), { priority: "high" }).then((r) => { if (!r.ok) throw new Error(`titles/${app}.svg: ${r.status}`); return r.text(); })));
    svg.catch(() => names.delete(app)); // (asked for again the next time)
  }
  return svg;
}
const asked = () => { const app = new URLSearchParams(location.search).get("about"); return app && Object.hasOwn(APPS, app) ? /** @type {App} */ (app) : null; };
/** @param {string | null} app */
const address = (app) => { const to = new URL(location.href); app ? to.searchParams.set("about", app) : to.searchParams.delete("about"); return to; };

/** @param {{ behind: () => void, cover: (is: boolean) => void }} hero what runs under it @param {MediaQueryList} reduced @param {() => void} written a row was written: it needs its arrows and its sentences */
export function cards(hero, reduced, written) {
  const card = document.createElement("dialog"), find = (/** @type {string} */ s) => /** @type {HTMLElement} */ (card.querySelector(s));
  let app = /** @type {App | null} */ (null), from = /** @type {HTMLElement | null} */ (null), now = /** @type {ReturnType<typeof turn> | null} */ (null);
  document.body.append(card);

  // ── What stands on it ──

  function write(/** @type {App} */ to) {
    const { own, ground } = dressed(to), it = APPS[to], figure = number(to);
    now?.end();
    app = to;
    card.className = `about${own}`;
    card.dataset.app = to;
    card.style.cssText = document.documentElement.style.cssText = ground; // (what Safari shows behind the clock and its bar is the page's root)
    card.ariaLabel = named(to);
    card.innerHTML = `<div class="page"><div class="first"><a class="whole" href="/${to}/" data-opens="${to}"><div class="pic">${still(to)}</div><div class="says"><h2 aria-label="${named(to)}"></h2><p class="why">${it.why}</p><p class="number${figure ? "" : " none"}">${figure ? told(figure) : ""}</p><span class="open">Open</span></div></a>${PAUSE}</div><p class="kinds">${it.subjects.map((one) => `<a href="#${one}"${SUBJECTS[one].line ? ` data-line="${SUBJECTS[one].line}"` : ""}>${titled(SUBJECTS[one])}</a>`).join("")}</p>${row({ name: "More like this", size: "small", apps: related(to) })}</div><button class="back" aria-label="Back">${CHEVRON}</button>`;
    name(to).then((svg) => { if (app === to) find("h2").innerHTML = svg.replace("<svg", `<svg style="--shape: ${shape(svg)}"`); }, (error) => { console.warn(error); if (app === to) find("h2").textContent = named(to), find("h2").classList.add("plain"); });
    written();
    begin();
  }
  const told = (/** @type {{ figure: string, what: string, waits: boolean }} */ { figure, what, waits }) => `<strong${waits ? ' class="waits"' : ""} style="--long: ${figure.length}">${figure}</strong> <span${waits ? ' class="waits"' : ""}>${what}</span>`;

  // ── Its film: once, then the picture again ──

  function begin(picture = PICTURE) {
    now?.end();
    now = null;
    if (!app) return;
    // (No film, or none until its figure says which: Globe's.)
    const to = app, button = find(".runs"), pic = find(".pic");
    if ((button.hidden = !filmed(to))) return;
    now = turn(pic, app, { picture, over: () => { pic.querySelector("video")?.classList.remove("in"); now = null; say(button, false), (button.hidden = !filmed(to)); } });
    say(button, wanted.is);
    go();
  }
  const go = () => now?.run(wanted.is && card.open && !document.hidden);
  document.addEventListener("visibilitychange", go);
  for (const it of [night, broad]) it.addEventListener("change", () => begin());

  // ── It grows out of its poster, and goes back into it ──

  /** Where its poster stands on the page, if it can be seen there. @param {HTMLElement | null} link */
  function place(link = from) {
    const poster = link?.isConnected ? /** @type {HTMLImageElement | null} */ (link.querySelector("img")) : null, at = poster?.getBoundingClientRect();
    if (!poster || !at || at.bottom < 0 || at.top > innerHeight || at.right < 0 || at.left > innerWidth) return null;
    const scale = at.width / innerWidth, round = parseFloat(getComputedStyle(/** @type {HTMLElement} */ (poster.parentElement)).borderRadius);
    return { poster, look: { transform: `translate(${at.x}px, ${at.y}px) scale(${scale})`, clipPath: `inset(0 0 calc(100% - ${at.height / scale}px) 0 round ${round / scale}px)` } };
  }
  const WHOLE = { transform: "none", clipPath: "inset(0 0 0 0 round 0px)" }, value = (/** @type {string} */ v) => getComputedStyle(document.documentElement).getPropertyValue(v), ms = (/** @type {string} */ v) => parseFloat(value(v));
  /** The poster itself lies on the card while it grows, and gives way to it. @param {HTMLImageElement} poster @param {number[]} opacity */
  function veil(poster, opacity, duration = ms("--slow")) {
    const copy = Object.assign(/** @type {HTMLElement} */ (poster.cloneNode()), { className: "veil" });
    card.append(copy);
    return copy.animate({ opacity }, { duration, fill: "both", easing: "ease-in-out" });
  }
  let moves = /** @type {Animation | null} */ (null);
  /** Opened by a key: only then is the place it goes back to ringed. */
  let keyed = false;
  function open(/** @type {App} */ to, /** @type {HTMLElement | null} */ link = null) {
    from = link;
    if (!card.open) keyed = !!link?.querySelector(":focus-visible");
    moves?.cancel(); // (it may be on its way back)
    card.style.translate = "";
    write(to);
    if (card.open) return void (find(".page").scrollTop = 0);
    const at = reduced.matches ? null : place();
    hero.cover(true);
    card.showModal();
    card.focus({ preventScroll: true });
    go();
    if (!link) return;
    moves = at ? card.animate([at.look, WHOLE], { duration: ms("--slow"), easing: value("--ease") }) : card.animate({ opacity: [0, 1] }, ms("--quick"));
    if (at) veil(at.poster, [1, 1, 0]).onfinish = () => card.querySelector(".veil")?.remove();
  }
  function shut() {
    if (!card.open) return;
    document.documentElement.style.cssText = "";
    hero.behind();
    now?.end();
    now = null;
    // (Opened by its address, or before the page was loaded anew: it goes back into its poster where that is on the screen.)
    from ??= [.../** @type {NodeListOf<HTMLElement>} */ (document.querySelectorAll(`main li[data-app="${app}"]`))].find((it) => place(it)) ?? null;
    app = null;
    const at = reduced.matches ? null : place(), style = getComputedStyle(card), here = { transform: style.transform, translate: style.translate, clipPath: style.clipPath === "none" ? WHOLE.clipPath : style.clipPath };
    moves?.cancel();
    card.querySelector(".veil")?.remove();
    if (at) veil(at.poster, [0, 1, 1], ms("--quick"));
    moves = card.animate(at ? [here, { ...at.look, translate: "none" }] : [{ translate: here.translate, opacity: 1 }, { translate: here.translate, opacity: 0 }], { duration: ms("--quick"), easing: value("--ease"), fill: "both" });
    moves.onfinish = () => {
      moves?.cancel();
      card.style.translate = "";
      card.close();
      unload(card);
      card.replaceChildren();
      hero.cover(false);
      /** @type {HTMLElement | null | undefined} */ (from?.querySelector("[data-about]"))?.focus({ preventScroll: true, focusVisible: keyed });
    };
  }

  // ── Its address: the page's history says what is open ──

  const follow = () => { const to = asked(); to ? to !== app && open(to) : shut(); };
  /** Back to Home: as the browser's own Back does, where it came from there. */
  function back() {
    if (history.state?.card) return history.back();
    history.replaceState(null, "", address(null));
    follow();
  }
  addEventListener("popstate", follow);
  addEventListener("pagehide", () => { now?.end(); unload(card); });
  addEventListener("pageshow", (e) => { if (e.persisted) begin(); follow(); }); // (gone back over both at once, a page kept by the browser hears no popstate)
  card.addEventListener("cancel", (e) => { e.preventDefault(); back(); });
  card.addEventListener("click", (e) => {
    const to = /** @type {Element} */ (e.target), kind = to.closest(".kinds a");
    if (to.closest(".back")) return back();
    if (to.closest(".runs")) {
      if (!now) return (wanted.is = true), begin(0); // (it has played: once more, from its start)
      wanted.is = !wanted.is;
      say(find(".runs"), wanted.is);
      return go();
    }
    if (!kind) return;
    e.preventDefault();
    from = null; // (it fades: the page behind it stands at that row)
    document.getElementById(/** @type {string} */ (kind.getAttribute("href")).slice(1))?.scrollIntoView({ block: "center", behavior: "instant" });
    back();
  });

  // ── Pulled down from its top it comes along, and lets go ──

  let start = /** @type {{ x: number, y: number, t: number } | null} */ (null), pulled = 0;
  card.addEventListener("touchstart", (e) => { const [one] = e.touches; start = e.touches.length === 1 && find(".page").scrollTop <= 0 ? { x: one.clientX, y: one.clientY, t: e.timeStamp } : null; pulled = 0; }, { passive: true });
  card.addEventListener("touchmove", (e) => {
    if (!start) return;
    const [one] = e.touches, down = one.clientY - start.y;
    if (!pulled && (down < 0 || Math.abs(one.clientX - start.x) > down)) return void (start = null);
    pulled = Math.max(0, down);
    card.style.translate = `0 ${pulled}px`;
  }, { passive: true });
  for (const end of ["touchend", "touchcancel"]) card.addEventListener(end, (e) => {
    if (!start || !pulled) return;
    if (end === "touchend" && (pulled > FAR || pulled / (e.timeStamp - start.t) > FAST)) back();
    else card.animate({ translate: [`0 ${pulled}px`, "0 0"] }, { duration: ms("--slow"), easing: value("--ease") }), (card.style.translate = "");
    start = null;
  });

  if (asked()) follow();
  return {
    /** @param {App} to @param {HTMLElement} link the poster it grows out of */
    open(to, link) {
      history.pushState({ card: true }, "", address(to));
      open(to, link);
    },
    /** A figure has come. @param {string} of */
    tell(of) {
      const p = card.querySelector(".number"), it = number(of);
      if (!p || of !== app) return;
      if (turned(find(".pic"), app)) begin();
      p.classList.toggle("none", !it);
      if (it) p.innerHTML = told(it);
    },
  };
}
