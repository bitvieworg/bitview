// @ts-check
// The picture "Save the chart" saves: whose it is, the news in two lines and the day, then the top chart as it opens.
// Loaded at the tap.
import { picture } from "/modules/bitview-charts/picture.js";

/** The picture, in its own pixels; `SCALE`, how many of them the chart takes for a CSS px, so its labels can be read in a small copy. */
const WIDTH = 1600, HEIGHT = 900, SCALE = 2.3, EDGE = 56, RIGHT = 40, TOP = 318, FOOT = 20;
const TITLE = "600 56px Unbounded", WORDS = "500 36px Inter", NAME = "600 40px Inter", SIDE = "600 30px Inter", LOGO = 42;

/**
 * @param {object} of
 * @param {(box: HTMLElement, around: HTMLElement) => import("/modules/bitview-charts/index.js").Chart} of.draw the chart, drawn in `box`, its horizon told on `around`
 * @param {{ paper: string, ink: string, text: string, exposed: string, hidden: string }} of.colors
 * @param {[string, string]} of.headline @param {string} of.line under it @param {string} of.name the file's
 */
export async function save({ draw, colors, headline, line, name }) {
  const canvas = document.createElement("canvas"), g = /** @type {CanvasRenderingContext2D} */ (canvas.getContext("2d"));
  canvas.width = WIDTH;
  canvas.height = HEIGHT;
  const logo = new Image();
  logo.src = "/assets/logo/logo.svg";
  await Promise.all([logo.decode(), ...[TITLE, WORDS, NAME].map((font) => document.fonts.load(font))]);
  /** @param {string} text @param {number} x @param {number} y @param {string} font @param {string} color */
  const say = (text, x, y, font, color) => {
    g.font = font;
    g.fillStyle = color;
    g.fillText(text, x, y);
  };
  g.fillStyle = colors.paper;
  g.fillRect(0, 0, WIDTH, HEIGHT);
  g.drawImage(logo, EDGE, 28, LOGO, LOGO);
  say("Bitview", EDGE + LOGO + 14, 62, NAME, colors.ink);
  g.letterSpacing = "-1px";
  headline.forEach((text, i) => say(text, EDGE, 148 + 66 * i, TITLE, colors.ink));
  g.letterSpacing = "0px";
  say(line, EDGE, 270, WORDS, colors.text);

  // (Out of sight, not hidden: a chart takes the size its box has on the page.)
  const around = document.body.appendChild(document.createElement("div")), box = around.appendChild(document.createElement("div"));
  around.style.cssText = `position: fixed; left: -200vw; top: 0; width: ${(WIDTH - EDGE - RIGHT) / SCALE}px; height: ${(HEIGHT - TOP - FOOT) / SCALE}px`;
  box.style.height = "100%";
  try {
    const chart = draw(box, around);
    chart.pixelRatio = SCALE;
    chart.layout();
    g.drawImage(picture(chart), EDGE, TOP);
    const horizon = TOP + parseFloat(around.style.getPropertyValue("--line")) * SCALE, beside = EDGE + (chart.width - chart.axisShown) * SCALE + 20;
    g.fillStyle = colors.ink;
    g.fillRect(0, horizon, WIDTH, 2);
    say("exposed", beside, horizon - 14, SIDE, colors.exposed);
    say("hidden", beside, horizon + 36, SIDE, colors.hidden);
    chart.destroy();
  } finally {
    around.remove();
  }

  const png = await new Promise((done) => canvas.toBlob(done, "image/png"));
  if (!png) throw new Error("the browser gave no image");
  const link = document.createElement("a");
  link.href = URL.createObjectURL(png);
  link.download = name;
  link.click();
  // (Kept while a browser may still be asking where it goes, as Safari's sheet on an iPhone does.)
  setTimeout(() => URL.revokeObjectURL(link.href), 40_000);
}
