// @ts-check
/** What a subject opens on: one picture of its own, true to scale, and what there is to tell beside it. Every figure is read; none is written here. */
import { brief, daySaid, fetchLines, fetchToday, subjects, highs, livePrice, read, today as current } from "./numbers.js";
import { begins, momentOf, shortDate, write } from "./values.js";

/** @typedef {{ figure: string, words: string, to: string, side?: "gain" | "loss" }} Tell a sentence, # in its words for the figure, and where it leads; side: whether the figure is a gain or a loss, for its colour
 * @typedef {{ figure: string, says: string, draw: (w: number, h: number, clear: number) => string, tells: Tell[] }} Picture draw: what stands in a box of that size, as SVG, its words no further across than clear
 * @typedef {(slug: string, id?: string, ask?: Record<string, string>) => string} To the address of a subject, of a number of it, or of one of its sections */

/** What each number is now. @param {string[]} ids @returns {Promise<number[]>} */
const now = async (...ids) => (await read(`/api/series/bulk?index=day1&start=-1&series=${ids}`)).map((/** @type {{ data: number[] }} */ { data }) => data[0]);
const whole = (/** @type {number} */ v) => Math.round(v).toLocaleString("en-US");
const million = (/** @type {number} */ v) => `${(v / 1e6).toFixed(1)} million`;

/** How rare today is, by one rule for every number: the highest or the lowest for a year or longer, else how many days of the past year it stands above or below, else that it is as usual.
 * @param {number[]} days since 2009, the last of them today @param {string} type */
export function rare(days, type) {
  const today = days[days.length - 1], before = days.slice(0, -1), year = before.slice(-365).sort((a, b) => a - b);
  const since = (/** @type {(v: number) => boolean} */ as) => before.length - 1 - before.findLastIndex(as), high = since((v) => v >= today), low = since((v) => v <= today), longest = Math.max(high, low);
  if (longest >= 365) return `the ${high > low ? "highest" : "lowest"} ${longest === before.length ? "there has ever been" : `since ${shortDate(before.length - 1 - longest)}`}`;
  const below = Math.round((100 * year.filter((v) => v < today).length) / year.length), above = Math.round((100 * year.filter((v) => v > today).length) / year.length);
  if (below >= 80) return `higher than on ${below} of 100 days this past year`;
  if (above >= 80) return `lower than on ${above} of 100 days this past year`;
  return `about ${type === "Count" ? "the usual number" : type === "Dollars" || type === "Bitcoin" ? "the usual amount" : "as usual"} this past year`;
}
/** A number's whole life, a value a day. @param {string} id @returns {Promise<{ type: string, days: number[] }>} */
const lifeOf = async (id) => { const { type, data } = await read(`/api/series/${id}/day1`); return { type, days: data.map(Number) }; };
/** The number of a subject that moves from day to day, and how rare it is today. @param {{ type: string, days: number[] }} life @param {string} words @param {string} to @param {string} [figure] @returns {Tell} */
const unusual = ({ type, days }, words, to, figure = brief(type, days[days.length - 1]).replace(/ BTC$/, " bitcoin")) => ({ figure, words: `${words}, ${rare(days, type)}.`, to });

/** @param {number} x @param {number} y @param {number} w @param {number} h @param {string} kind its colour (index.html) */
const box = (x, y, w, h, kind) => `<rect class="${kind}" x="${x.toFixed(1)}" y="${y.toFixed(1)}" width="${Math.max(0, w).toFixed(1)}" height="${Math.max(0, h).toFixed(1)}"/>`;
/** Lines of words from a point down. @param {number} x @param {number} y @param {string[]} lines @param {string} kind */
const label = (x, y, lines, kind) => lines.map((line, i) => `<text class="${kind}" x="${x.toFixed(1)}" y="${(y + i * 19).toFixed(1)}">${line}</text>`).join("");
/** A part of a picture that leads on. @param {string} to @param {string} name what it is, for who hears the page @param {string} what */
const link = (to, name, what) => `<a href="${to}" aria-label="${name}">${what}</a>`;
/** How many stand side by side when a box is filled with some of one size, each as large as can be. @param {number} many @param {number} w @param {number} h */
const across = (many, w, h) => { let best = 1, size = 0; for (let n = 1; n <= many; n++) { const s = Math.min(w / n, h / Math.ceil(many / n)); if (s > size) [best, size] = [n, s]; } return best; };
/** A box cut into parts as large as their numbers, each as near to a square as it goes (Bruls, Huizing and van Wijk's squarified treemap). @param {number[]} parts the largest first @param {number} w @param {number} h @returns {[x: number, y: number, w: number, h: number][]} */
function cut(parts, w, h) {
  const cuts = /** @type {[number, number, number, number][]} */ ([]), scale = (w * h) / parts.reduce((a, b) => a + b, 0);
  for (let x = 0, y = 0, i = 0; i < parts.length; ) {
    const wide = w - x > h - y, side = Math.min(w - x, h - y), first = parts[i] * scale;
    // (A row along the shorter side takes one more for as long as its longest part gets less long.)
    let sum = first, end = i + 1, worst = Math.max((side * side) / first, first / (side * side));
    for (; end < parts.length; end++) {
      const area = parts[end] * scale, all = sum + area, next = Math.max((side * side * first) / (all * all), (all * all) / (side * side * area));
      if (next > worst) break;
      [sum, worst] = [all, next];
    }
    const deep = sum / side;
    for (let at = 0; i < end; i++) { const long = (parts[i] * scale) / deep; cuts.push(wide ? [x, y + at, deep, long] : [x + at, y, long, deep]); at += long; }
    if (wide) x += deep; else y += deep;
  }
  return cuts;
}

/** By a subject's slug. @type {Record<string, (to: To) => Promise<Picture>>} */
export const pictures = {
  /** Twenty-one boxes of a million: what exists, what of it hasn't moved in ten years, what is still to come. */
  async coins(to) {
    const [all, left, old] = await now("circulating_supply", "unmined_supply", "age_over_10y_supply");
    return {
      figure: `${(all / 1e6).toFixed(1)}M`, says: "of the 21 million there will ever be. Each box is one million",
      draw(w, h, clear) {
        const across = w > 1.8 * h ? 7 : 3, wide = w / across, tall = h / (21 / across), gap = 2;
        const boxes = (/** @type {number} */ amount, /** @type {string} */ kind) => Array.from({ length: Math.ceil(amount / 1e6) }, (_, i) => box((i % across) * wide + gap, Math.floor(i / across) * tall + gap, (wide - 2 * gap) * Math.min(1, amount / 1e6 - i), tall - 2 * gap, kind)).join("");
        const x = (across - 1) * wide, y = h - tall;
        return link(to("coins", "unmined_supply"), "Bitcoin still to come", `${box(x + gap + 0.75, y + gap + 0.75, wide - 2 * gap - 1.5, tall - 2 * gap - 1.5, "hollow")}`)
          + link(to("coins", "circulating_supply"), "Bitcoin there are", boxes(all, "pale")) + link(to("holders", "age_over_10y_supply"), "Bitcoin not moved in 10 years", boxes(old, "deep") + (tall < 50 ? label(12, tall / 2 + 5, [`not since ${new Date().getUTCFullYear() - 10}`], "white") : label(12, 26, ["not moved", "in 10 years"], "white")))
          // (Last, over the boxes: where the clock's strip pushes it to the left it reaches into the one begun.)
          + `<text class="end-of ink" pointer-events="none" x="${clear - 12}" y="${y + tall / 2 + 5}">to come</text>`;
      },
      tells: [
        { figure: million(old), words: "# haven’t moved in ten years.", to: to("holders", "age_over_10y_supply") },
        { figure: whole(left), words: "# are still to come.", to: to("coins", "unmined_supply") },
        unusual(await lifeOf("subsidy_sum_24h"), "# were made in the last 24 hours", to("mining", "subsidy_sum_24h")),
      ],
    };
  },
  /** All that hold bitcoin as one field, and in it, as large as they are many, those that hold a hundredth, one, a hundred. */
  async addresses(to) {
    const held = ["1m_sats", "1_btc", "100_btc", "10k_btc"].map((size) => `balance_over_${size}_address_count`), [all, cent, one, hundred, giant] = await now("funded_address_count", ...held), [toCent, toOne, toHundred, toGiant] = held.map((id) => to("addresses", id));
    return {
      figure: `${(all / 1e6).toFixed(1)}M`, says: "hold bitcoin. The small square: those with one or more",
      draw(w, h, clear) {
        // (As large as they are many: a square, or where the field is too low for one, as high as the field.)
        const part = (/** @type {number} */ many, /** @type {string} */ kind) => { const area = (w * h * many) / all, tall = Math.min(h, Math.sqrt(area)); return { tall, wide: area / tall, drawn: box(0, h - tall, area / tall, tall, kind) }; };
        const [a, b, c] = [part(cent, "paler"), part(one, "white"), part(hundred, "deep")];
        return link(to("addresses", "funded_address_count"), "All that hold bitcoin", box(0, 0, w, h, "pale") + `<text class="end-of on-pale" x="${clear - 14}" y="28">all ${million(all)}</text>`)
          + link(toCent, "Those with 0.01 or more", a.drawn + label(12, h - a.tall + 24, [`${million(cent)} hold`, "0.01 or more"], "dark"))
          + link(toOne, "Those with one or more", b.drawn + label(b.wide + 10, h - 70, [whole(one), "one or more"], "dark"))
          + link(toHundred, "Those with 100 or more", c.drawn + label(b.wide + 10, h - 27, [whole(hundred), "100 or more"], "dark"));
      },
      tells: [
        { figure: whole(one), words: `# hold a whole bitcoin or more: one in ${Math.round(all / one)}.`, to: toOne },
        { figure: whole(giant), words: "# hold more than ten thousand each.", to: toGiant },
        unusual(await lifeOf("new_address_count_sum_24h"), "# were used for the first time in the last 24 hours", to("addresses", "new_address_count_sum_24h")),
      ],
    };
  },
  /** Every day's price, cut at today's: the days it was higher dark, those it was lower light. */
  async price(to) {
    const [life, tops] = await Promise.all([lifeOf("price"), highs(), fetchToday(["price_return_1y", "price_drawdown"])]), [by, off] = ["price_return_1y", "price_drawdown"].map((id) => current.get(id)?.value), today = current.get("price")?.value ?? life.days[life.days.length - 1];
    life.days[life.days.length - 1] = today;
    const born = begins(life.days), days = life.days.slice(born), top = Math.max(...days), over = days.filter((v) => v > today).length, under = days.filter((v) => v < today).length, record = Math.max(today, ...tops);
    /** The days it was higher, in runs, the longest first. */
    const runs = /** @type {[number, number][]} */ ([]);
    days.forEach((v, i) => { if (v <= today) return; const run = runs[runs.length - 1]; if (run?.[1] === i) run[1]++; else runs.push([i, i + 1]); });
    runs.sort(([a, b], [c, d]) => d - c - (b - a));
    return {
      figure: brief("Dollars", today), says: `for one bitcoin${livePrice ? "" : " at the last block"}. Below, each day since ${new Date(momentOf(born)).getUTCFullYear()}`,
      draw(w, h, clear) {
        const x = (/** @type {number} */ i) => ((i * w) / days.length).toFixed(1), y = (/** @type {number} */ v) => (h - (v / top) * (h - 6)).toFixed(1), line = Number(y(today));
        const area = (/** @type {number} */ from, /** @type {number} */ end) => `M${x(from)} ${h}${days.slice(from, end).map((v, i) => `L${x(from + i)} ${y(v)}`).join("")}L${x(end)} ${y(days[end - 1])}V${h}Z`;
        const [from, end] = (runs[0] ?? [0, 0]).map((i) => Math.min(clear, (i * w) / days.length)), room = end - from;
        const higher = !over ? "" : room > 54 ? label((from + end) / 2, Math.max(line, h - 130) + 24, ["higher", ...(room > 84 ? [`on ${whole(over)}`] : ["on", whole(over)]), "days"], "white mid") : label(12, line - 29, [`higher on ${whole(over)} days, dark`], "ink");
        return link(to("price", "price"), "The price of each day", `${box(0, 0, w, h, "clear")}<path class="pale" d="${area(0, days.length)}"/><path class="deep" d="${runs.map(([a, b]) => area(a, b)).join("")}"/><path class="line" d="M0 ${line}H${w}"/>${label(12, line - 10, ["today’s price"], "ink")}${label(12, line + 24, [`lower on ${whole(under)} days`], "ink")}${higher}`);
      },
      tells: [
        ...(by == null ? [] : [{ figure: `${by < 0 ? "Down" : "Up"} ${brief("Percent", Math.abs(by))}`, words: "# over the past year.", to: to("price", "price_return_1y"), side: by < 0 ? /** @type {const} */ ("loss") : /** @type {const} */ ("gain") }]),
        ...(off == null ? [] : [off < 0 ? { figure: brief("Percent", -off), words: `# below its highest, ${brief("Dollars", record)} on ${shortDate(tops.indexOf(record))}.`, to: to("price", "price_drawdown"), side: /** @type {const} */ ("loss") } : { figure: brief("Dollars", record), words: "# is the highest it has ever been.", to: to("price", "price_drawdown"), side: /** @type {const} */ ("gain") }]),
        unusual(life, "# today", to("price", "price")),
      ],
    };
  },
  /** What a dollar pays for, a circle for each payment. (The middle one of today’s, as on the front.) */
  async fees(to) {
    const { face, of, after } = subjects[2], [[high, share, price], paid] = await Promise.all([now("tx_fee_p90", "fee_share_24h", "price"), lifeOf("fees_sum_24h_usd"), fetchLines([{ id: face, dated: "week1", of }])]);
    const dollars = (/** @type {number} */ v) => (v * price) / 1e8, each = current.get(face)?.value, sum = [1, 10, 100, 1000].find((sum) => sum / each >= 2) ?? 1e4, many = Math.floor(sum / each);
    return {
      figure: write("FeeDollars", each), says: `${after}. ${sum === 1 ? "A dollar" : `$${whole(sum)}`} pays for ${whole(many)} of them:`,
      draw(w, h) {
        const n = across(many, w, h), wide = w / n, tall = h / Math.ceil(many / n), r = (0.43 * Math.min(wide, tall)).toFixed(1);
        return link(to("fees", face), "What half of all payments paid, or less", box(0, 0, w, h, "clear") + Array.from({ length: many }, (_, i) => `<circle class="deep" cx="${(((i % n) + 0.5) * wide).toFixed(1)}" cy="${((Math.floor(i / n) + 0.5) * tall).toFixed(1)}" r="${r}"/>`).join(""));
      },
      tells: [
        { figure: write("FeeDollars", dollars(high)), words: `# or more is what one payment in ten paid ${daySaid(0)}.`, to: to("fees", "tx_fee_p90") },
        { figure: `${share.toFixed(1)}%`, words: "# of what miners earn is fees. The rest is new bitcoin.", to: to("fees", "fee_share_24h") },
        unusual(paid, "# was paid by all together in the last 24 hours", to("fees", "fees_sum_24h_usd")),
      ],
    };
  },
  /** The newest block, cut into its transactions, each as large as the room it takes. */
  async transactions(to) {
    const [{ start: height, data: [first] }, { data: [many] }] = await read("/api/series/bulk?index=height&start=-1&series=first_tx_index,tx_count"), [{ data }, life] = await Promise.all([read(`/api/series/tx_vsize/tx_index?start=${first}&end=${first + many}`), lifeOf("tx_count_sum_24h")]);
    const sizes = data.map((/** @type {number} */ size, /** @type {number} */ i) => ({ size, i })).sort((/** @type {{ size: number }} */ a, /** @type {{ size: number }} */ b) => b.size - a.size), all = data.reduce((/** @type {number} */ a, /** @type {number} */ b) => a + b, 0);
    const largest = sizes.slice(0, 5), names = await Promise.all(largest.map((/** @type {{ i: number }} */ { i }) => read(`/api/series/txid/tx_index?start=${first + i}&end=${first + i + 1}`).then(({ data }) => data[0])));
    const share = (/** @type {number} */ size) => `${((100 * size) / all).toFixed(1)}%`;
    return {
      figure: whole(data.length), says: `in the newest block, ${whole(height)}. Each box is one, as large as the room it takes`,
      draw(w, h, clear) {
        const drawn = cut(sizes.map((/** @type {{ size: number }} */ { size }) => size), w, h), kinds = { pale: "", paler: "" };
        drawn.forEach(([x, y, wide, tall], k) => { if (k < names.length) return; const gap = Math.min(1, 0.08 * Math.min(wide, tall)); kinds[k % 2 ? "pale" : "paler"] += `M${(x + gap).toFixed(1)} ${(y + gap).toFixed(1)}h${(wide - 2 * gap).toFixed(1)}v${(tall - 2 * gap).toFixed(1)}h${(2 * gap - wide).toFixed(1)}z`; });
        return link(to("transactions", "tx_vsize"), "The size of each transaction", Object.entries(kinds).map(([kind, d]) => `<path class="${kind}" d="${d}"/>`).join(""))
          + names.map((name, k) => { const [x, y, wide, tall] = drawn[k], room = Math.min(wide, clear - x); return link(`/explorer/tx/${name}`, `A transaction as large as ${share(sizes[k].size)} of the block`, box(x + 1, y + 1, wide - 2, tall - 2, "deep") + (room > 100 && tall > 54 ? label(x + 11, y + 25, [share(sizes[k].size), "of the block"], "white") : room > 56 && tall > 32 ? label(x + 8, y + 22, [share(sizes[k].size)], "white") : "")); }).join("");
      },
      tells: [
        { figure: share(largest.reduce((/** @type {number} */ sum, /** @type {{ size: number }} */ { size }) => sum + size, 0)), words: `# of that block’s room went to its ${["one", "two", "three", "four", "five"][largest.length - 1]} largest.`, to: `/explorer/block/${height}` },
        { figure: write("Count", first + data.length), words: "# have been made since 2009.", to: to("transactions", "tx_count_cumulative") },
        unusual(life, "# were made in the last 24 hours", to("transactions", "tx_count_sum_24h")),
      ],
    };
  },
  /** The blocks of the last 24 hours, by who found them. */
  async mining(to) {
    const [{ pools }, [earned, left], rate] = await Promise.all([read("/api/v1/mining/pools/24h"), now("coinbase_sum_24h_usd", "blocks_to_halving"), lifeOf("hashrate")]);
    const found = pools.filter((/** @type {{ blockCount: number }} */ { blockCount }) => blockCount), many = found.reduce((/** @type {number} */ sum, /** @type {{ blockCount: number }} */ { blockCount }) => sum + blockCount, 0), tones = ["deep", "pale", "paler"];
    return {
      figure: whole(many), says: "blocks in the last 24 hours. Each box is one, by who found it",
      draw(w, h, clear) {
        const n = across(many, w, h), wide = w / n, tall = h / Math.ceil(many / n), fit = Math.floor(clear / wide + 1e-6);
        const cell = (/** @type {number} */ i, /** @type {string} */ kind, cells = 1) => box((i % n) * wide + 1, Math.floor(i / n) * tall + 1, wide * cells - 2, tall - 2, kind);
        let next = 0;
        return found.map((/** @type {{ name: string, slug: string, blockCount: number }} */ { name, slug, blockCount }, /** @type {number} */ k) => {
          const from = next, end = (next += blockCount), kind = tones[k % 3], said = `${name.replaceAll("&", "&amp;").replaceAll("<", "&lt;")} ${blockCount}`, need = Math.ceil((said.length * 8.4 + 18) / wide);
          // (Its name stands on its own boxes, in the first row that has the room.)
          let at = from;
          while (at < end && Math.min(end, Math.floor(at / n) * n + fit) - at < need) at = (Math.floor(at / n) + 1) * n;
          const named = at < end && tall > 21, boxes = Array.from({ length: blockCount }, (_, i) => (named && from + i >= at && from + i < at + need ? "" : cell(from + i, kind))).join("");
          return link(to("mining", `pool_${slug}_block_count_sum_24h`), `${said} blocks`, boxes + (named ? cell(at, kind, need) + label((at % n) * wide + 10, (Math.floor(at / n) + 0.5) * tall + 5.5, [said], kind === "deep" ? "white" : kind === "pale" ? "on-pale" : "dark") : ""));
        }).join("");
      },
      tells: [
        unusual(rate, "# guesses are made every second to find one", to("mining", "hashrate"), `${brief("Count", rate.days[rate.days.length - 1] / 1e18)} billion billion`),
        { figure: write("Dollars", earned), words: "# is what the miners earned with them.", to: to("mining", "coinbase_sum_24h_usd") },
        { figure: whole(left), words: "# more blocks, and a block brings half as much new bitcoin.", to: to("mining", "blocks_to_halving") },
      ],
    };
  },
  /** All bitcoin there was in each month, by how long it had been still. */
  async holders(to) {
    const byAge = to("holders", "", { in: "how-long-they-have-stayed" });
    const ids = ["circulating_supply", "age_over_15y_supply", "age_over_5y_supply", "age_over_1y_supply"];
    const [lives, still] = await Promise.all([read(`/api/series/bulk?index=month1&start=0&series=${ids}`), lifeOf("age_over_6m_supply_share")]), [all, ...stayed] = lives.map((/** @type {{ data: number[] }} */ { data }) => data), [old] = stayed;
    /** Of each month's bitcoin, how much was still for 15 years, for 5, for one: 0 to 1. */
    const edges = stayed.map((life) => all.map((/** @type {number} */ sum, /** @type {number} */ i) => life[i] / (sum || 1))), last = all.length - 1;
    return {
      figure: `1 in ${Math.round(1 / edges[0][last])}`, says: "bitcoin hasn’t moved in 15 years. All of it since 2009, by when it last moved:",
      draw(w, h, clear) {
        const layer = (/** @type {number[]} */ edge, /** @type {string} */ kind) => `<path class="${kind}" d="M0 ${h}${edge.map((v, i) => `L${((i * w) / last).toFixed(1)} ${(h - v * h).toFixed(1)}`).join("")}V${h}Z"/>`;
        // (Each age is named where it ends today; the smallest beside itself, its foot too narrow for words. The third stands low in its layer, whose upper edge falls to the left.)
        const name = (/** @type {string} */ said, /** @type {string} */ kind, /** @type {number} */ up, right = clear - 12) => `<text class="end-of ${kind}" x="${right.toFixed(1)}" y="${(h - up * h + 5.5).toFixed(1)}">${said}</text>`, [a, b, c] = edges.map((edge) => edge[last]);
        return link(byAge, "All bitcoin, by how long it has stayed", box(0, 0, w, h, "paler") + layer(edges[2], "pale") + layer(edges[1], "ground") + name("within a year", "dark", (1 + c) / 2) + name("1 to 5 years ago", "on-pale", (c + b) / 2) + name("5 to 15 years ago", "ink", 0.4 * b + 0.6 * a) + label(12, 26, ["2009"], "dark"))
          + link(to("holders", "age_over_15y_supply"), "Bitcoin not moved in 15 years", layer(edges[0], "white") + name("over 15 years ago", "ink", 17 / h, Math.min(clear - 12, (begins(edges[0]) * w) / last - 6)));
      },
      tells: [
        { figure: million(old[last]), words: "# bitcoin haven’t moved in 15 years.", to: to("holders", "age_over_15y_supply") },
        { figure: `${Math.round(100 * (1 - edges[2][last]))}%`, words: "# of all bitcoin moved within the past year.", to: byAge },
        unusual(still, "# hasn’t moved in six months", to("holders", "age_over_6m_supply_share")),
      ],
    };
  },
};
