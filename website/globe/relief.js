// @ts-check
// Shares as land in the globe's own sand and sea. No mountains on it: readers took them for something to be read (12-23).

/** A land: its shallows, its shadow on them, its ground and its coast. (Closed outside the picture where it has no coast.) */
export function drawLand(/** @type {CanvasRenderingContext2D} */ pen, /** @type {Path2D} */ land, ground = "#e3d0a3") {
  const density = pen.getTransform().a;
  pen.save();
  Object.assign(pen, { lineJoin: "round", strokeStyle: "#6cc4bf" });
  for (const [wide, strong] of [[26, 0.07], [15, 0.12], [7, 0.2]]) {
    Object.assign(pen, { lineWidth: wide, globalAlpha: strong });
    pen.stroke(land);
  }
  Object.assign(pen, { globalAlpha: 1, shadowColor: "#02121cb0", shadowBlur: 7 * density, shadowOffsetX: 2 * density, shadowOffsetY: 3 * density, fillStyle: ground });
  pen.fill(land);
  pen.restore();
  Object.assign(pen, { strokeStyle: "#fff6dcd0", lineWidth: 1.1, lineJoin: "round" });
  pen.stroke(land);
}
/** The sea the lands lie in, from the sky's side down. */
export function drawSea(/** @type {CanvasRenderingContext2D} */ pen, /** @type {[number, number]} */ [w, h], /** @type {import("./light.js").Look} */ { sea, night }) {
  const water = pen.createLinearGradient(0, 0, w, h), mix = (/** @type {number} */ k) => `rgb(${sea.map((c, i) => Math.round(c * k + night[i] * (1 - k)))})`;
  water.addColorStop(0, mix(1));
  water.addColorStop(1, mix(0.45));
  pen.fillStyle = water;
  pen.fillRect(0, 0, w, h);
}
export function sized(/** @type {HTMLCanvasElement} */ canvas) {
  const { width, height } = canvas.getBoundingClientRect(), density = devicePixelRatio, pen = /** @type {CanvasRenderingContext2D} */ (canvas.getContext("2d"));
  // (At an unchanged size WebKit keeps the buffer, and once its graphics process has ended that one draws no strokes.)
  canvas.width = 0;
  [canvas.width, canvas.height] = [Math.round(width * density), Math.round(height * density)];
  pen.setTransform(density, 0, 0, density, 0, 0);
  return { pen, width, height };
}
