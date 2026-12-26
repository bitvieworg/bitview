// @ts-check
// Draws the grounds the page asks for off its thread, one after another, so a picture that comes near costs no frame.

import { Ground } from "./ground.js";

onmessage = (/** @type {MessageEvent<import("./ground.js").Asked>} */ { data }) => {
  const picture = Ground.drawn(data);
  postMessage(picture, { transfer: [picture] });
};
