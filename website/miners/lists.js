// @ts-check
// Some pools hand their miners a list of transactions another pool made. Told once: which ones, how much of the blocks it ever came
// to, and what of it is known and what assumed.
import { monthDate } from "./data.js";
import { word } from "./half.js";
import { el, monthYear, pct, reading, reads } from "./kit.js";
import { MEMBERS } from "./members.js";

const long = new Intl.DateTimeFormat("en-US", { month: "long", year: "numeric", timeZone: "UTC" });

/**
 * @param {{ total: number[], group: number[], pools: Map<string, number[]> }} read whole months (`finished`)
 * @param {import("./data.js").Frame} week
 */
export function lists({ total, group, pools }, week) {
  const own = /** @type {number[]} */ (pools.get("antpool")), listed = new Intl.ListFormat("en-GB");
  // (On it now: the server's table gives no height where they left.)
  const with_ = week.pools.filter((p) => p.slug in MEMBERS.antpool && MEMBERS.antpool[p.slug][1] === undefined).map((p) => p.name);
  const joined = group.findIndex((v, i) => v > own[i]), from = joined - 6, months = Array.from({ length: total.length - from }, (_, i) => ({ month: from + i, all: group[from + i] / total[from + i], own: own[from + i] / total[from + i] }));
  const peak = months.reduce((a, m) => (m.all > a.all ? m : a)), top = Math.max(0.55, peak.all * 1.1);
  const line = reading(), bars = months.map((m) => el("i", { style: { "--all": m.all / top, "--own": m.own / top } })), plot = el("div", { className: "shared", style: { "--half": 0.5 / top } }, el("div", { className: "bars-up" }, bars), el("span", { className: "line" }, el("em", {}, "half")));
  const rest = () => line.replaceChildren(el("span", { className: "key own" }, "found by AntPool"), el("span", { className: "key others" }, "by other pools on its list"));
  rest();
  let on = -1;
  reads(plot, { label: "Blocks made from AntPool's list, by month", count: () => months.length, start: () => months.length - 1, at: (x) => Math.min(months.length - 1, Math.max(0, Math.floor((x / plot.clientWidth) * months.length))),
    show(i) {
      bars[on]?.classList.remove("on"), bars[(on = i)]?.classList.add("on"), plot.classList.toggle("touched", i >= 0);
      if (i < 0) return rest();
      const m = months[i];
      line.replaceChildren(el("b", {}, monthYear(monthDate(m.month))), ` ${pct(m.all, 1)} of the blocks, ${pct(m.own, 1)} its own`);
    } });
  return [el("h2", {}, with_.length ? `${with_.length > 2 ? `${word(with_.length)} pools` : listed.format(with_)} ${with_.length > 1 ? "appear" : "appears"} to work from AntPool's list.` : "No other pool appears to work from AntPool's list this week."),
    el("p", { className: "sub" }, "A pool chooses which transactions go in its blocks. Some hand their miners a list that another pool made."),
    el("div", { className: "panel edge" }, line, plot, el("div", { className: "years", ariaHidden: "true" }, months.flatMap((m, i) => (m.month % 12 ? [] : [el("i", { style: { "--at": `${(i / months.length) * 100}%` } }, String(2009 + m.month / 12))])))),
    el("p", { className: "sub" }, `At its widest, in ${long.format(monthDate(peak.month))}, AntPool's list was in ${pct(peak.all)} of the blocks. AntPool itself found ${pct(peak.own)}.`),
    el("dl", { className: "known" }, el("div", {}, el("dt", {}, "Known"), el("dd", {}, el("a", { href: "https://stratum.work/" }, "stratum.work"), " has recorded the jobs pools send their miners since June 2024. Many of these pools' blocks carry exactly the transactions of a job another of them sent.")),
      el("div", {}, el("dt", {}, "Assumed"), el("dd", {}, "That AntPool writes the list, and that all of these pools' blocks came from it. Who used it before June 2024 is read from ", el("a", { href: "https://mainnet.observer/charts/mining-pools-antpool-and-friends/" }, "mainnet.observer"), ". None of this is written in the chain.")))];
}
