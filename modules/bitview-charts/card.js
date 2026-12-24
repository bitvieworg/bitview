// @ts-check
// A share card's look: the chart drawn for one picture with a card's settings, put back after, and its legend drawn
// from its model for the words above it. Its own module, apart from index.js, so a page loads it only when it makes a
// card, not with its first chart.
import { lineOf } from "./candles.js";
import { KEY } from "./legend.js";
import { Levels } from "./levels.js";
import { PILL } from "./tags.js";

/** From an axis label's middle to a tag's edge, the least that reads as two things: half its height and a gap, in CSS px. */
const LABEL_ROOM = 10;
/** The most of a pane's height its margins take, each: a card's short panes keep half for their lines. */
const MARGIN = 0.25;

/**
 * `draw()` (a `picture(chart, ...)`) with the chart in a card's look, put back after:
 * - `ahead`: whether the dates name the room past the data.
 * - `shares`: each pane's share of the height, by its index (0: none, its room the others').
 * - `tagged`: the `series` whose lines alone are tagged with their last value, `format` writing it (a stack of every
 *   line's tag runs off a small picture's short panes); every other line's tag and price line, and a Levels' tags, off.
 *   Its pane keeps room for it at the foot, and an axis label it touches is left out: on a page that lies half under
 *   it, but a picture's tag never moves off it.
 * - `signs`: each pane's axes' unit sign, by its index, `[right, left]`, each `[before, after]` around every number
 *   there (the side a scale of one unit; null leaves it as it is).
 * A relative scale's labels stay as they are: they're no one unit's, and its tags are written by them.
 * @template T
 * @param {import("./index.js").Chart} chart
 * @param {{ ahead?: boolean, shares?: number[], tagged?: { series: any[], format: (v: number) => string }, signs?: ([string, string] | null)[][] }} look
 * @param {() => T} draw
 * @returns {T}
 */
export function asCard(chart, { ahead = chart.ahead, shares, tagged, signs }, draw) {
  // (Its axes widen to the card's words, and never narrow by themselves.)
  const fitted = chart.fitted, undo = /** @type {(() => void)[]} */ ([() => ((chart.fitted = fitted), chart.layout())]);
  chart.fitted = [...fitted];
  /**
   * An axis' labels rewritten: `slot` 0, its pane's right one's; 1, its left one's.
   * @param {import("./pane.js").Pane} pane @param {number} slot @param {(text: string, v: number) => string} rewrite
   */
  const relabel = (pane, slot, rewrite) => {
    if ((slot ? pane.left : pane.scale)?.relative) return;
    const side = slot ? "left" : "right", label = pane.labels[slot], ticks = pane.tickWriters[slot];
    pane.setFormat((v, step) => rewrite(label(v, step), v), ticks && ((values) => ticks(values).map((text, i) => rewrite(text, values[i]))), side);
    undo.push(() => pane.setFormat(label, ticks, side));
  };
  try {
    if (ahead !== chart.ahead) {
      const was = chart.ahead;
      chart.ahead = ahead;
      undo.push(() => (chart.ahead = was));
    }
    signs?.forEach((sides, k) => {
      const pane = chart.panes[k];
      sides?.forEach((sign, slot) => {
        if (!pane || !sign) return;
        const [before, after] = sign;
        relabel(pane, slot, (text) => (text ? text.replace(/^−?/, (minus) => minus + before) + after : text));
      });
    });
    if (shares) {
      const was = chart.panes.map((pane) => pane.share);
      chart.panes.forEach((pane, k) => (pane.share = shares[k] ?? pane.share));
      undo.push(() => chart.panes.forEach((pane, k) => (pane.share = was[k])));
      chart.layout();
    }
    if (tagged) {
      const own = new Set(tagged.series.map(lineOf).filter(Boolean));
      for (const series of chart.panes.flatMap((pane) => pane.series)) {
        if (series instanceof Levels) {
          for (const level of series.lines) {
            const was = level.tag;
            level.tag = false;
            undo.push(() => ((level.tag = was), series.changed()));
          }
          series.changed();
          continue;
        }
        const line = lineOf(series);
        if (!line) continue;
        const was = { tag: line.tag, priceLine: line.priceLine, format: line.format };
        Object.assign(line, own.has(line) ? { tag: true, format: tagged.format } : { tag: false, priceLine: false });
        undo.push(() => Object.assign(line, was));
      }
      const axes = chart.shownPanes.flatMap((pane) => [pane.scale, pane.left].flatMap((scale, slot) => (scale && pane.series.some((series, k) => pane.sides[k] === slot && own.has(lineOf(series))) ? [{ pane, scale, slot }] : [])));
      for (const pane of chart.shownPanes) for (const scale of [pane.scale, pane.left]) {
        if (!scale) continue;
        const { top, bottom } = scale, tag = axes.some((axis) => axis.scale === scale) ? PILL / 2 / pane.height : 0;
        (scale.top = Math.min(top, MARGIN)), (scale.bottom = Math.min(Math.max(bottom, tag), MARGIN));
        undo.push(() => ((scale.top = top), (scale.bottom = bottom)));
      }
      // (Drawn once for where the tags land.)
      chart.render(true);
      for (const { pane, scale, slot } of axes) {
        const { lines, at } = pane.drawnTags[slot], tags = [...at.subarray(0, lines.length)];
        relabel(pane, slot, (text, v) => (tags.some((y) => Math.abs(scale.own(v) - y) < PILL / 2 + LABEL_ROOM) ? "" : text));
      }
    }
    chart.invalidate(true);
    return draw();
  } finally {
    for (const put of undo.reverse()) put();
    chart.invalidate(true);
  }
}

/**
 * The panes' legends' items, those shown, in one row in `g` from `x` on its `baseline`, at most `room` wide, in its
 * font and fill: each its key (the legend's own, in its color) and its label; as many as fit, then how many
 * more. None when there's one or none (the picture's title names it), or when most don't fit: a few of a stack's names
 * tell nothing of the rest. `shares`: as `asCard`'s, a pane at 0 left out.
 * @param {CanvasRenderingContext2D} g @param {import("./index.js").Chart} chart @param {number} x @param {number} baseline
 * @param {number} room @param {{ shares?: number[] }} [options] @returns {number} how many were drawn
 */
export function drawLegend(g, chart, x, baseline, room, { shares } = {}) {
  const items = chart.panes.flatMap((pane, k) => ((shares?.[k] ?? pane.share) > 0 && pane.legend ? pane.legend.items : [])).filter((item) => !item.hidden && item.label);
  if (items.length < 2) return 0;
  const cap = g.measureText("M").actualBoundingBoxAscent, key = [cap * (16 / 9), cap * (12 / 9)], after = cap * 0.4, apart = cap * 1.2, ink = g.fillStyle;
  const widths = items.map((item) => key[0] + after + g.measureText(/** @type {string} */ (item.label)).width + apart), more = () => (n < items.length ? `+${items.length - n} more` : "");
  let n = items.length, at = x;
  while (n && widths.slice(0, n).reduce((sum, width) => sum + width, 0) + (n < items.length ? g.measureText(more()).width : -apart) > room) n--;
  if (n < items.length / 2) return 0;
  for (const [i, item] of items.slice(0, n).entries()) {
    const series = item.series?.[0], color = item.color ?? lineOf(series)?.color ?? series?.color ?? chart.theme.text;
    const [w, h] = key;
    g.save();
    g.translate(at, baseline - cap / 2 - h / 2);
    g.scale(w / 16, h / 12);
    g.strokeStyle = String(color);
    g.lineWidth = 1.6;
    g.lineCap = g.lineJoin = "round";
    g.stroke(new Path2D(KEY));
    g.restore();
    g.fillStyle = ink;
    g.fillText(/** @type {string} */ (item.label), at + w + after, baseline);
    at += widths[i];
  }
  g.fillText(more(), at, baseline);
  return n;
}
