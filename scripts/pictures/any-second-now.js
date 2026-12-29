// @ts-check
// Home's pictures of Any second now, drawn by the page's own code: its sun with no ray yet, and, alone and square, the same with all sixty. Home shows of the second as many as there are minutes (home.css, .rays). home.mjs opens this in a browser, by day and by night, and writes what it draws.
import { sun } from "/any-second-now/sun.js";

const ROOM = 1.12; // how much more than the sun its canvas has, for the light at the rays' ends

/** @param {{ width: number, height: number, sharp: number, night: boolean, ground: string, sun: number[], rays: number }} of `sun`: where it stands and how large, as SUN says it (home-rows.mjs)
 * @returns {HTMLCanvasElement} */
export default function drawing({ width, height, sharp, night, ground, sun: [x, y, radius, begin], rays }) {
  const [canvas, clear] = [0, 1].map(() => Object.assign(document.createElement("canvas"), { width: width * sharp, height: height * sharp }));
  const [c, g] = [canvas, clear].map((it) => /** @type {CanvasRenderingContext2D} */ (it.getContext("2d"))), size = 2 * radius * width * ROOM;
  // (Its light adds up on nothing, as on the page's own canvas, and only then lies on the ground.)
  g.setTransform(sharp, 0, 0, sharp, x * width * sharp, y * height * sharp);
  sun(size, size, sharp, 1 / ROOM, ground, night, begin).draw(g, Math.max(1, rays), 1, 0, 0, rays);
  c.fillStyle = ground; c.fillRect(0, 0, canvas.width, canvas.height); c.drawImage(clear, 0, 0);
  return canvas;
}
