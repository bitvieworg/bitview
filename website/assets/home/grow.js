// @ts-check
// A tapped picture grows from its place until it is the screen, and there the page it opens takes over; back, it shrinks to that place. One rule for every app:
//   a page that begins with the card's own thing tells where it lies there, in home.css: `.NAME-lies > .poster`, NAME on the card and on the top's link as data-lies. It grows into exactly that, and the page comes in under it (Soon's fades in, as its script draws the sun);
//   any other page: the whole picture, its own edges going on around it, and it stays until the page is there; then the one fades into the other (the browser's own change of page: home.css, and page-blocks.mjs in the page).
// The page is asked for at once, and never an empty screen between them, on the way there or back.
//   at rest  --tap--> growing --Escape, or a tap once it is there--> shrinking (the page isn't gone to)
//   growing  --the page comes--> left, full grown
//   left     --back--> shrinking --a tap on it--> growing   --done, or another card's tap--> at rest
//   left     --back by a swipe, the browser has slid the page off it already--> it fades where it is --> at rest
const still = matchMedia("(prefers-reduced-motion: reduce)");
const SETTLES = 480, FRAME = 1000 / 60, W0 = 2 * Math.PI / 350, GOES = 340, LEAD = 2 * FRAME, PRESSED = 40, LONG = 300, FADES = 160, STANDS = 5000, WAITS = 600;  // ms. Apple's spring of 350 without a bounce; by 480 it is within a point of its end, and by GOES near enough for the page to be gone to. LEAD: what the page does now an iPhone shows some 50 ms later, and a way begun at once is first seen well along; with this it is seen from its beginning. The picture is lifted unseen while the finger is still down, once that has lain PRESSED. WAITS: at most so long for the picture its page begins with.
/** @typedef {{ at: number, speed: number }} Pace how far, 0 its place to 1 the screen, and how much further a ms */
/** @typedef {{ card: HTMLAnchorElement, lifted: number, box: HTMLElement, under?: HTMLElement, parts: [HTMLElement, "transform" | "opacity", (p: number) => string][], from: Pace, to: number, since: number, runs: Animation[], pressed: number, back: boolean, lands: boolean, sky: string, foot: string, y: number }} Lifted */
/** @type {Lifted | null} */
let now = null;
/** Lifted, but not seen: the finger is still down. @type {Lifted | null} */
let waits = null;
let goes = false;
/** A page was asked for, and Home hasn't been stayed on since. */
let gone = false;
/** Back by a swipe: the browser moved the page itself. */
let slid = false;

/** @param {Pace} from @param {number} to @param {number} t @returns {Pace} */
function spring(from, to, t) {
  const x = from.at - to, b = from.speed + W0 * x, e = Math.exp(-W0 * t);
  return { at: to + e * (x + b * t), speed: e * (b - W0 * (x + b * t)) };
}

/** Where a tapped card's or, in the top, the front scene's picture is. @param {Element} card */
const framed = (card) => /** @type {HTMLElement} */ (card.matches(".p") ? card : document.querySelector(".scene.front .pic"));
const pictured = (/** @type {Element} */ frame) => /** @type {HTMLImageElement | null} */ (frame.querySelector(":scope > img, picture:last-of-type img"));
/** How much smaller, or in the top larger, a press has it just now. @param {Element} frame */
const pressed = (frame) => parseFloat(getComputedStyle(frame).scale) || 1;
/** What a card's picture grows into: itself, the sharpest there is of it, asked for as the finger comes down. @type {Map<string, HTMLImageElement>} */
const fuller = new Map();
function full(/** @type {HTMLElement} */ card) {
  const img = pictured(framed(card)), now = img?.currentSrc;
  if (!img || !now) return;
  const sets = [img, ...(img.parentElement?.querySelectorAll("source") ?? [])].map((it) => it.srcset.split(",").map((one) => new URL(one.trim().split(" ")[0], document.baseURI).href)), src = sets.find((set) => set.includes(now))?.at(-1);
  if (!src || src === now) return;
  if (!fuller.has(src)) { const it = new Image(); it.src = src; fuller.set(src, it); }
  return fuller.get(src);
}
/** The picture its page begins with, asked for as the finger comes down: with it still on its way the page would show its words and no picture. @type {Map<string, HTMLImageElement | null>} */
const begins = new Map();
function ahead(/** @type {HTMLElement} */ card) {
  const name = card.dataset.lies, from = /** @type {HTMLTemplateElement | null} */ (document.getElementById(`begins-${name}`));
  if (!name || !from) return; // (a Home opened before a release may run the script of after it: its page may have none)
  if (!begins.has(name)) begins.set(name, document.importNode(from.content, true).querySelector("img"));
  return begins.get(name);
}
/** An element once more, with the names of all it stands in around it, so the page's rules dress it as they do the first. @param {Element} it @param {(copy: HTMLElement) => void} change */
function again(it, change) {
  let copy = /** @type {HTMLElement} */ (it.cloneNode(true)); change(copy);
  for (let a = it.parentElement; a && a !== document.body; a = a.parentElement) { const around = /** @type {HTMLElement} */ (a.cloneNode(false)); around.style.display = "contents"; around.append(copy); copy = around; }
  return copy;
}
/** @type {Map<string, { top: string, foot: string, tiny: HTMLCanvasElement }>} */
const read = new Map();
/** The colours a picture has at its upper and its lower edge, and all of it 24 points across, the outermost of them its very edges: read as the finger lands, as drawing a large one takes some frames. @param {HTMLImageElement} img */
function edges(img) {
  const known = read.get(img.currentSrc);
  if (known) return known;
  const c = document.createElement("canvas"), g = /** @type {CanvasRenderingContext2D} */ (c.getContext("2d", { willReadFrequently: true }));
  c.width = 24; c.height = Math.round(24 * img.naturalHeight / img.naturalWidth); g.imageSmoothingQuality = "high"; g.drawImage(img, 0, 0, c.width, c.height);
  // (Drawn whole, so large that two of its points make one here, and cut to the edge: a part asked for by its points is another one where the browser counts them by srcset.)
  const w = img.naturalWidth / 2, h = img.naturalHeight / 2, x = c.width - 1, y = c.height - 1;
  for (const [left, top, wide, high, ...lies] of [[0, 0, 1, c.height, 0, 0, w, c.height], [x, 0, 1, c.height, c.width - w, 0, w, c.height], [0, 0, c.width, 1, 0, 0, c.width, h], [0, y, c.width, 1, 0, c.height - h, c.width, h]]) {
    g.save(); g.beginPath(); g.rect(left, top, wide, high); g.clip(); g.drawImage(img, lies[0], lies[1], lies[2], lies[3]); g.restore();
  }
  const row = (/** @type {number} */ y) => { const all = g.getImageData(0, y, c.width, 1).data; return `rgb(${[0, 1, 2].map((k) => Math.round(all.reduce((sum, v, i) => (i % 4 === k ? sum + v : sum), 0) / c.width)).join(" ")})`; }, it = { top: row(0), foot: row(c.height - 1), tiny: c };
  read.set(img.currentSrc, it);
  return it;
}
/** What lies around a picture that doesn't fill the screen: its own edges going on, above and below it soon only in their colour. Small and stretched, so it is soft. The picture lies at left, top, w by h in a screen of W by H. @param {ReturnType<typeof edges>} of @param {number[]} lies */
function around({ top, foot, tiny }, [left, up, w, h, W, H]) {
  const c = document.createElement("canvas"), g = /** @type {CanvasRenderingContext2D} */ (c.getContext("2d")), k = tiny.width / w;
  c.width = Math.ceil(W * k); c.height = Math.ceil(H * k);
  const x0 = Math.max(0, Math.round(left * k)), y0 = Math.max(0, Math.round(up * k)), x1 = Math.min(c.width, Math.round((left + w) * k)), y1 = Math.min(c.height, Math.round((up + h) * k)), last = tiny.width - 1;
  g.imageSmoothingEnabled = false;
  g.drawImage(tiny, 0, 0, 1, tiny.height, 0, Math.round(up * k), x0, tiny.height); g.drawImage(tiny, last, 0, 1, tiny.height, x1, Math.round(up * k), c.width - x1, tiny.height); g.drawImage(tiny, Math.round(left * k), Math.round(up * k));
  for (const [edge, from, to, colour] of /** @type {[number, number, number, string][]} */ ([[y0, y0, 0, top], [y1 - 1, y1, c.height, foot]])) {
    if (from === to) continue;
    const y = Math.min(from, to), high = Math.abs(to - from), fade = g.createLinearGradient(0, from, 0, from + (to - from) * .7);
    g.drawImage(c, 0, edge, c.width, 1, 0, y, c.width, high);
    fade.addColorStop(0, colour.replace(")", " / 0)")); fade.addColorStop(1, colour); g.fillStyle = fade; g.fillRect(0, y, c.width, high);
  }
  c.style.cssText = `left:${-left}px;top:${-up}px;width:${c.width / k}px;height:${c.height / k}px`;
  return c;
}
/** The poster lifted off the page, at its own place, not seen yet. @param {HTMLAnchorElement} card @returns {Lifted} */
function lift(card) {
  // The frame is what cuts the picture: the card itself, or, in the top, the picture in front.
  const frame = framed(card), img = /** @type {HTMLImageElement} */ (pictured(frame)), looks = getComputedStyle(frame), top = frame !== card, lands = card.dataset.lies !== undefined && img.naturalWidth < img.naturalHeight; // (the top's wide picture is another cut than the one home.css places)
  const box = document.createElement("div");
  box.className = "grow"; box.inert = true; box.style.opacity = ".001"; box.style.top = `${scrollY}px`;
  box.innerHTML = '<div class="dim"></div><div class="cut"><b></b><div class="lies"></div><i></i></div><div class="said"></div><div class="there"><i class="poster"></i></div>';
  const [dim, cut, said, there] = /** @type {HTMLElement[]} */ ([...box.children]), [above, pic, veil] = /** @type {HTMLElement[]} */ ([...cut.children]), c = card.getBoundingClientRect(), f = frame.getBoundingClientRect(), w = card.offsetWidth, h = card.offsetHeight;
  if (!top) said.append(again(card, (it) => { it.querySelectorAll("img:not(.rank img), .t, .over, .board, .flag, .rays, .disc").forEach((x) => x.remove()); it.style.cssText = `position:absolute;top:0;left:0;width:${w}px;height:${h}px;max-width:none;scale:none`; })); // (pressed, as the card is, its copy would be made smaller twice)
  document.body.append(box);
  // Where all of it is: the frame (f), the card (c), the picture as it lies in the frame, and the screen (o), W by H; up: how far that begins above the page's top edge.
  if (lands) there.classList.add(`${card.dataset.lies}-lies`);
  const o = box.getBoundingClientRect(), up = -o.top, W = o.width, H = o.height, [ox, oy] = getComputedStyle(img).objectPosition.split(" ").map((v) => parseFloat(v) / 100);
  // (What a poster shows stands in its upper half, over its name.)
  const [sx, sy] = top ? [ox, oy] : [.5, .25];
  const a = img.getBoundingClientRect(), nw = img.naturalWidth, nh = img.naturalHeight, k0 = Math.max(a.width / nw, a.height / nh), more = full(card);
  const l = lands ? /** @type {HTMLElement} */ (there.firstChild).getBoundingClientRect() : null, large = l ? l.width / nw : Math.min(W / nw, (H - up) / nh);
  const p0 = [a.left + (a.width - nw * k0) * ox, up + a.top + (a.height - nh * k0) * oy], p1 = l ? [l.left, up + l.top] : [(W - nw * large) * sx, up + (H - up - nh * large) * sy];
  pic.style.width = `${nw * large}px`; pic.style.height = `${nh * large}px`;
  const lay = (/** @type {string} */ src) => { const it = new Image(); it.src = src; it.alt = ""; it.decoding = "sync"; pic.append(it); return it; };
  const ends = edges(img);
  if (p1[0] > 1 || p1[1] > 1 || p1[0] + nw * large < W - 1 || p1[1] + nh * large < H - 1) pic.append(around(ends, [p1[0], p1[1], nw * large, nh * large, W, H]));
  lay(img.currentSrc);
  // (What moves on it goes along as it stood at the tap.)
  for (const it of /** @type {NodeListOf<any>} */ (frame.querySelectorAll(".over, video.in"))) {
    const what = it.shadowRoot?.querySelector("canvas, video") ?? it, [x, y, w, h] = it.takes ?? [0, 0, 1, 1], c = document.createElement("canvas");
    c.width = what.videoWidth || what.width; c.height = what.videoHeight || what.height; c.getContext("2d")?.drawImage(what, 0, 0);
    c.style.cssText = `left:${100 * x}%;top:${100 * y}%;width:${100 * w}%;height:${100 * h}%`; pic.append(c);
  }
  for (const it of frame.querySelectorAll(".board")) {
    const copy = /** @type {HTMLElement} */ (it.cloneNode(true)), looks = getComputedStyle(it), [x, y, w, h] = ["x", "y", "w", "h"].map((v) => Number(looks.getPropertyValue(`--row-${v}`)));
    copy.style.cssText = `left:${100 * x}%;top:${100 * y}%;width:${100 * w}%;height:${100 * h}%`; pic.append(copy);
  }
  for (const it of frame.querySelectorAll(".flag, .rays, .disc")) {
    const copy = /** @type {HTMLElement} */ (it.cloneNode(true)), looks = getComputedStyle(it), [x, y, unit] = ["at-x", "at-y", "unit"].map((v) => Number(looks.getPropertyValue(`--${v}`)));
    copy.style.cssText += `;display:${looks.display};left:${100 * x}%;top:${100 * y}%;width:${68.5 * unit}%;--unit:${unit};--d:${nw * large}px;--fine:${12 * large / k0}px;--brief:${looks.getPropertyValue("--brief") || "revert"}`; pic.append(copy); // (--fine, --brief: the minutes' small letters as large as they are on the card, and as few)
  }
  // Its corners grow with it, and so it ends a little beyond the screen: there they are out of sight.
  const s0 = c.width / w, R = (parseFloat(looks.borderTopLeftRadius) || 0) * s0, m = .3 * R * Math.max(W / f.width, H / f.height), Tw = W + 2 * m, Th = H + 2 * m;
  if (more?.complete) pic.querySelector("img")?.after(lay(more.src));
  cut.style.cssText = `width:${Tw}px;height:${Th}px;border-radius:${R * Tw / f.width}px / ${R * Th / f.height}px`;
  // Beyond the picture its own edges go on: behind an iPhone's clock it is the sky.
  above.style.background = ends.top; cut.style.background = ends.foot;
  // (A card's picture fades into its colours at its edges; grown, it has none.)
  const lies = getComputedStyle(img), told = (/** @type {string} */ name) => lies.getPropertyValue(name).trim(), at = (/** @type {number} */ y) => `${(100 * (y - f.top) / f.height).toFixed(2)}%`, fades = (/** @type {string} */ name) => a.height * (parseFloat(told(name)) || 0) / 100;
  veil.hidden = top;
  if (!top) veil.style.background = `linear-gradient(transparent ${at(a.bottom - fades("--to"))}, ${told("--foot")} ${at(a.bottom)}), linear-gradient(${told("--sky") || told("--foot")} ${at(a.top)}, transparent ${at(a.top + fades("--from"))})`;
  const mix = (/** @type {number} */ from, /** @type {number} */ to) => (/** @type {number} */ p) => from + (to - from) * p, n = (/** @type {number} */ v) => v.toFixed(5);
  const x = mix(f.left, -m), y = mix(up + f.top, -m), across = mix(f.width / Tw, 1), high = mix(f.height / Th, 1), size = mix(k0 / large, 1), px = mix(p0[0], p1[0]), py = mix(p0[1], p1[1]);
  // (The frame changes its shape on the way: a picture that fills it from side to side at its place does so all along.)
  const fills = a.left < f.left + 1 && a.right > f.right - 1 && p1[0] < 1 && p1[0] + nw * large > W - 1, held = (/** @type {number} */ p) => {
    const wide = across(p) * Tw, s = fills ? Math.max(size(p), wide / (nw * large)) : size(p), more = (s - size(p)) * large, left = px(p) - more * nw * sx;
    return { s, left: fills ? Math.min(x(p), Math.max(x(p) + wide - nw * large * s, left)) : left, top: py(p) - more * nh * sy };
  };
  box.style.transformOrigin = `${f.left + f.width / 2 - o.left}px ${f.top + f.height / 2 - o.top}px`;
  return { card, box, lifted: performance.now(), from: { at: 0, speed: 0 }, to: 0, since: 0, runs: [], pressed: pressed(frame), back: false, lands: lands && !!ahead(card), sky: ends.top, foot: ends.foot, y: scrollY, parts: [
    [cut, "transform", (p) => `translate(${n(x(p))}px,${n(y(p))}px) scale(${n(across(p))},${n(high(p))})`],
    [pic, "transform", (p) => { const it = held(p); return `translate(${n((it.left - x(p)) / across(p))}px,${n((it.top - y(p)) / high(p))}px) scale(${n(it.s / across(p))},${n(it.s / high(p))})`; }],
    [said, "transform", (p) => { const g = across(p) * Tw / f.width; return `translate(${n(x(p) + (c.left - f.left) * g)}px,${n(y(p) + high(p) * Th - (f.bottom - c.top) * g)}px) scale(${n(s0 * g)})`; }],
    [said, "opacity", (p) => n(Math.max(0, 1 - p * 2.5))],
    [veil, "opacity", (p) => n(1 - p ** 4)], // (to the last: below the picture there is only its colour)
    [dim, "opacity", (p) => n(p * .6)],
    // (The top's picture ends in the page, softly: it comes out of it as it begins to grow.)
    ...(top ? [/** @type {[HTMLElement, "opacity", (p: number) => string]} */ ([cut, "opacity", (p) => n(Math.min(1, p * 6))])] : []),
  ] };
}

/**
 * Its way, from where it is and at the speed it has. It stands at the beginning of it until it is let go (off), moving already for the browser: Safari draws a picture as large as its way will make it only once that has begun.
 * @param {Lifted} it @param {number} to 1: the screen, 0: its place
 */
function send(it, to) {
  const run = it.runs[0], from = run ? spring(it.from, it.to, Math.max(0, Number(run.currentTime ?? 0) - STANDS)) : it.from;
  it.runs.forEach((r) => r.cancel());
  it.from = from; it.to = to;
  // (It was lifted as a finger pressed it, a little smaller or, in the top, larger; whichever way it turns back, it comes to a card nobody presses.)
  if (!to && !it.back) { it.back = true; it.parts.push([it.box, "transform", (p) => `scale(${1 + (1 / it.pressed - 1) * (p < from.at ? 1 - p / from.at : 0)})`]); }
  // A step a frame, worked out beforehand: the browser moves it by itself, whatever the page is busy with.
  const last = Math.round(SETTLES / FRAME), whole = STANDS + SETTLES, steps = Array.from({ length: last + 1 }, (_, i) => ({ offset: (STANDS + i * SETTLES / last) / whole, p: i === last ? to : spring(from, to, i * SETTLES / last).at })), way = [{ offset: 0, p: from.at }, ...steps];
  it.runs = it.parts.map(([part, what, at]) => part.animate(way.map(({ offset, p }) => ({ offset, [what]: at(p) })), { duration: whole, fill: "both" }));
}
/** Lets it go, in so many ms. @param {Lifted} it @param {number} [after] */
function off(it, after = 0) {
  it.since = performance.now() + after;
  it.box.classList.toggle("out", it.to === 1);
  for (const run of it.runs) run.currentTime = STANDS - after;
  if (it.to) go(it);
  else { pin(it, false); const [run] = it.runs; run.finished.then(() => { if (now === it && it.runs[0] === run) rest(); }, () => {}); }
}
/** The colour behind the page, "" its own (home.css): while one page gives way to the other, Safari shows it under its clock and its bar. @param {string} colour */
function behind(colour) { document.documentElement.style.setProperty("--behind", colour); try { colour ? sessionStorage.setItem("behind", colour) : sessionStorage.removeItem("behind"); } catch {} } // (the page that opens keeps it until it is drawn)
/**
 * Pins the picture to the screen, or lets it go again. As one page gives way to the next, Safari (27.2) shows the one that is left as if scrolled to its top, for up to a tenth of a second: the picture, which lies further down, was gone and a scrap of Home's own top stood there.
 * Safari draws nothing that is pinned behind its clock and its bar: there lie the colours of the picture's edges. @param {Lifted} it @param {boolean} on
 */
function pin(it, on) {
  it.under?.remove(); it.under = undefined;
  if (on) {
    it.under = /** @type {HTMLElement} */ (it.box.cloneNode(false));
    it.under.style.cssText += `;position:absolute;top:0;height:calc(${it.y}px + 100lvh + var(--above) + var(--below));background:linear-gradient(${it.foot} ${it.y}px,${it.sky} 0 calc(${it.y}px + 50lvh),${it.foot} 0)`; // (lvh: as tall as .grow, the whole screen)
    it.box.before(it.under);
  }
  // (Of a picture turned round on its way back it shows the card's name and its shade once more, though they have faded out.)
  for (const card of /** @type {NodeListOf<HTMLElement>} */ (it.box.querySelectorAll(".said, .cut > i"))) card.style.visibility = on ? "hidden" : "";
  Object.assign(it.box.style, on ? { position: "fixed", top: "0" } : { position: "", top: `${it.y}px` });
}
/** Stays on Home after all: the page isn't loaded, and what going there cut short is asked for once more (index.html). */
function stay() { if (gone) { gone = false; stop(); /** @type {any} */ (globalThis).askAgain(); } }
/** To the page. @param {Lifted} it */
async function go(it) {
  const { since, card } = it;
  await new Promise((done) => setTimeout(done, since - performance.now() + GOES));
  await Promise.race([ahead(card)?.decode().catch(() => {}), new Promise((done) => setTimeout(done, WAITS))]);
  // (By its link: after location.assign Safari 27.2 lost the page's measures on the way back, home.js.)
  if (now === it && it.to === 1 && it.since === since) { behind(it.foot); pin(it, true); gone = goes = true; card.click(); goes = false; }
}
/** Once three frames in a row have come in time, or after half a second. */
async function calm() {
  for (let last = performance.now(), until = last + 500, fine = 0; fine < 3 && last < until;) { await new Promise(requestAnimationFrame); const t = performance.now(); fine = t - last < 26 ? fine + 1 : 0; last = t; }
}
function rest() { now?.under?.remove(); now?.box.remove(); now = null; behind(""); }

// (What the page it opens runs first is here by then.)
fetch(import.meta.resolve("/assets/home/arrives.js")).catch(() => {});

addEventListener("click", (e) => {
  if (goes) return;
  if (now?.to) return e.preventDefault();
  const card = /** @type {HTMLAnchorElement | null} */ (/** @type {Element} */ (e.target).closest?.("a:is(.p, .lead)[data-opens]"));
  if (now) rest();  // another one, while the last still settles
  // A key asks for no movement (detail 0), a new tab opens behind, and a picture that isn't in yet has nothing to grow.
  if (!card || still.matches || e.defaultPrevented || e.button || !e.detail || e.metaKey || e.ctrlKey || e.shiftKey || e.altKey || !pictured(framed(card))?.naturalWidth) return;
  e.preventDefault();
  begin(card);
});
/** @param {HTMLAnchorElement} card */
function begin(card) {
  if (waits?.card !== card) { drop(); waits = lift(card); send(waits, 1); }
  clearTimeout(presses);
  now = /** @type {Lifted} */ (waits); waits = null;
  now.box.inert = false; now.box.style.opacity = "";
  // (The card went on giving way after it was lifted: it begins as small as that is by now.)
  now.box.animate({ transform: [`scale(${pressed(framed(card)) / now.pressed})`, "none"] }, { delay: LEAD, duration: FADES, easing: "ease-out", fill: "backwards" });
  off(now, LEAD);
}
/** On its way there: back, and the page isn't gone to. On its way back: there again. */
function turn() {
  if (!now) return;
  send(now, now.to ? 0 : 1); off(now);
  if (!now.to) stay();
}
// (A double tap means one: on the way there a tap turns it only once it has arrived and the page is long in coming.)
let presses = 0, scrolled = -Infinity, landed = [0, 0];
addEventListener("scroll", () => { scrolled = performance.now(); }, { capture: true, passive: true });
function drop() { clearTimeout(presses); waits?.box.remove(); waits = null; }
addEventListener("pointerdown", (e) => {
  const card = /** @type {HTMLAnchorElement | null} */ (/** @type {Element} */ (e.target).closest?.("a:is(.p, .lead)[data-opens]")), img = card && pictured(framed(card));
  drop(); landed = [e.clientX, e.clientY];
  if (!e.isPrimary || now || still.matches || !card || !img?.naturalWidth) return;
  full(card); edges(img); ahead(card);
  presses = setTimeout(() => { waits = lift(card); send(waits, 1); }, PRESSED);
}, { passive: true });
addEventListener("pointercancel", drop);  // (it scrolls)
// A finger lifted where it came down begins it, without its click: an iPhone tells of that 42 to 61 ms later, and now and then not at all, as something came up under the finger. (One that stopped a scroll, one of two, or one that lay LONG was no plain tap: whatever that is, its click says.)
addEventListener("pointerup", (e) => {
  if (waits && e.isPrimary && e.pointerType === "touch" && performance.now() - waits.lifted < LONG && waits.lifted - scrolled > 200 && Math.hypot(e.clientX - landed[0], e.clientY - landed[1]) < 10) return begin(waits.card);
  clearTimeout(presses); presses = setTimeout(drop, 100);  // (by then the click has taken it)
});
addEventListener("pointerdown", (e) => { if (now && /** @type {Element} */ (e.target).closest(".grow") && (!now.to || performance.now() - now.since > SETTLES)) turn(); });
addEventListener("keydown", (e) => { if (now?.to && e.key === "Escape") turn(); });
// A page that begins with the picture comes in under it, whole: no fading. (Soon's sun is drawn by its page's script, and isn't there yet: it fades.) One without a picture on its way there is an ordinary link.
/** (Its promise would tell the console.) @param {any} fade */
function skip(fade) { fade?.ready.catch(() => {}); fade?.skipTransition(); }
addEventListener("pageswap", (e) => { if (!now || now.lands) skip(e.viewTransition); });
// Home is left with the picture as its screen, and so it is found on the way back, before anything else is drawn: the page one comes from fades into it, and then it goes.
/** @type {Promise<any> | undefined} */
let comes;
// (From a page that begins with the picture it takes over whole, as that did on the way there: in a fade Safari shows one colour under its clock and its bar, and that picture has two.)
// (Back by a swipe has no transition: WebKit and Chromium leave it out where they have moved the page themselves. Under the finger lay Home as it was left, this picture.)
addEventListener("pagereveal", (e) => { slid = !e.viewTransition; if (!now || now.lands) return skip(e.viewTransition); comes = e.viewTransition?.finished; });
addEventListener("pageshow", (e) => {
  if (e.persisted) gone = false;
  if (!now || !e.persisted) return;
  now.runs.forEach((r) => r.cancel()); now.runs = []; now.from = { at: 1, speed: 0 };
  if (still.matches) return rest();
  // (It stands until the page has woken and draws every frame: on an iPhone the way back had run half before it was seen.)
  const it = now, place = () => { if (Math.abs(scrollY - it.y) > 1) scrollTo({ top: it.y, behavior: "instant" }); };
  send(it, 0);
  // (One time in twenty Safari 27.2 gave the page back whole, but at its top.)
  place(); addEventListener("scroll", place);
  requestAnimationFrame(() => Promise.resolve(comes).then(calm).then(() => { comes = undefined; removeEventListener("scroll", place); if (now !== it || it.to) return; place(); slid ? fade(it) : off(it, 4 * FRAME); }));
});
/** It goes without another movement. @param {Lifted} it */
function fade(it) {
  pin(it, false);
  it.box.style.pointerEvents = "none";
  it.box.animate({ opacity: [1, 0] }, { duration: FADES, easing: "ease-out", fill: "forwards" }).finished.then(() => { if (now === it) rest(); });
}
// Under a finger the cards in view are made ready for it once nothing moves, one a frame, so the first tap begins as soon as any other: their colours read, and each on a layer of its own, as a press else paints it anew
// (Hourglass's kept an iPhone 80 ms). Nothing is fetched for it.
if (matchMedia("(pointer: coarse)").matches) {
  const seen = /** @type {Set<HTMLElement>} */ (new Set()), RESTS = 200;
  let soon = 0;
  const later = () => { clearTimeout(soon); soon = setTimeout(ready, RESTS); };
  async function ready() {
    for (const card of seen) {
      const img = pictured(card);
      if (card.style.willChange || !img) continue;
      if (now || waits || !img.complete || performance.now() - scrolled < RESTS) return later();
      card.style.willChange = "scale";
      if (img.naturalWidth) edges(img);
      await new Promise(requestAnimationFrame);
    }
  }
  const eye = new IntersectionObserver((all) => {
    for (const { target, isIntersecting } of /** @type {(IntersectionObserverEntry & { target: HTMLElement })[]} */ (all)) if (isIntersecting) seen.add(target); else { seen.delete(target); target.style.willChange = ""; }
    later();
  });
  for (const card of document.querySelectorAll("a.p[data-opens]")) eye.observe(card);
}
// (Safari presses a link's :active only on a page that listens for touches.)
addEventListener("touchstart", () => {}, { passive: true });
