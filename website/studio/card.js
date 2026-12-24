// @ts-check
// Studio's share card (studio.card), by the rules of /assets/card.js: Studio's address beside Bitview's mark, its chart's
// title (with its cohort or context) under them in at most two lines, its legend's names in a row when it draws more
// than one, and the chart under them all, drawn by the chart library as a card (asCard), its dates under it: it ends over
// the band X lays its title on, so that title hides no word and no line. Loaded only when a card is asked for.
import { CARD, drawMark } from "/assets/card.js";
import { asCard, drawLegend } from "/modules/bitview-charts/card.js";
import { drawn, unitFor } from "/studio/chart.js";
import { BOLD, chart, chartShot, CHART_TEXT, css, engine, fitMargins, laidOut, layOutLegends, LIVE, presets, resolved, takenAt } from "/studio/app.js";
import { format, SIGNS } from "/studio/format.js";
import { labelOf, titleOf } from "/studio/looks.js";
import { menus } from "/studio/later.js";
import { STUDIO_ORIGIN } from "/studio/page-info.js";
import { presetIndex, presetName } from "/studio/preset-charts.js";
import { fitted } from "/studio/sketch.js";
import { heatLike, paints } from "/studio/vocabulary.js";
/** @import { Preset } from "/studio/presets-edit.js" */

/**
 * Card px: the address' and the legend's words, to be read where a message shows a card 300 wide; between the rows; the
 * headline's letters drawn closer, and its two lines' height.
 */
const WORDS = 40, GAP = 20, TRACKING = -0.03, LEADING = 1.1;
/** Studio's address as a card says it: whole, as a chart's own would be cut, and one cut can't be typed. */
const ADDRESS = STUDIO_ORIGIN.replace("https://", "");
/**
 * The chart's text is drawn at CHART_TEXT CSS px: the chart is laid out at the card's box shrunk by K and drawn K times as
 * dense, so its axes' words, and the tagged value, come out at CARD.TEXT exactly, and the rest in proportion.
 */
const K = CARD.TEXT / CHART_TEXT;

/**
 * The card of the chart open (drawn: see studio.ready), `width` × `height` px; its card px are `width` / 1200 of those.
 * `date`: the day its numbers were read, in Bitview's mark (see card.js's drawMark).
 * @param {number} width @param {number} height @param {string} [date]
 */
export async function cardPicture(width, height, date) {
  if (!menus.canvasReadable()) throw new Error(menus.UNREADABLE);
  const scale = width / CARD.WIDTH, H = height / scale, [ex] = CARD.EDGE, room = CARD.WIDTH - 2 * ex, sans = css("--sans");
  const canvas = document.createElement("canvas");
  canvas.width = width;
  canvas.height = height;
  const g = /** @type {CanvasRenderingContext2D} */ (canvas.getContext("2d"));
  // (The chart's own ground under it all: the card reads as one piece.)
  g.fillStyle = engine.theme.background;
  g.fillRect(0, 0, width, height);
  const mark = await drawMark(g, scale, date);
  g.scale(scale, scale);
  const plain = `510 ${WORDS}px ${sans}`, bold = `${BOLD} ${CARD.HEADLINE}px ${sans}`;
  g.font = plain;
  g.fillStyle = css("--ink");
  g.textBaseline = "middle";
  g.fillText(ADDRESS, ex, (mark.top + mark.bottom) / 2);
  g.textBaseline = "alphabetic";
  g.font = bold;
  g.letterSpacing = `${TRACKING * CARD.HEADLINE}px`;
  const lines = menus.twoLines(g, titleOf(chart), room).map((line) => fitted(g, line, room)), ascent = g.measureText(lines[0]).actualBoundingBoxAscent;
  const headBase = mark.bottom + GAP + ascent, headEnd = headBase + (lines.length - 1) * LEADING * CARD.HEADLINE + g.measureText(lines.at(-1) ?? "").actualBoundingBoxDescent;
  lines.forEach((line, i) => g.fillText(line, ex, headBase + i * LEADING * CARD.HEADLINE));
  g.letterSpacing = "0px";
  g.font = plain;
  // (Its legends placed now, not on the next frame: a tab drawing none still has the chart before's.)
  layOutLegends();
  const look = lookOf(), keysBase = headEnd + GAP + WORDS * 0.75, keyed = chart.legend === "off" ? 0 : drawLegend(g, engine, ex, keysBase, room, look);
  const top = keyed ? keysBase + WORDS * 0.3 + GAP : headEnd + GAP;
  // (The dates' words stand on X's band, the rest of their row under them in it.)
  const box = { width: room, height: H - CARD.BAND[1] + ((engine.timeHeight - CHART_TEXT) / 2) * K - top };
  if (box.height < 4 * CARD.TEXT) throw new Error(`A card ${width}×${height} leaves the chart no room`);
  // (The panes' margins fitted to their room as the card lays them out, and again as the page's is put back.)
  const fit = engine.onLayout(fitMargins);
  try {
    const shot = await takenAt((read) => laidOut({ width: box.width / K, height: box.height / K, sized: true, bare: true, ratio: K * scale }, read), true, () => asCard(engine, { ahead: false, ...look }, chartShot));
    g.setTransform(1, 0, 0, 1, 0, 0);
    g.drawImage(shot, Math.round(ex * scale), Math.round(top * scale));
  } finally {
    fit();
  }
  return canvas;
}

/**
 * How the card draws the chart open (asCard's look). Its subject, what it shows: the layer named as
 * the preset is (a preset's name is its subject's label: "MVRV"), else the first outside the price's pane (a preset
 * puts the price over what it's about), else the price, else the first layer. Its value alone is tagged, with its
 * unit (a stack of every line's would run off a card's short panes; none for a share of a stack, or a layer with no
 * one value); its pane is as tall as the tallest; a pane holding only the price beside a subject drawn elsewhere gets
 * no room (the card has none to spare). Each axis that reads in one unit with a sign has it on its numbers (a page's
 * leave them off, its legend saying each; a heatmap's unit is its cells', not its axis's).
 */
function lookOf() {
  const i = presetIndex(chart), name = i >= 0 ? presetName(/** @type {Preset[]} */ (presets)[i]) : titleOf(chart);
  const shown = chart.layers.filter((layer) => paints(layer) && layer.type !== "signal" && drawn.get(layer.id));
  // (A price colored from another layer is what its chart is about.)
  const priced = (/** @type {{ series?: string, colorFrom?: string }} */ layer) => LIVE.has(layer.series ?? "") && !layer.colorFrom, price = shown.find(priced), others = shown.filter((layer) => !priced(layer));
  const subject = others.find((layer) => labelOf(layer) === name) ?? others.find((layer) => layer.pane !== price?.pane) ?? price ?? others[0];
  const most = Math.max(...engine.panes.map((pane) => pane.share));
  // (A signal marks its pane: the price under one is read with it.)
  const kept = new Set([...others, ...chart.layers.filter((layer) => paints(layer) && layer.type === "signal")].map((layer) => layer.pane));
  const shares = chart.panes.map((pane, k) => (subject && pane.id !== subject.pane && !kept.has(pane.id) ? 0 : pane.id === subject?.pane ? most : (engine.panes[k]?.share ?? 0)));
  const unitOf = (/** @type {any} */ layer) => unitFor(layer, resolved?.results.get(layer.id));
  const signs = chart.panes.map((pane) => (pane.stack === "percent" ? [null, null] : ["right", "left"].map((side) => {
    const units = new Set(shown.filter((layer) => !heatLike(layer) && layer.pane === pane.id && (layer.side === "left" ? "left" : "right") === side).map(unitOf));
    const [unit] = units;
    return units.size === 1 && Object.hasOwn(SIGNS, unit) ? /** @type {[string, string]} */ (SIGNS[/** @type {keyof typeof SIGNS} */ (unit)]) : null;
  })));
  const series = subject && chart.panes.find((pane) => pane.id === subject.pane)?.stack !== "percent" ? drawn.get(subject.id) : null;
  const unit = subject ? unitOf(subject) : "";
  return {
    shares,
    signs,
    tagged: { series: series ? [series.engine, series.edge].filter(Boolean) : [], format: (/** @type {number} */ value) => format(value, unit) },
  };
}
