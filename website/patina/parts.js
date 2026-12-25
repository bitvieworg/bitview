// @ts-check
// The parts below the first screen, in the page's order. Each writes its words and gives back what draws its picture, which is called again whenever the picture has another size.
import { dated, monthDay, monthName, weekday } from "/modules/bitview-charts/dates.js";
import * as coins from "./coins.js";
import { AGES, DAYS, LAST } from "./data.js";
import { $, canvas, clamp, dark, fit, HIDDEN, horizon, make, strong, total, whole } from "./drawing.js";

/** @typedef {import("./drawing.js").Drawing} Drawing */
/** @typedef {() => void} Draw */
/** A part's heading, and a text for each paragraph under it. @param {string} id @param {(Node | string)[]} heading @param {(string | (Node | string)[])[]} texts */
function say(id, heading, ...texts) {
  $(`#${id} h2`).replaceChildren(...heading);
  document.querySelectorAll(`#${id} .lead`).forEach((e, i) => e.replaceChildren(...[texts[i]].flat()));
}

/** What a chart shows, for who hears it. @param {HTMLCanvasElement} c @param {string} what @param {{ name: string, moved: number }[]} all */
const tell = (c, what, all) => { c.role = "img", c.ariaLabel = `${what} ${all.map(({ name, moved }) => `${name}: ${whole.format(moved)}`).join(", ")}`; };

/** Two names in a picture, each over its own coins: `head` is the room one takes, in dots, and `put` sets them there. @param {string} id @param {Drawing} on @param {string[]} texts */
function names(id, { dots, edge }, texts) {
  const both = texts.map((textContent) => make("span", { textContent }));
  $(`#${id} .halves`).replaceChildren(...both);
  const tall = Math.max(...both.map((e) => e.offsetHeight));
  return { head: (tall + 15) * dots, put(/** @type {number[]} */ tops) { both.forEach((e, k) => Object.assign(e.style, { top: `${tops[k] / dots - tall - 9}px`, left: `${edge / dots}px` })); } };
}
/** Stacks of coins beside each other, each on its name; the names become their first letters where one is wider than `room` of its place. Where there is no coin lies an empty bed. Gives the middle of each.
 * @param {Drawing} on @param {{ name: string, n: number }[]} all @param {{ age: coins.Age, wide: number, foot: number, thick: number, room: number }} how */
function stacks({ g, width, letter, ink, edge }, all, { age, wide, foot, thick, room }) {
  const space = (width - 2 * edge) / all.length, short = all.some(({ name }) => g.measureText(name).width > space * room);
  g.textAlign = "center";
  return all.map(({ name, n }, i) => {
    const x = edge + (i + 0.5) * space;
    if (n) coins.stack(g, age, n, wide, thick, x, foot);
    else g.save(), g.translate(x, foot - wide * 0.15), g.scale(1, 0.3), coins.hole(g, wide, 0, 0, dark.matches), g.restore();
    g.fillStyle = ink, g.fillText(short ? name[0] : name, x, foot + 1.5 * letter);
    return x;
  });
}

/** A block's new bitcoin, whole coins and a part of one: 50 at first, and now. @param {number[]} born the latest block's, all there are, all to come @returns {Draw} */
export function born([now, here, toCome]) {
  say("born", ["About every ten minutes, ", strong(String(now)), " new bitcoin are born. In 2009 it was\u00a050."],
    `New bitcoin come only with a block, a new page in Bitcoin’s record of payments. Of the 21 million there will ever be, ${Math.max(1, Math.round((100 * toCome) / (here + toCome)))}\u00a0in\u00a0100 are still to come.`);
  return () => {
    const on = fit(canvas("#born canvas")), { g, width, height, dots, edge } = on, { head, put } = names("born", on, ["A block in 2009", "A block today"]);
    const across = 10, one = Math.min((width - 2 * edge) / across, (height - 2 * head - 12 * dots) / 6), tops = [head, 2 * head + 12 * dots + 5 * one];
    if (one <= 0) return;
    [50, now].forEach((n, k) => {
      for (let i = 0; i < n; i++) {
        const x = edge + ((i % across) + 0.5) * one, y = tops[k] + (Math.floor(i / across) + 0.5) * one, part = Math.min(1, n - i);
        if (part < 1) coins.hole(g, one * 0.92, x, y, dark.matches), g.save(), g.beginPath(), g.moveTo(x, y), g.arc(x, y, one, -Math.PI / 2, (part * 4 - 1) * (Math.PI / 2)), g.closePath(), g.clip();
        coins.coin(g, 0.05, one * 0.95, x, y, i & 3);
        if (part < 1) g.restore();
      }
    });
    put(tops);
  };
}

/** Of 100 bitcoin mined in a year, how many had moved a week later, and how many never have. As they lay when December 24, 2026 (UTC) ended: counted by scripts/patina/counted.mjs, as no series says it. */
const MINED = /** @type {const} */ ([{ year: 2009, moved: 4, never: 65 }, { year: 2025, moved: 91 }]);
/** The same scatter every time. @param {number} a @param {number} b */
const scatter = (a, b) => { const v = Math.sin(a * 127.1 + b * 311.7 + 1) * 43758.5453; return v - Math.floor(v); };
/** Two trays of a hundred, and in each what still lay there a week after it was mined. @returns {Draw} */
export function firstMove() {
  const [first, last] = MINED;
  say("first-move", [`Of 100 bitcoin mined in ${first.year}, `, strong(String(100 - first.moved)), ` hadn’t moved a week later. Of 100 mined in ${last.year}, only\u00a0`, strong(String(100 - last.moved)), "."],
    `A new bitcoin must wait 100 blocks, about 17 hours, before its first move. Of those mined in ${first.year}, ${first.never}\u00a0in\u00a0100 have never moved.`);
  return () => {
    const { g, width, height, dots, letter, ink, edge } = fit(canvas("#first-move canvas")), gap = 22 * dots, head = 1.6 * letter, wide = Math.min((width - 2 * edge - gap) / 2, height - head), one = wide / 10, top = head + (height - head - wide) / 2;
    if (wide <= 0) return;
    MINED.forEach(({ year, moved }, k) => {
      const x = edge + k * (wide + gap), gone = new Set(Array.from({ length: 100 }, (_, i) => i).sort((a, b) => scatter(a, k) - scatter(b, k)).slice(0, moved));
      g.fillStyle = ink, g.fillText(String(year), x, top - 0.58 * letter);
      for (let i = 0; i < 100; i++) {
        const cx = x + ((i % 10) + 0.5) * one, cy = top + (Math.floor(i / 10) + 0.5) * one;
        if (gone.has(i)) coins.hole(g, one * 0.9, cx, cy, dark.matches);
        else coins.coin(g, 5, one * 0.94, cx, cy, i & 3);
      }
    });
  };
}

/** A payment: two pieces go in, are melted, and come out as two others. @returns {Draw} */
export function moving() {
  say("moving", ["Bitcoin isn’t handed on like a coin. Each payment melts ", strong("old pieces"), " and makes new\u00a0ones."], "Someone who has 0.7 and 0.5 pays 0.9 and gets 0.3\u00a0back.");
  return () => {
    const { g, width, height, letter, write, ink } = fit(canvas("#moving canvas")), words = Math.min(letter, width / 13), unit = Math.min(width * 0.38, height * 0.31), y = [height * 0.25, height * 0.74], x = [width * 0.28, width * 0.72];
    const pour = g.createLinearGradient(0, y[0], 0, y[1]);
    pour.addColorStop(0, "#ffcf5a00"), pour.addColorStop(0.5, "#ffcf5a"), pour.addColorStop(1, "#ffcf5a00");
    // Each piece in runs to each piece out, as wide as its part.
    g.strokeStyle = pour;
    for (const [a, b, v] of [[0, 0, 0.525], [0, 1, 0.175], [1, 0, 0.375], [1, 1, 0.125]]) g.lineWidth = v * unit * 0.5, g.beginPath(), g.moveTo(x[a], y[0]), g.bezierCurveTo(x[a], height * 0.52, x[b], height * 0.5, x[b], y[1]), g.stroke();
    write(words), g.textAlign = "center", g.fillStyle = ink;
    for (const [v, days, i, k] of [[0.7, 2000, 0, 0], [0.5, 300, 1, 0], [0.9, 0.05, 0, 1], [0.3, 0.05, 1, 1]]) {
      const size = unit * Math.sqrt(v / 0.9);
      coins.coin(g, days, size, x[i], y[k]);
      g.fillText(k ? `${v} ${i ? "change" : "paid"}` : String(v), x[i], k ? y[k] + size / 2 + 1.18 * words : y[k] - size / 2 - 0.55 * words);
    }
  };
}

/** Seven stacks, a coin for every 10,000 bitcoin that moves on such a day. @param {{ days: string[], moved: number[] }} week whole weeks @returns {Draw} */
export function weekends({ days, moved }) {
  const EACH = 10_000, mean = Array(7).fill(0), names = Array(7);
  days.forEach((d, i) => { const monday = (new Date(d).getUTCDay() + 6) % 7; names[monday] = weekday(d), mean[monday] += moved[i] / (days.length / 7); });
  const less = Math.round(100 * (1 - total(mean.slice(5)) / 2 / (total(mean.slice(0, 5)) / 5)));
  say("weekends", ["Bitcoin keeps weekends too: on Saturdays and Sundays ", strong(`${less}%\u00a0less`), " of\u00a0it moves."], `The average of three years. Each coin is ${whole.format(EACH)} bitcoin.`);
  const c = canvas("#weekends canvas"), all = names.map((name, i) => ({ name, moved: mean[i], n: Math.round(mean[i] / EACH) })), top = Math.max(...all.map(({ n }) => n));
  tell(c, "Bitcoin moved each day of the week, on average.", all);
  return () => {
    const on = fit(c), { width, height, letter, edge } = on, wide = Math.min(((width - 2 * edge) / 7) * 0.84, height * 0.4), foot = height - 2.1 * letter;
    if (wide > 0) stacks(on, all, { age: 1, wide, foot, thick: (foot - wide * 0.3) / top, room: 0.95 });
  };
}

/** All bitcoin as a hundred coins, those that moved lately and those that didn't. @param {number[]} lies all bitcoin by age @returns {Draw} */
export function atRest(lies) {
  const sum = total(lies), long = AGES.findIndex(([id]) => id === "1y_to_18m") + 1, share = Math.round((100 * total(lies.slice(long))) / sum);
  say("at-rest", [...(share > 47 && share < 53 ? [strong("Half"), " of all"] : [strong(`${share}\u00a0in\u00a0100`)]), " bitcoin hasn’t moved for over 18\u00a0months."], `Each coin here is a hundredth of all ${whole.format(sum)} bitcoin there are.`);
  // The age of each, the newest first; between those under and over 18 months a gap.
  /** @type {number[]} */ const ages = []; let upTo = 0;
  for (let k = 0, i = 0; k < 100; k++) { while (upTo + lies[i] < ((k + 0.5) / 100) * sum && i < LAST) upTo += lies[i++]; ages.push(i); }
  const fresh = ages.filter((i) => i < long).length, across = 10, rows = [fresh, 100 - fresh].map((n) => Math.ceil(n / across));
  return () => {
    const on = fit(canvas("#at-rest canvas")), { g, width, height, edge } = on, { head, put } = names("at-rest", on, ["Moved in the past 18\u00a0months", "Untouched for longer"]);
    const one = Math.min((width - 2 * edge) / (across + 0.5), (height - 2 * head) / (total(rows) * coins.ROW + 0.5)), high = one * coins.ROW, tops = [head, 2 * head + rows[0] * high + one * 0.14];
    if (one <= 0) return;
    ages.forEach((age, k) => {
      const half = k < fresh ? 0 : 1, i = half ? k - fresh : k, row = Math.floor(i / across);
      coins.coin(g, DAYS[age], one * 0.97, edge + ((i % across) + 0.5 + (row & 1 ? 0.5 : 0)) * one, tops[half] + one / 2 + row * high, (i * 3 + row) & 3);
    });
    put(tops);
  };
}

/** What moved after 15 years, a stack for each of the last twelve months, this one too. The words speak of the same months as the picture. @param {import("./data.js").Turned} turned @param {number[]} worth @returns {Draw} */
export function afterYears({ days, went }, [, price]) {
  const shown = [...new Set(days.map((d) => d.slice(0, 7)))].slice(-12), since = days.findIndex((d) => d.startsWith(shown[0]));
  // The four days in a row that moved most.
  const four = went.map((_, i) => (i < since ? 0 : total(went.slice(i, i + 4)))), most = Math.min(four.indexOf(Math.max(...four)), days.length - 4), old = four[most];
  const from = monthDay(days[most], true), to = dated(days[most + 3], true), month = monthName(days[most], true) + " ";
  const months = shown.map((m) => ({ year: m.slice(0, 4), name: monthName(m), moved: total(went.filter((_, i) => days[i].startsWith(m))) })), top = Math.max(...months.map((m) => m.moved));
  // A coin is 1, 2, 5, 10… bitcoin, so that the tallest stack has some hundred to 250 of them.
  let each = 1;
  for (let i = 0; top / each > 250; i++) each *= [2, 2.5, 2][i % 3];
  say("after-15-years", ["From ", make("span", { className: "tied", textContent: from }), ` to\u00a0${(to.startsWith(month) ? to.slice(month.length) : to).replace(" ", "\u00a0")}, `, strong(whole.format(old)), " bitcoin moved after more than 15\u00a0years untouched."],
    `They are worth $${whole.format((old * price) / 1e6)} million today. Whose they are, why they moved and whether they were sold, Bitcoin’s records don’t say.`);
  $("#after-15-years .over").textContent = `What moved each month. Each coin is ${whole.format(each)}\u00a0bitcoin.`;
  const c = canvas("#after-15-years canvas"), all = months.map(({ name, moved }) => ({ name, n: Math.round(moved / each) }));
  tell(c, "Bitcoin moved each month after more than 15 years untouched.", months);
  return () => {
    const on = fit(c), { g, width, height, dots, letter, write, edge } = on, space = (width - 2 * edge) / months.length, wide = Math.min(space * 0.9, 90 * dots), foot = height - 3.4 * letter;
    if (wide <= 0) return;
    write(Math.min(letter, space * 0.8));
    const middles = stacks(on, all, { age: "gold", wide, foot, thick: Math.min((foot - wide * 0.7) / (top / each), wide * 0.25), room: 0.9 });
    // The year under its first month here, unless the next one begins right beside it.
    months.forEach(({ year }, i) => {
      const half = g.measureText(year).width / 2;
      if (year !== months[i - 1]?.year && (i || months[1].year === year)) g.fillText(year, clamp(middles[i], edge + half, width - edge - half), foot + 2.9 * letter);
    });
  };
}

/** The first screen's field once more, without gold. @param {number[]} lies all bitcoin by age @param {import("./data.js").Turned} turned @param {number[]} worth @returns {Draw} */
export function untouched(lies, { came }, [then, now]) {
  const EACH = 100, old = lies[LAST];
  say("untouched", [strong(whole.format(old)), " bitcoin have lain untouched for over 15\u00a0years. Kept, or lost? Nobody can\u00a0tell."],
    `They are 1 in ${Math.round(total(lies) / old)} of all bitcoin, worth $${whole.format((old * now) / 1e9)}\u00a0billion today. Each was worth $${then.toFixed(2)} on average when it last moved; now it’s $${whole.format(now)}.`,
    [`In the past year, ${whole.format(total(came.slice(-365)))} bitcoin joined them. Bitcoin is lost when nobody has the secret key that moves it. `, make("a", { href: "/vintages/", textContent: "See what still lies untouched from each year" })]);
  $("#untouched .over").textContent = `Each coin is ${EACH}\u00a0bitcoin.`;
  return () => {
    const on = fit(canvas("#untouched canvas")), { g, width, height } = on;
    if (width) coins.field(g, DAYS[LAST], coins.sizeOf(old / EACH, 12, width, height), width / 2, height * 0.9, 12, height * HIDDEN), horizon(on, 1);
  };
}

/** The name at the page's end, struck from its coins: copper where it begins, green where it ends. @returns {Draw} */
export const nameplate = () => () => {
  const { g, width, height } = fit(canvas("#name canvas")), one = height / 13, high = one * coins.ROW;
  if (!width) return;
  for (let j = 0; j * high < height + one; j++) for (let i = 0; i * one < width + one; i++) {
    const x = (i + (j & 1 ? 0.5 : 0)) * one;
    coins.coin(g, 2 * 3500 ** clamp(x / width, 0, 1), one, x, j * high, (i + 2 * j) & 3, 0);
  }
  // The letters are cut out of them, as wide and as high as the canvas.
  g.globalCompositeOperation = "destination-in", g.font = `800 ${height}px -apple-system, system-ui, sans-serif`;
  const word = "BITVIEW", box = g.measureText(word);
  g.setTransform(width / (box.actualBoundingBoxLeft + box.actualBoundingBoxRight), 0, 0, height / (box.actualBoundingBoxAscent + box.actualBoundingBoxDescent), 0, 0), g.fillText(word, box.actualBoundingBoxLeft, box.actualBoundingBoxAscent);
};
