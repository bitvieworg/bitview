// @ts-check
// The Miners pages' line charts, drawn by the site's chart library. Both lie far down the page, so the library is read
// only as a chart nears the screen, its room held from the start so nothing under it moves.
import { dayDate } from "./data.js";
import { fullDate, monthYear, pct } from "./kit.js";

const DARK = matchMedia("(prefers-color-scheme: dark)");
/** A span longer than this (in days) names years only on the time axis: a lone month between years reads as noise. */
const YEARLY = 3 * 365.25;
/** The fewest days a view shows. */
const SEASON = 90;

/** A share as the charts write it: a value as the page writes shares, a tick (given the step between ticks) to the step's last digit. */
export const share = (/** @type {number} */ v, /** @type {number | undefined} */ step) => pct(v, step === undefined ? undefined : step < 0.0099 ? 1 : 0);

/**
 * @param {HTMLElement} host
 * @param {{ start: number, series: { name: string, tone: string, values: (number | null)[] }[], max: number, format: (v: number, step?: number) => string,
 *   height: number, area?: boolean }} o `start`, the first value's day; `values`, null on a
 *   day with none, a gap; `tone`, the page's colour (`--tone`) a series is drawn in; the last on top
 */
export function lineChart(host, o) {
  host.classList.add("chart"), host.style.setProperty("--rows", String(o.series.length)), host.style.setProperty("--plot", `${o.height}px`);
  host.role = "img";
  host.ariaLabel = `${o.series.map((s) => s.name).join(" and ")}, ${monthYear(dayDate(o.start))} to today`;
  new IntersectionObserver(([entry], watch) => entry.isIntersecting && (watch.disconnect(), import("/modules/bitview-charts/index.js").then((library) => draw(host, o, library)).catch(console.error)), { rootMargin: "600px" }).observe(host);
}

/** @param {HTMLElement} host @param {Parameters<typeof lineChart>[1]} o @param {typeof import("/modules/bitview-charts/index.js")} library */
function draw(host, o, { createChart, Band, Line }) {
  const box = host.appendChild(document.createElement("div"));
  box.style.height = `${o.height}px`;
  // (Colours read inside the chart's box, where a card's tile colours apply; `light-dark()` resolved for the canvases.)
  const probe = host.appendChild(document.createElement("i"));
  probe.hidden = true;
  const tone = (/** @type {string} */ css) => ((probe.style.color = css), getComputedStyle(probe).color);
  const font = `500 11px ${getComputedStyle(host).getPropertyValue("--mono")}`;
  const theme = () => ({ background: tone("var(--ground)"), text: tone("var(--soft)"), grid: tone("var(--line)"), font, crosshair: tone("var(--soft)"), across: "transparent", badge: tone("var(--ink)"), separator: "transparent", active: tone("var(--shared)") });
  const t0 = dayDate(o.start).getTime() / 1000, n = o.series[0].values.length;
  const chart = createChart(box, { theme: theme(), timeHeight: 24, embedded: true, dateFormat: (t) => fullDate(new Date(t * 1000)) });
  chart.setTimes(Float64Array.from({ length: n }, (_, i) => t0 + i * 86400));
  // (A view of a season at least: each day is a 30 days' share, which a closer look only blurs.)
  chart.onLayout(() => (chart.time.maxSpacing = chart.time.width / SEASON));
  const yearsOnly = (/** @type {number} */ _t, /** @type {string} */ kind) => (kind === "year" ? null : "");
  let yearly = false;
  chart.onRange((/** @type {number} */ a, /** @type {number} */ b) => {
    if (b - a > YEARLY !== yearly) (yearly = !yearly), (chart.timeAxis.format = yearly ? yearsOnly : null), chart.invalidate(true);
  });
  // (The library hands a tick's step to every value it writes; a reading keeps the page's own precision without it.)
  const value = (/** @type {number} */ v) => o.format(v), pane = chart.addPane({ format: value });
  pane.setFormat(value, (values) => values.map((v) => o.format(v, values.length > 1 ? values[1] - values[0] : undefined)));
  // (Every series fitted to 0 to `max` whatever is in view: one scale as the view moves, and a fitted one, which a drag
  // never slides up or down as it does a range set by hand.)
  const held = (/** @type {number} */ _a, /** @type {number} */ _b, /** @type {boolean} */ _positive, /** @type {Float64Array} */ out) => ((out[0] = Math.min(out[0], 0)), (out[1] = Math.max(out[1], o.max)));
  const drawn = o.series.map((s) => {
    const values = Float64Array.from(s.values, (v) => v ?? NaN), area = o.area ? pane.add(new Band({ upper: values })) : null, line = pane.add(new Line({ values }));
    for (const series of [area, line]) if (series) series.fit = held;
    return { s, area, line };
  });
  const legend = pane.setLegend();
  host.prepend(legend.element);
  const paint = () => {
    chart.theme = theme();
    for (const { s, area, line } of drawn) {
      line.setStyle({ color: tone(`var(--${s.tone})`) });
      area?.set({ color: tone(`color-mix(in srgb, var(--${s.tone}) 22%, transparent)`), fade: tone(`color-mix(in srgb, var(--${s.tone}) 2%, transparent)`) });
    }
    legend.set(drawn.map(({ s, line }) => ({ id: s.name, series: [line], label: s.name })));
    chart.fitAxes(), chart.invalidate(true);
  };
  DARK.addEventListener("change", paint), document.fonts.load(font).then(paint).catch(console.error);
  // (A double-click on the dates brings every day back into view.)
  chart.onTimeReset(() => chart.controller.viewTo(chart.time.shown(n)));
  paint(), chart.show(n);
}
