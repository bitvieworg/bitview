// @ts-check
/** The Catalog: the front, a subject, a number, and the search's answers. Each has its own address and is written whole from it;
 * links, Back, Forward and scrolling are the browser's own. */
import { hill, weeksOf } from "./line.js";
import { answers, brief, choicesOf, chosen, count, daily, daySaid, extra, drawable, fetchLines, files, find, fullDay, gloss, inside, known, lineName, lineOf, linesOf, lives, numberOf, offers, per, plainest, span, spot, subjects, title, today, whoseIn, whoseOf, windows, saysOf, livePrice, moves, read, stale, forget, watchPrice } from "./numbers.js";
import { pictures } from "./pictures.js";
import { renew } from "./renew.js";
import { lineOn, toneOf } from "./tones.js";
import { begins, change, dateOf, dayOf, marks, momentOf, shortDate, single, standing, write, datesOf } from "./values.js";

/** @typedef {import("./numbers.js").Shown} Shown @typedef {import("./numbers.js").Subject} Subject */

/** How wide a figure is, in digits, its unit at the smaller size it has. @param {string} said */
const wide = (said) => { const unit = said.match(/^[−<$]*[\d.,]+[KMBT%×]?( [^\d]*)$/)?.[1] ?? ""; return (digits(said.slice(0, said.length - unit.length)) + 0.56 * digits(unit)).toFixed(1); };
const digits = (/** @type {string} */ said) => [...said].reduce((sum, c) => sum + (/[.,’ ]/.test(c) ? 0.5 : c === "%" ? 1.4 : /[A-Z×−]/.test(c) ? 1.15 : 1), 0);
const safe = (/** @type {unknown} */ text) => String(text).replace(/[&<>"]/g, (c) => `&#${c.charCodeAt(0)};`);
const slug = (/** @type {string} */ text) => text.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "");
const get = (/** @type {string} */ q, /** @type {ParentNode} */ from = document) => /** @type {HTMLElement} */ (from.querySelector(q));
/** (The client asks a silent server again for a minute: after a few seconds one is told so.) */
const LATE = 5000, STILL = "This takes longer than usual. Still trying.";
const main = get("main"), nav = get("nav"), form = get("form"), input = /** @type {HTMLInputElement} */ (get("input"));

/** Every address there is: /catalog/, /catalog/fees/, /catalog/fees/?in=<section>, /catalog/fees/<number>/. */
const HOME = "/catalog/";
const { navigation } = window;
/** @param {Subject} s @param {string} [id] a number's @param {{ of?: string, in?: string }} [ask] whose coins, and which of its sections: words as slugs */
const address = (s, id = "", ask = {}) => { const query = new URLSearchParams(Object.entries(ask).filter(([, word]) => word)); return `${HOME}${s.slug}/${id && `${id}/`}${query.size ? `?${query}` : ""}`; };
const ofNumber = (/** @type {Shown} */ x) => address(x.s, x.n[0]);
const searching = (/** @type {string} */ typed) => `${HOME}?q=${encodeURIComponent(typed)}`;

/* ---- a row: the one form of the front, the folders and the search ---- */

/** A value, its unit apart so that it can stand smaller. @param {string} said */
const parts = (said) => { const [, n, unit] = said.match(/^([−<$]*[\d.,]+[KMBT%×]?)( [^\d]*)?$/) ?? [said, said]; return `${safe(n)}${unit ? `<i>${safe(unit)}</i>` : ""}`; };
/** A history as a line on the area under it, down to zero, in a box 1000 wide and 100 tall. It starts where it starts: the years before it are empty. @param {ReturnType<typeof hill>} life @param {number} [from] its first step with something to show */
const drawing = ({ points, floor, top }, from = 0) => {
  const zero = (floor > 0 ? 100 : 100 + (floor / (top - floor || 1)) * 100).toFixed(2), shown = points.slice(Math.max(0, from - 1)), line = `M${shown.map(([x, y]) => `${(x * 1000).toFixed(1)} ${(100 - y * 100).toFixed(2)}`).join("L")}`;
  return `<svg viewBox="0 0 1000 100" preserveAspectRatio="none" aria-hidden="true"><path class="area" d="${line}V${zero}H${((shown[0]?.[0] ?? 1) * 1000).toFixed(1)}Z"/><path class="edge" d="${line}"/></svg>`;
};
/** A number's whole life, small: every row's from the first day of 2009 to today, so all stand under one another. @param {string} id */
const small = (id) => { const life = lives.get(id), now = today.get(id)?.value; return life?.some((v) => v) ? drawing(hill(life, typeof now === "number" ? now : life[life.length - 1], { first: true }), begins(life)) : ""; };

/** What stands behind a row's name: its line without the figure, which stands under it; where the figure is amid the words, "this" is in its place. @param {string} line @param {unknown} value */
const around = (line, value) => (line.startsWith("#") ? line.slice(1) : ` ${line.replace("#", "this")}`).replace(/\{(.*?)\|(.*?)\}/, Number(value) < 0 ? "$1" : "$2");
/** @typedef {{ to: string, name: string, line: string, id?: string, price?: boolean, tone?: string }} Row where it leads; its name, and the words after it, # in them for the figure; id: the number whose figure and history it has, none for a row of words; tone: its colour
 * @type {Map<string, Row>} the rows that stand, by their number */
const rows = new Map();
/** A row's figure and words for one value. @param {Row} row @param {any} value @returns {[figure: string, words: string]} */
const said = ({ id = "", line }, value) => { const now = today.get(id), text = !now ? "…" : now.type ? brief(now.type, value) : "none"; return [`<span style="--letters:${wide(text)}">${parts(text)}</span>`, around(line, now ? value : 1)]; };
/** How a row's number differs from what it was. @param {Row} o */
const sinceIn = ({ id = "" }) => { const now = today.get(id), days = daily.get(id); return (now && days && change(now.type, days, now.value)?.says) || ""; };
/** @param {Row} o */
const row = (o) => {
  const { to, name, line, id = "" } = o;
  if (!id) return `<a class="row bare" href="${to}"><p><b>${name}</b>${safe(line)}</p></a>`;
  const [figure, words] = said(o, today.get(id)?.value);
  rows.set(id, o);
  return `<a class="row" href="${to}" draggable="false" data-id="${id}"${ticks(id)}${o.tone ? ` style="${o.tone}"` : ""}><p><b>${name}</b><span>${safe(words)}</span></p><strong>${figure}</strong><small>${sinceIn(o)}</small><span class="plot">${small(id)}</span></a>`;
};
const SINCE = Date.UTC(2009, 0, 1);
/** Rows over one line of years. @param {Row[]} all */
const table = (all) => {
  if (!all.length) return "";
  const place = (/** @type {number} */ year) => ((Date.UTC(year, 0, 1) - SINCE) / (Date.now() - SINCE)) * 100, years = Array.from({ length: new Date().getUTCFullYear() - 2009 }, (_, i) => 2010 + i).filter((y) => place(y) < 97);
  const drawn = all.filter((o) => o.id), bare = all.filter((o) => !o.id).map(row).join("");
  return `${drawn.length ? `<div class="rows"><time class="day"></time>${drawn.map(row).join("")}<i class="at"></i><div class="years" aria-hidden="true">${years.map((y) => `<time class="${y % 4 ? (y % 2 ? "odd" : "even") : ""}" style="--x:${place(y).toFixed(2)}%">${y}</time>`).join("")}</div></div>` : ""}${bare}`;
};
/** A number as a row. One that isn't the plainest of its kind says over how long it is counted: "Fees in a year"; words its name already ends with aren't said again. @param {Shown} x @param {string} [name] @returns {Row} */
const rowOf = (x, name = x.p.each ? title(x).name : lineName(x.p)) => {
  const line = lineOf(x), over = plainest(x) ? "" : per(x), note = gloss(x);
  return { to: ofNumber(x), name: over && !name.endsWith(over) ? `${name} ${over}` : name, line: line !== "#" ? (name.endsWith(line.slice(1)) ? "#" : line) : note ? `# ${note}` : "#", id: drawable(x) ? x.n[0] : "", tone: toneOf(x.s.slug, shadeOf(x)) };
};
/** Which shade of its subject's a number has: they take turns down its folder, and a number keeps its own wherever it stands. @param {Shown} x */
const shadeOf = (x) => { const { first, rest } = folderOf(x.s, x.file, 0); return Math.max(0, ...[first, ...rest.map((g) => g.shown)].map((shown) => shown.findIndex((y) => y.p === x.p))); };
/** As a search shows it: by its full name, and whose it is, or of which subject where nothing else is said. (Where the full name already says which of its kind it is, what is said of all of them follows, not its own line, which says that again.) @param {Shown} x @returns {Row} */
const answerOf = (x) => { const { name } = title(x), o = rowOf(x, name); if (x.p.own?.[x.n[0]] && x.p.line && name !== x.p.name) o.line = x.p.line.replace("# ", "#, "); return whoseOf(x) ? { ...o, line: `#, ${whoseOf(x)}` } : o.line === "#" ? { ...o, line: `# in ${x.s.name}` } : o; };

/** Sees the rows come near. @type {IntersectionObserver | undefined} */
let sight;
/** Reads what the rows in sight, or nearly, show. @param {Shown[]} shown */
function fill(shown) {
  sight?.disconnect();
  const by = new Map(shown.map((x) => [x.n[0], x]));
  const seen = (sight = new IntersectionObserver(async (entries) => {
    const near = entries.filter((e) => e.isIntersecting).map((e) => /** @type {HTMLElement} */ (e.target)), of = (/** @type {HTMLElement} */ a) => /** @type {Shown} */ (by.get(a.dataset.id ?? ""));
    if (!near.length) return;
    near.forEach((a) => seen.unobserve(a));
    const lacking = new Set(near);
    await fetchLines(asked(near.map(of)), { kept: () => lacking.forEach((a) => known(a.dataset.id ?? "") && lacking.delete(a) && fillRow(a)) }).catch(() => {});
    // (Asked again in a while, never at once: a server that doesn't answer isn't helped by a thousand questions.)
    if (lacking.size) setTimeout(() => seen === sight && lacking.forEach((a) => a.isConnected && seen.observe(a)), 5000);
  }, { rootMargin: "400px" }));
  main.querySelectorAll("a[data-id]").forEach((a) => by.has(/** @type {HTMLElement} */ (a).dataset.id ?? "") && !known(/** @type {HTMLElement} */ (a).dataset.id ?? "") && seen.observe(a));
}
/** Writes a row's figure, words and history once they are read. @param {HTMLElement} a */
function fillRow(a) {
  const id = a.dataset.id ?? "", o = rows.get(id);
  if (!o || !a.isConnected) return;
  const [figure, words] = said(o, today.get(id)?.value); get("strong", a).innerHTML = figure; get("p span", a).textContent = words; get("small", a).textContent = sinceIn(o); get(".plot", a).innerHTML = small(id);
}
/** What rows need read. @param {Shown[]} all */
const asked = (all) => all.filter(drawable).map((x) => ({ id: x.n[0], dated: x.p.dated, share: x.p.share, full: fullDay(x), of: x.p.of }));

/* ---- one day in every row: a finger slides along any history, or the mouse rests on it ---- */
{
  let from = /** @type {{ x: number, y: number } | null} */ (null), slid = false;
  const now = () => {
    if (!main.classList.contains("read")) return;
    main.classList.remove("read");
    write_(null);
    dispatchEvent(new Event("price")); // (a price that came meanwhile is heard now)
  };
  /** Writes every row in the window for a day, or for now. @param {number | null} share how far along its life, 0 to 1 */
  const write_ = (share) => {
    for (const a of /** @type {NodeListOf<HTMLElement>} */ (main.querySelectorAll(".row[data-id]"))) {
      const { top, bottom } = a.getBoundingClientRect(), id = a.dataset.id ?? "", o = rows.get(id), days = daily.get(id), weeks = lives.get(id);
      if (!o || !weeks || (share != null && (bottom < 0 || top > innerHeight))) continue;
      const [figure, words] = said(o, share == null ? today.get(id)?.value : days ? days[Math.min(days.length - 1, dayAt(share))] : weeks[Math.round(share * (weeks.length - 1))]);
      get("strong", a).innerHTML = figure;
      get("p span", a).textContent = words;
    }
    const heading = main.querySelector("h1 [data-day]");
    if (heading) heading.textContent = share == null ? daySaid(0) : `on ${shortDate(dayAt(share))}`;
  };
  const last = () => Math.max(0, ...[...daily.values()].map((d) => d.length), ...[...lives.values()].map((w) => 7 * w.length - 6)) - 1, dayAt = (/** @type {number} */ share) => Math.round(share * last());
  const at = (/** @type {PointerEvent} */ e) => {
    const plot = /** @type {Element} */ (e.target).closest?.(".plot") ?? main.querySelector(".plot");
    if (!plot || last() < 0) return;
    const { left, width } = plot.getBoundingClientRect(), share = Math.max(0, Math.min(1, (e.clientX - left) / width));
    if (share > 0.995) return now();
    main.classList.add("read");
    main.style.setProperty("--day", share.toFixed(4));
    write_(share);
    main.querySelectorAll(".day").forEach((t) => (t.textContent = shortDate(dayAt(share))));
  };
  main.addEventListener("pointerdown", (e) => { slid = false; from = e.pointerType !== "mouse" && /** @type {Element} */ (e.target).closest(".plot") ? { x: e.clientX, y: e.clientY } : null; });
  // (A finger that scrolls or presses reads nothing: it reads once it goes sideways, and then opens nothing as it lifts.)
  main.addEventListener("pointermove", (e) => {
    if (e.pointerType === "mouse") return /** @type {Element} */ (e.target).closest(".plot") ? at(e) : now();
    if (from && !slid && Math.abs(e.clientX - from.x) > 7 && Math.abs(e.clientX - from.x) > Math.abs(e.clientY - from.y)) slid = true;
    if (slid) at(e);
  });
  for (const end of ["pointerup", "pointercancel", "pointerleave"]) main.addEventListener(end, (e) => { if (end === "pointerup" && /** @type {PointerEvent} */ (e).pointerType === "mouse") return; from = null; now(); });
  main.addEventListener("click", (e) => { if (slid) e.preventDefault(), e.stopPropagation(); slid = false; }, true);
}

/** A choice as every form has it. @param {string} label @param {{ to: string, word: string, on: boolean, group?: string }[]} all */
const select = (label, all) => `<label>${label}<select autocomplete="off" aria-label="${label || "Counted"}">${Object.entries(Object.groupBy(all, (o) => o.group ?? "")).map(([name, some]) => { const options = some?.map((o) => `<option value="${o.to}"${o.on ? " selected" : ""}>${o.word}</option>`).join(""); return name ? `<optgroup label="${name}">${options}</optgroup>` : options; }).join("")}</select></label>`;
/** Whose coins or which addresses. @param {Shown} x any of the subject's numbers @param {number} now @param {(x: Shown, word: string) => string} to */
const whose = (x, now, to) => select(x.file.ask ?? "", whoseIn(x.file).flatMap((o, k) => { const y = chosen(x, 1, k); return y ? [{ to: to(y, k ? o.word : ""), word: o.word, on: k === now, group: x.file.whose?.[o.family].name }] : []; }));

/* ---- the pages ---- */

/** @typedef {{ html: string, title?: string, after?: () => void }} Page what is written, its name, and what it does once it stands. A page changes nothing until then: another may have been asked for meanwhile. */

/** Sees the page's drawing change its size. @type {ResizeObserver | undefined} */
let resized;
/** The next try at a picture that couldn't be read. */
let redraw = 0;
/** The seven subjects as rows. */
const seven = () => table(subjects.map((s) => ({ to: address(s), name: s.name, line: `#${/^\w/.test(s.says) ? " " : ""}${s.says}`, id: s.face, tone: toneOf(s.slug) })));
const readSeven = () => fetchLines(subjects.map((s) => ({ id: s.face, dated: "week1", of: s.of })));
/** The front. */
async function front() {
  await readSeven();
  return bands();
}
/** The front from what is known: before the server has answered, its words and its rows. @param {string} [note] @returns {Page} */
function bands(note = "") {
  const after = () => void count.then((n) => { const p = main.querySelector(".much"); if (n && p) get("span", p).textContent = n.toLocaleString("en-US"), p.classList.add("known"); });
  return { after, html: `<h1>Bitcoin <span data-day>${daySaid(0)}</span></h1>${note}${seven()}<footer><p>Each line is one number’s whole history, from 2009 to today. Slide along it to read any day.</p><p class="much">Behind these seven are <span>00,000</span> numbers. Press a subject, or search.</p></footer>` };
}

/** On what shows a number that moves with the price: the page is written anew with each new one. @param {string} id */
const ticks = (id) => (moves(id) ? " data-price" : "");
/** The highest week of a history. @param {Shown} x */
const largest = (x) => { const life = (lives.get(x.n[0]) ?? []).map(Number), top = Math.max(0, ...life); return { top, week: life.indexOf(top) }; };

/** How far across a picture words can stand: it runs on under the clock's strip at the right, they don't. @param {Element} box */
const clear = (box) => { const { width } = box.getBoundingClientRect(), beside = getComputedStyle(/** @type {Element} */ (box.nextElementSibling)); return width + parseFloat(getComputedStyle(box).marginRight) - parseFloat(beside.paddingRight); };
/** A subject's own picture, drawn to the size of its box, with what there is to tell of it, every figure leading on. @param {Subject} s */
async function pictured(s) {
  const { figure, says, draw, tells } = await pictures[s.slug]((slug, id, ask) => address(/** @type {Subject} */ (subjects.find((s) => s.slug === slug)), id, ask));
  return { draw, html: `<p class="says"><b>${safe(figure)}</b> ${says.replace(/:$/, ".")}${/[.:]$/.test(says) ? "" : "."}</p><svg class="picture" data-own role="group" aria-label="${s.name}, drawn"></svg><div class="tells">${tells.map(({ figure, words, to, side }) => `<a href="${to}">${words.replace("#", () => `<b${side ? ` class="${side}"` : ""}>${figure}</b>`)}</a>`).join("")}</div>` };
}

/** A subject: what people ask of it first, its picture, then all its numbers by section. For everybody's coins, or for some. Its words stand at once, its figures come as they are seen. @param {Subject} s @param {string} of @param {string} part a section's name, for where it stands on the page; "all" for every pool; one of the kinds of coins or addresses @returns {Promise<Page>} */
async function subject(s, of, part) {
  const file = await inside(s), w = of ? whoseIn(file).findIndex((o) => slug(o.word) === of) : 0, face = find(s.face, s), many = file.groups.flatMap((g) => g.papers).find((p) => p.each), groups = w < 0 ? [] : linesOf(s, file, w);
  // (One number of each of a kind: the addresses by how much they hold, the coins by how long they have stayed. The most and the oldest first.)
  const kind = (file.whose ?? []).findIndex((f) => f.name && slug(f.name) === part);
  if (face && kind >= 0) {
    const all = whoseIn(file).flatMap((o, k) => { const x = o.family === kind && chosen(face, 1, k); return x ? [{ x, name: o.short }] : []; }).reverse(), { name } = /** @type {NonNullable<typeof file.whose>} */ (file.whose)[kind];
    return { title: `${name}, ${s.name} · Bitview`, after: () => fill(all.map(({ x }) => x)), html: `<h1>${name}</h1><p class="says">${saysOf(face)}</p>${table(all.map(({ x, name }) => ({ ...rowOf(x), name: `${name[0].toUpperCase()}${name.slice(1)}`, line: "#" })))}` };
  }
  if (part.startsWith("all") && many) {
    const pools = choicesOf({ s, file, p: many, n: many.numbers[0] }, 0).map((c) => c.x), name = `All ${pools.length} pools`;
    await fetchLines(asked(pools), { many: true });
    // (By the year each was largest: eras of mining, one under the other.)
    const eras = [...Map.groupBy(pools, (x) => { const { top, week } = largest(x); return top ? dateOf(week * 7).slice(-4) : ""; })].sort(([a], [b]) => Number(b) - Number(a));
    return { title: `${name}, ${s.name} · Bitview`, html: `<h1>${name}</h1><p class="says">Each one’s share of a month’s blocks, by the year it was at its largest.</p>${eras.map(([year, its]) => `<h2 id="all-${year || "none"}">${year ? `Largest in ${year}` : "Never found a block"}</h2>${table(its.toSorted((a, b) => largest(b).top - largest(a).top).map((x) => ({ ...rowOf(x), line: year ? `# now, ${brief("Percent", largest(x).top)} at its most` : "#" })))}`).join("")}` };
  }
  if (!groups.length) throw new Missing(of || part);
  const { first, rest } = folderOf(s, file, w), drawn = !w && s.slug in pictures ? pictured(s) : null;
  const ask = face && file.whose ? `<div class="choices">${whose(face, w, (_, word) => address(s, "", { of: slug(word) }))}</div>` : "";
  const sections = rest.map((g) => `<section><h2 id="${slug(g.name)}">${g.name}</h2>${table([...g.shown.map((x) => rowOf(x)), ...(many && g.shown[0].p === many ? [{ to: address(s, "", { in: "all" }), name: `All ${many.rows[0].length} pools`, line: "#" }] : [])].map((o) => (o.id ? o : { ...o, line: around(o.line, 1) })))}</section>`).join("");
  return {
    html: `<h1>${s.name}</h1>${ask}${table(first.map((x) => rowOf(x)))}${drawn ? '<div class="drawn" data-own></div>' : ""}${sections}`,
    after() {
      fill([...first, ...rest.flatMap((g) => g.shown)]);
      const place = main.querySelector(".drawn");
      if (!drawn || !place) return;
      clearTimeout(redraw);
      const stand = (/** @type {ReturnType<typeof pictured>} */ drawn) => void drawn.then(({ html, draw }) => {
        if (!place.isConnected) return;
        renew(place, html);
        const box = /** @type {SVGElement} */ (place.querySelector(".picture"));
        resized?.disconnect();
        resized = new ResizeObserver(() => { const { width, height } = box.getBoundingClientRect(); if (width) renew(box, draw(width, height, clear(box))); });
        resized.observe(box);
      // (A number its picture needs that the server no longer has: the folder goes without. Any other failure passes: tried again.)
      }).catch((error) => { if (error.status === 404) place.remove(); else redraw = setTimeout(() => place.isConnected && stand(pictured(s)), 5000); });
      stand(drawn);
    },
  };
}
/** What a subject opens with, for the coins chosen: the number the front shows of it, those people ask for beside it, then its sections. @param {Subject} s @param {import("./numbers.js").Inside} file @param {number} w */
function folderOf(s, file, w) {
  const face = find(s.face, s), [first, ...sections] = linesOf(s, file, w), all = w || !face ? first.shown : [face, ...first.shown.filter((x) => x.n !== face.n)];
  return first.name ? { first: all.slice(0, 1), rest: [{ ...first, shown: first.shown.filter((x) => x.n !== all[0].n) }, ...sections].map((g) => ({ ...g, shown: g.shown.filter((x) => x.n !== all[0].n) })).filter((g) => g.shown.length) } : { first: all, rest: sections.map((g) => ({ ...g, shown: g.shown.filter((x) => x.n !== all[0].n) })).filter((g) => g.shown.length) };
}

/** The section of its subject a number stands in; none for what a subject opens with. @param {Shown} x */
const sectionOf = (x) => folderOf(x.s, x.file, x.file.whose ? x.n[1] : 0).rest.find((g) => g.shown.some((y) => y.p === x.p)) ?? { name: "", shown: [] };
/** The first few numbers of its section, then of its subject. @param {Shown} x */
const nearTo = (x) => [...sectionOf(x).shown, ...linesOf(x.s, x.file, x.file.whose ? x.n[1] : 0).flatMap((g) => g.shown)].filter((y, i, all) => y.n !== x.n && drawable(y) && all.findIndex((z) => z.n === y.n) === i).slice(0, 5);

/** How much of a life the chart shows, kept from one number to the next. */
let range = "All";
const RANGES = { "1 year": 366, "4 years": 1462, All: Infinity };

/** What a number is, in two: what stands under it, up to where it goes into detail, and that detail, which stands further down. @param {string} says */
const halves = (says) => { const [, what = says.replace(/\.$/, ""), detail = ""] = says.match(/^(.{20,}?)(?:: |\. )(.*)$/s) ?? []; return [what, detail && detail[0].toUpperCase() + detail.slice(1)]; };
/** Its last day, and the same day of every year before it, each as long as it was high. @param {string} type @param {(number | null)[]} life @param {number} start */
function everyYear(type, life, start) {
  const last = new Date(momentOf(start + life.length - 1)), all = Array.from({ length: last.getUTCFullYear() - 2008 }, (_, i) => { const year = last.getUTCFullYear() - i; return { year, v: life[dayOf(Date.UTC(year, last.getUTCMonth(), last.getUTCDate())) - start] }; }).filter(({ v }) => typeof v === "number");
  const top = Math.max(...all.map(({ v }) => Math.abs(Number(v)))) || 1;
  return `<div class="every">${all.map(({ year, v }) => `<div><b>${year}</b><i style="width:${((Math.abs(Number(v)) / top) * 100).toFixed(2)}%"></i><span>${brief(type, v)}</span></div>`).join("")}</div>`;
}

/** One number. @param {Shown} x @returns {Promise<Page>} */
async function number(x) {
  const { p, file, s } = x, it = await numberOf(x), w = file.whose ? x.n[1] : 0, id = x.n[0], spans = windows(x), over = spans.find((c) => c.on)?.word ?? span(x);
  const name = [title(x).name, ...title(x).adds.filter((a) => a !== over && !(a === "median" && /\bhalf\b|\bmiddle\b/i.test(saysOf(x))))].join(", "), life = it.life?.some((v) => v != null) ? it.life.slice(it.start) : [], days = life.some((v) => v) ? life.length : 0; // (Nothing but zeros is no picture: words say it.)
  const place = p.each && spot(x, 0) < p.each ? ` ${p.rank?.replace("#", String(spot(x, 0) + 1))}` : "";
  const choices = [file.whose && p.numbers.some((n) => n[1] !== w) ? whose(x, w, ofNumber) : "", ...offers(x).map((all) => select("", all.map((c) => ({ to: ofNumber(c.x), word: c.word, on: c.on }))))].join("");
  const near = nearTo(x);
  const twins = p.numbers.filter((m) => m !== x.n && m.slice(1).join() === x.n.slice(1).join()).map((m) => `<p>Also called <a href="${address(s, m[0])}">${m[0]}</a></p>`).join("");
  // (The server's description begins with a sentence or two for anybody; what follows is how it is worked out.)
  const [first = "", ...rest] = it.meaning.split("\n").filter((/** @type {string} */ t) => t.trim()), [, plain, more] = /** @type {RegExpMatchArray} */ (first.match(/^((?:.*?[.](?=\s|$)){0,2}|.*)(.*)$/s)), exact = [more.trim(), ...rest].filter(Boolean);
  // (Over how long it is counted stands with the figure, and is chosen there: "in 24 hours", "in a year".)
  const record = standing(it.type, it.tops?.slice(it.start) ?? [], it.start);
  const then = it.stands || !days ? null : change(it.type, it.life ?? [], it.life?.at(-1));
  const live = moves(id) && livePrice > 0, after = () => { fill(near); if (days) chart(it.type, it.life ?? [], it.tops ?? [], it.start, live, !!it.over); }, says = saysOf(x), [what, detail] = halves(says);
  const of = spans.length > 1 ? select("Counted", spans.map((c) => ({ to: ofNumber(c.x), word: c.word, on: c.on }))) : "", long = it.value.length > 24;
  const sentence = id === s.face ? s.after + (id === "price" && !live ? " at the last block" : "") + (it.itself && `: ${it.itself}`) : what + (it.itself && `: ${it.itself}`) + (over && !says.includes(over) ? `, ${over}` : "");
  const links = `<div class="links"><a href="${p.dated ? `/studio/#chart=${encodeURIComponent(JSON.stringify({ layers: [p.of ? { formula: p.of.replace("#", id), label: name } : { series: id }].map((layer) => ({ ...layer, color: lineOn(s.slug, shadeOf(x)) })), range: "max" }))}` : `/api/series/${id}`}">${p.dated ? "Open in Studio" : "See it in the API"}</a><button class="share">Share</button>${p.dated && !p.base ? `<a download href="/api/series/bulk?index=day1&series=date,${id}&format=csv">Download</a>` : ""}<output data-own></output></div>`;
  return { after, title: `${title(x).name} · Bitview`, html: `<article style="${toneOf(s.slug, shadeOf(x))}"><div class="screen${days ? "" : " none"}"><div class="title"><h1>${name}</h1><strong class="${long ? "long" : ""}" style="--letters:${wide(it.value)}"><span${ticks(id)}>${long ? safe(it.value) : parts(it.value)}</span></strong><p><span class="said">${sentence}${life.length && !days ? ". None so far." : ""}</span>${then ? `<b class="since">${then.says[0].toUpperCase()}${[then.says.slice(1), then.from].filter(Boolean).join(", ")}</b>` : ""}</p></div>
    ${days ? '<div class="chart" data-own role="slider" tabindex="0" aria-label="Its days"></div>' : ""}<div class="controls">${days ? `<div class="ranges">${Object.entries(RANGES).filter(([r, n]) => r === "All" || days > n).map(([r]) => `<button data-range="${r}">${r}</button>`).join("")}</div>` : ""}${links}</div></div>
    ${of || choices ? `<div class="choices">${of}${choices}</div>` : ""}
    <div class="beside"><p>${detail}${place} ${extra(x)}</p><p>${it.stands || (days && record.near ? record.says : "")}</p>${days ? '<p class="how"></p>' : ""}</div></article>
    <section><h2>More in ${s.name}${whoseOf(x) && `, ${whoseOf(x)}`}</h2>${table([...near.map((y) => rowOf(y)), { to: address(s), name: `Everything in ${s.name}`, line: "" }])}</section>
    ${days > 800 ? `<section><h2>This day, every year</h2>${everyYear(it.type, life, it.start)}</section>` : ""}
    <section class="about"><h2>About this number</h2><p>${safe(plain)}</p><h2>For developers</h2>${exact.map((t) => `<p>${safe(t)}</p>`).join("")}<p>Its name in the API is ${id}. <button class="copy" value="/api/series/${id}${p.dated ? "/day1" : ""}">Copy its address</button> <output data-own></output></p>${twins}</section>` };
}

/** Draws a life, or its last years, over the years, with its scale. A handle stands on its last day; a finger, the mouse or the arrow keys take it to another, and the figure is then that day's. @param {string} type @param {(number | null)[]} whole a value a day since 2009 @param {(number | null)[]} tops the highest of each day, the same but for the price @param {number} begin its first day with something to show @param {boolean} live whether its end is now, not the last block @param {boolean} over whether its last day is over, and the figure of what came since */
function chart(type, whole, tops, begin, live, over) {
  const box = get(".chart"), buttons = /** @type {HTMLElement[]} */ ([...document.querySelectorAll("[data-range]")]), strong = get(".title strong"), figure = get("span", strong), said = get(".title .said"), own = said.textContent ?? "";
  const now = figure.innerHTML;
  const show = (/** @type {string} */ name) => {
    buttons.forEach((b) => b.setAttribute("aria-pressed", String(b.dataset.range === name)));
    // (Whole, it is drawn since 2009 by its weeks, as in its folder; closer by, or one that began a few years ago, by its days.)
    const far = name === "All" && whole.length - begin > 1500, days = far ? whole : whole.slice(Math.max(begin, whole.length - RANGES[/** @type {keyof typeof RANGES} */ (name)])), from = whole.length - days.length, last = days.length - 1, high = tops.slice(from), end = live ? "now" : shortDate(from + last);
    const drawn = far ? hill(weeksOf(days), Number(days[last]), { first: true, most: Math.max(0, ...high.slice(728).map(Number)) }) : hill(days.map(Number), Number(days[last]), { near: true, most: Math.max(...high.map(Number)) }), { floor, top: head } = drawn, top = standing(type, high, from), scale = marks(type, floor, head).filter(({ at }) => at > 6 && at < 97).slice(-4);
    box.innerHTML = `<div class="life">${drawing(drawn, far ? begins(weeksOf(days)) : 0)}${scale.map(({ at, says }) => `<u style="bottom:${at}%"><b>${says}</b></u>`).join("")}${top.near || !top.says ? "" : `<span class="high${Number(high[top.high]) > head * 1.001 ? " beyond" : ""}" style="--x:${(top.high / last).toFixed(4)};--y:${Math.min(1, (Number(high[top.high]) - floor) / (head - floor || 1)).toFixed(4)};--from:${drawn.points[drawn.points.length - 1 - (far ? Math.floor((last - top.high) / 7) : last - top.high)][1].toFixed(4)}"><em>${brief(type, high[top.high], high[last])} on ${shortDate(from + top.high)}</em></span>`}<i class="hand"></i></div><div class="foot" aria-hidden="true">${datesOf(from, days.length, box.clientWidth).map(([date, at]) => `<time style="--x:${at}%">${date}</time>`).join("")}<button class="step" tabindex="-1"></button></div>`;
    // (A mark's words that the line would run through stand at the right edge; where it does there too, they are left out.)
    const { left, top: up, width, height } = get(".life", box).getBoundingClientRect(), points = drawn.points.map(([x, y]) => [left + x * width, up + (1 - y) * height]);
    const crossed = (/** @type {Element} */ b) => { const r = b.getBoundingClientRect(); return points.some(([x, y], i) => { const [before, was] = points[i - 1] ?? [x, y]; return x > r.left && before < r.right && Math.max(y, was) > r.top && Math.min(y, was) < r.bottom; }); };
    box.querySelectorAll("u b").forEach((b) => { if (crossed(b)) b.className = "right"; if (b.className && crossed(b)) b.remove(); });
    const space = box.clientWidth;
    resized?.disconnect();
    resized = new ResizeObserver(() => box.clientWidth && box.clientWidth !== space && show(name));
    resized.observe(box);
    const step = get(".step", box);
    let day = last;
    const place = (/** @type {number} */ to) => {
      day = Math.max(0, Math.min(last, to));
      box.style.setProperty("--at", String(day / (last || 1)));
      box.style.setProperty("--up", String(Math.max(0, Math.min(1, (Number(days[day]) - floor) / (head - floor || 1)))));
      step.innerHTML = `<span>‹</span>${day === last ? end : shortDate(from + day)}<span>›</span>`;
    };
    // (While a day is read, the page isn't written anew under the finger: a price that came or was lost meanwhile is heard once it is done.)
    const rest = () => { const was = box.classList.contains("read"); place(last); box.classList.remove("read"); said.textContent = own; figure.innerHTML = now; strong.style.removeProperty("--longer"); box.setAttribute("aria-valuetext", `${figure.textContent}, ${end}`); if (was) dispatchEvent(new Event("price")); };
    // (Its end is no day read but now itself, and moves on with the price; only while a finger is down there it waits.)
    const read = (/** @type {number} */ to, held = false) => {
      if (to >= last && !over && !held) return rest();
      place(to);
      const ends = day === last && !over, date = dateOf(from + day);
      box.classList.add("read");
      said.textContent = ends ? own : `on ${date}`;
      figure.innerHTML = ends ? now : parts(single(write(type, days[day])));
      strong.style.setProperty("--longer", wide(figure.textContent ?? ""));
      box.setAttribute("aria-valuetext", `${figure.textContent}, ${date}`);
    };
    const under = (/** @type {PointerEvent} */ e) => { const { left, width } = get(".life", box).getBoundingClientRect(), at = e.clientX - left; read(at > width - 6 ? last : Math.round((at / width) * last), e.pointerType !== "mouse" && e.type !== "pointerup"); };
    // (A finger that comes to scroll the page passes over the chart: it reads once it stays, goes sideways or lifts.)
    let waits = 0;
    const done = () => clearTimeout(waits), onStep = (/** @type {Event} */ e) => /** @type {Element} */ (e.target).closest(".step");
    box.onpointerdown = (e) => { done(); if (onStep(e)) return; if (e.pointerType === "touch") waits = setTimeout(under, 90, e); else under(e); };
    // (A mouse that rests where a row was pressed is over the chart once that stands, and Safari tells of it as of a move: nothing is read until it goes somewhere.)
    let came = "";
    const rests = (/** @type {PointerEvent} */ e) => { const spot = `${e.clientX},${e.clientY}`; came ||= spot; if (came !== spot) came = "gone"; return came !== "gone"; };
    box.onpointermove = (e) => { if (onStep(e) || (e.pointerType === "mouse" && rests(e))) return; if (e.pointerType !== "touch" || Math.abs(e.movementX) > Math.abs(e.movementY)) done(), under(e); };
    box.onpointerup = (e) => { done(); if (!onStep(e)) under(e); };
    step.onclick = (e) => { const { left, width } = step.getBoundingClientRect(); read(day + (e.clientX < left + width / 2 ? -1 : 1)); };
    box.onpointercancel = () => { done(); rest(); };
    box.onpointerleave = (e) => { if (e.pointerType === "mouse") rest(); };
    box.onfocus = () => box.matches(":focus-visible") && read(day);
    box.onblur = rest;
    box.onkeydown = (e) => { const step = { ArrowLeft: -1, ArrowRight: 1, PageDown: -30, PageUp: 30 }[e.key]; if (step) e.preventDefault(), read(day + step); };
    const how = main.querySelector(".how");
    if (how) how.textContent = `The line is ${far ? "each week’s average; its highest day is marked" : "every day"}. Slide along it for ${tops === whole ? "any day" : "the price as any day ended"}.`;
    rest();
  };
  buttons.forEach((b) => (b.onclick = () => show((range = b.dataset.range ?? ""))));
  show(buttons.some((b) => b.dataset.range === range) ? range : "All");
}

/** What answers a search, or the seven where nothing does. @param {string} typed @returns {Promise<Page>} */
async function found(typed) {
  const { found, met } = typed ? await answers(typed).catch(() => ({ found: null, met: false })) : { found: [], met: false };
  if (found?.length) return { after: () => fill(found), html: `<p role="status">${met ? "" : `Nothing is called “${safe(typed)}”. The closest:`}</p><div class="answers">${table(found.map(answerOf))}</div>` };
  await readSeven().catch(() => {});
  return { html: `<p role="status">${!typed ? "" : found ? `Nothing found for “${safe(typed)}”.` : "The search isn’t answering."} Every number is under one of these.</p>${seven()}` };
}
/** An address that is no page of ours, or a number the server no longer has. @param {string} word what in it isn't known @param {Shown} [gone] @returns {Promise<Page>} */
async function missing(word, gone) {
  const name = gone ? title(gone).name : word, close = gone ? nearTo(gone) : (await answers(word.replace(/[-_]/g, " ")).catch(() => ({ found: [] }))).found.slice(0, 4);
  if (!close.length) await readSeven().catch(() => {});
  return { after: () => fill(close), title: `${gone ? name : "Not found"} · Bitview`, html: `<h1>${gone ? name : "Not found"}</h1><p role="status">${gone ? "Bitview no longer counts this number." : `Nothing here is called “${safe(word)}”.`}${word.includes("_") ? ` ${gone ? "What became of it" : "A number that changed its name"} is in <a href="/changes/?id=${encodeURIComponent(word)}">Changes</a>.` : ""} ${gone ? "Near it:" : close.length ? "The closest:" : "Every number is under one of these."}</p>${close.length ? table(close.map(answerOf)) : seven()}` };
}

/* ---- from an address to its page ---- */

/** The page that stands, written anew where it is from what is known now; not while another is on its way. */
const again = () => { if (!navigation.transition && !document.documentElement.hasAttribute("data-drawing")) show(new URL(location.href), stood ? undefined : left.get(here), true); };
// (A new price, or none any more: everything on the page that says it, or counts from it, changes together.)
addEventListener("price", () => {
  // (One that comes while a page is on its way in is heard once it stands.)
  if (navigation.transition) return void navigation.transition.finished.catch(() => {}).then(() => dispatchEvent(new Event("price")));
  if (main.querySelector("[data-price]") && !main.querySelector(".chart.read") && !main.classList.contains("read")) again();
});
/** Whether the page asked for last is still on its way; whether the one that stands couldn't be written anew. */
let pending = false, behind = false;
// (Back after a while, or the line is back. One still on its way is asked for anew: the client may be waiting half a minute before its next try.)
document.addEventListener("visibilitychange", () => { if (document.hidden) return leave(); if (pending) forget(), show(new URL(location.href), left.get(here) ?? 0); else if (stale() || behind || !stood) again(); });
addEventListener("online", () => { if (behind || !stood) again(); });
let turn = 0;
/** An address that is no page of ours: its message is the word in it that isn't known; gone: the number, where the server no longer has it. */
class Missing extends Error {
  /** @param {string} word @param {Shown} [gone] */
  constructor(word, gone) { super(word); this.gone = gone; }
}
/** What a page has while its answer is on its way, or when none came, from what is known already: its name and its room, and its figure where a list showed it. @param {string} says @param {string} look @param {Subject | undefined} s @param {string} [id] @returns {Page} */
function meanwhile(says, look, s, id) {
  const status = `<p role="status">${says}</p>`;
  if (look === "front") return bands(says && `<p class="over" role="status">${says}</p>`);
  const x = s && id ? find(id, s) : null, now = id ? today.get(id) : undefined, said = now ? brief(now.type, now.value) : "";
  if (id) return { html: `<div class="screen"><div class="title"><h1>${x ? title(x).name : ""}</h1><strong style="--letters:${wide(said || "0")}">${parts(said)}</strong></div>${status}</div>` };
  return { html: `${s ? `<h1>${s.name}</h1>` : ""}${status}` };
}
/** Where what an old folder held stands now (folders.json, by the start of its path; the fees of a part of it with its fees), or a search for its name. @param {string} folder "transactions/fees/feeRate" */
async function placeOfFolder(folder) {
  const all = await read("folders.json").catch(() => ({})), path = folder.split("/"), at = (path.includes("fees") && all[`${path[0]}/fees`]) || path.map((_, i) => all[path.slice(0, path.length - i).join("/")]).find(Boolean);
  return at ? HOME + at : searching((path.at(-1) ?? "").replaceAll("_", " "));
}
/** @param {URL} url @param {number} [at] how far down it was left @param {boolean} [same] whether it is the page that stands: only what differs is written, and where that fails it stays */
async function show(url, at, same = false) {
  const folder = url.searchParams.get("folder");
  if (folder) return void go(await placeOfFolder(folder), "replace");
  const mine = ++turn, ask = url.searchParams, typed = ask.get("q"), series = ask.get("series"), of = ask.get("of") ?? "", part = ask.get("in") ?? "", [first, id = "", over] = url.pathname.slice(HOME.length).split("/"), s = subjects.find((s) => s.slug === first);
  if (typed == null) input.value = "";
  else if (input.value.trim() !== typed) input.value = typed;
  if (stale()) forget();
  const before = stood;
  pending = true;
  stood = url.pathname + url.search;
  // (How it looks, and where the way back leads: a number's own section, once the subject's file says which.)
  const catalog = { name: "Catalog", to: HOME }, place = { look: "front", s, up: s || typed != null || series ? catalog : null };
  if (typed != null || series) Object.assign(place, { look: "search", s: undefined });
  else if (s) Object.assign(place, { look: id ? "number" : "subject" }, id || part ? { up: { name: s.name, to: address(s, "", { of }) } } : {});
  const dress = () => {
    const { look, up } = place;
    document.body.className = look;
    document.body.style.cssText = place.s ? toneOf(place.s.slug) : "";
    renew(nav, up ? `<a class="home" href="/" aria-label="Bitview"><img src="/assets/logo/logo.svg" width="21" height="24" alt="" /></a><a class="back" href="${up.to}">${up.name}</a>` : "");
  };
  const page = async () => {
    if (typed != null) return found(typed);
    if (series == null) {
      if (first && (!s || over)) throw new Missing(over || first);
      if (!s) return front();
      if (!id) return subject(s, of, part);
      await inside(s);
    }
    const x = find(series ?? id, series ? undefined : s) ?? (await Promise.all(subjects.map(inside)), find(series ?? id));
    if (!x) throw new Missing(series ?? id);
    Object.assign(place, { look: "number", s: x.s, up: { name: x.s.name, to: address(x.s, "", { of: slug(whoseOf(x)), in: slug(sectionOf(x).name) }) } });
    // (Links from before name only the number, others a subject it isn't in: its own address takes their place, with no other page.)
    if ((series || x.s !== s) && mine === turn) stood = ofNumber(x), history.replaceState(history.state, "", stood);
    return number(x).catch((error) => { throw error.status === 404 ? new Missing(x.n[0], x) : error; });
  };
  // (What stood there gives way when the new page takes its time; answers stay while one types on.)
  let waited = false;
  const stands = (/** @type {Page} */ { html, after, title }) => { same ? renew(main, html) : (main.innerHTML = html), document.title = title ?? `${s?.name ?? "Catalog"} · Bitview`, dress(), after?.(); };
  const late = same ? 0 : setTimeout(() => { if (mine === turn && !(typed && main.querySelector(".answers"))) waited = true, stands(meanwhile(place.look === "front" ? "" : "Loading", place.look, place.s, id)); }, before ? 120 : 0), later = setTimeout(() => { if (waited && mine === turn) stands(meanwhile(STILL, place.look, place.s, id)); }, LATE);
  const made = await page().catch((error) => {
    if (error instanceof Missing) return Object.assign(place, { look: "search", s: undefined, up: catalog }), missing(error.message, error.gone);
    if (mine !== turn) return null;
    // (The page that stands stays, and its place.)
    if (same) return (stood = before), null;
    // (Pressed again, the same address is read again.)
    stood = "";
    return meanwhile(`Bitview isn’t answering. <a href="${safe(url.pathname + url.search)}">Try again</a>`, place.look, place.s, id);
  });
  clearTimeout(late);
  clearTimeout(later);
  if (mine !== turn) return;
  pending = false;
  behind = !made;
  if (!made) return;
  const swap = () => { if (mine !== turn) return; stands(made); watchPrice(!!main.querySelector("[data-price]")); document.documentElement.removeAttribute("data-drawing"); if (at != null) scrollTo(0, at); if (!at && part && !same) document.getElementById(part)?.scrollIntoView(); };
  if (!before || same || waited || typed != null || !document.startViewTransition || matchMedia("(prefers-reduced-motion: reduce)").matches) return swap();
  // (The figure and the history that were pressed become the page's own; on the way back they go into their row.)
  const mates = () => {
    const pressed = [...main.querySelectorAll(".row[data-id]")].find((a) => { const path = (a.getAttribute("href") ?? "").split("?")[0]; return path.split("/").length > HOME.split("/").length + 1 && [url.pathname, before.split("?")[0]].includes(path); }), from = pressed ?? main.querySelector(".screen");
    for (const [name, element] of /** @type {const} */ ([["figure", from?.querySelector("strong")], ["history", from?.querySelector(".plot, .life")]])) if (element) /** @type {HTMLElement} */ (element).style.setProperty("view-transition-name", name);
  };
  mates();
  const change = document.startViewTransition(() => { swap(); mates(); });
  // (A window resized meanwhile skips the motion; the page is there all the same.)
  change.ready.catch(() => {});
  await change.finished;
  document.querySelectorAll('[style*="view-transition"]').forEach((e) => /** @type {HTMLElement} */ (e).style.removeProperty("view-transition-name"));
}
/** The address of the page that stands, "" before the first. */
let stood = "";
const go = (/** @type {string} */ to, /** @type {"auto" | "push" | "replace"} */ history = "auto") => navigation.navigate(to, { history });
/** The page an address stands for, whoever's coins it shows and wherever on it one was. @param {string | null} url */
const page = (url) => { const { pathname, searchParams: q } = new URL(url ?? ""), part = q.get("in") ?? ""; return [pathname, /^all\b/.test(part) || [...files.values()].some((file) => file.whose?.some((f) => f.name && slug(f.name) === part)) ? part : "", q.has("q")].join(); };
/** Goes to a page one was on before by going back to it, so it stands as it was left. @param {string} to @returns {boolean} whether there was one */
function backTo(to) {
  const before = navigation.entries().slice(0, navigation.currentEntry?.index).findLast((e) => page(e.url) === page(to));
  if (before) navigation.traverseTo(before.key);
  return !!before;
}

/** How far down each page was left, by its place in the history; written down as the page is hidden, for a reload. (The browser's own keeping knows only pages it loaded. Storage refused: for as long as this one stands.) @type {Map<string, number>} */
let left = new Map();
const PLACES = "catalog places";
try { history.scrollRestoration = "manual"; left = new Map(JSON.parse(sessionStorage.getItem(PLACES) ?? "[]")); } catch {}
/** The place in the history of the page that stands. (Not the current one as the page is hidden: WebKit then names the next.) */
let here = navigation.currentEntry?.key ?? "";
function leave() {
  // (Hidden before it stands, it is nowhere yet: what is written down stays true.)
  if (stood && !document.documentElement.hasAttribute("data-drawing")) left.set(here, scrollY);
  try { sessionStorage.setItem(PLACES, JSON.stringify([...left])); } catch {}
}
navigation.addEventListener("navigate", (e) => {
  const next = new URL(e.destination.url);
  if (!e.canIntercept || e.downloadRequest || e.hashChange || e.navigationType === "reload" || !next.pathname.startsWith(HOME) || (e.navigationType === "replace" && next.pathname + next.search === stood)) return;
  leave();
  const back = e.navigationType === "traverse";
  e.intercept({ focusReset: next.searchParams.has("q") ? "manual" : "after-transition", scroll: "manual", handler: async () => {
    here = navigation.currentEntry?.key ?? "";
    // (WebKit goes to the top by itself a frame after a step back: the page is written after that. 27.2, 24 December 2026.)
    if (back) await new Promise((stepped) => requestAnimationFrame(() => setTimeout(stepped)));
    await show(next, (back && left.get(e.destination.key)) || 0);
  } });
});
nav.addEventListener("click", (e) => { const a = /** @type {Element} */ (e.target).closest("a"); if (a && !e.metaKey && !e.ctrlKey && !e.shiftKey && backTo(a.href)) e.preventDefault(); });
main.addEventListener("change", (e) => go(/** @type {HTMLSelectElement} */ (e.target).value, "replace"));
main.addEventListener("click", async (e) => {
  const button = /** @type {HTMLButtonElement | null} */ (/** @type {Element} */ (e.target).closest(".share, .copy")), out = button?.parentElement?.querySelector("output"), url = new URL(button?.value || location.href, location.href).href;
  if (!button || !out) return;
  // (A phone has its own sheet for it; elsewhere the address is copied, and stands there to be taken by hand.)
  if (button.className === "share" && matchMedia("(pointer: coarse)").matches && navigator.share) return void navigator.share({ title: document.title, url }).catch(() => {});
  const copied = await navigator.clipboard.writeText(url).then(() => true, () => false);
  out.innerHTML = `${copied ? "Copied" : "The address"}: <span>${safe(url)}</span>`;
});

/** The search's last answer on its way, for who presses Enter before it is there. @type {Promise<any> | undefined} */
let asking;
// (iOS shows :active only where a touch is listened to.)
addEventListener("touchstart", () => {}, { passive: true });
// (A space typed at the end asks for nothing new: gone to all the same, its address would be loaded as a new page, and what is typed meanwhile lost.)
input.addEventListener("input", () => { const to = searching(input.value.trim()); if (to !== stood) asking = go(to, new URL(location.href).searchParams.has("q") ? "replace" : "push").finished.catch(() => {}); });
form.addEventListener("submit", async (e) => { e.preventDefault(); await asking; if (input.value) /** @type {HTMLElement | null} */ (main.querySelector(".answers a"))?.click(); });
document.addEventListener("keydown", (e) => {
  const rows = /** @type {HTMLElement[]} */ ([...main.querySelectorAll(".answers a")]), at = rows.indexOf(/** @type {HTMLElement} */ (document.activeElement));
  if (e.key === "Escape" && input.value) { e.preventDefault(); input.value = ""; const before = navigation.entries()[(navigation.currentEntry?.index ?? 0) - 1]?.url; if (before && new URL(before).pathname.startsWith(HOME)) navigation.back(); else go(HOME, "replace"); }
  else if (e.key === "/" && !e.metaKey && !e.ctrlKey && !e.altKey && document.activeElement !== input) { e.preventDefault(); input.focus(); }
  else if (e.key === "Escape") /** @type {HTMLElement | null} */ (nav.querySelector(".back"))?.click();
  // (The first answer is already the one Enter opens, so the arrow goes from it to the second.)
  else if (rows.length && (e.key === "ArrowDown" || e.key === "ArrowUp")) { e.preventDefault(); (rows[e.key === "ArrowDown" ? Math.min(rows.length - 1, Math.max(0, at) + 1) : at - 1] ?? input).focus(); }
});

new ResizeObserver(([probe]) => document.documentElement.style.setProperty("--zoom", String(Math.max(1, probe.contentRect.height / 100)))).observe(get(".probe"));
await show(new URL(location.href), left.get(here) ?? 0);
// A subject's own file is asked for as soon as a finger or the mouse is on it, and all seven, which a search looks through, once somebody is about to type.
main.addEventListener("pointerdown", (e) => ahead(e));
main.addEventListener("pointerover", (e) => e.pointerType === "mouse" && ahead(e));
const ahead = (/** @type {Event} */ e) => { const to = /** @type {Element} */ (e.target).closest("a")?.getAttribute("href")?.split(/[/?]/)[2], s = subjects.find((s) => s.slug === to); if (s) inside(s).then(() => { const x = find(s.face, s); if (x) numberOf(x); }).catch(() => {}); };
input.addEventListener("focus", () => subjects.forEach((s) => inside(s).catch(() => {})));
// (Opened, it says how much there is to search.)
input.addEventListener("focus", async () => { const n = await count; if (n && document.activeElement === input) input.placeholder = `${n.toLocaleString("en-US")} numbers`; });
input.addEventListener("blur", () => (input.placeholder = "Search"));
