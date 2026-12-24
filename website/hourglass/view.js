// @ts-check
// How much of the room the eye takes in, in bulb radii, half its height: the live glass's camera and the film share it.
import { HALF, WIDE } from "./shape.js";

export const FULL_VIEW = 2.8, FIELD = 1.16; // the film takes in this much more, for the glass lying down and its shadow
/** A glass lying across a narrow screen is held a little further off. @param {number} across the screen's width over its height @param {number} lean radians from upright */
export function viewReach(across, lean) {
  const over = HALF * Math.abs(Math.sin(lean)) + WIDE * Math.abs(Math.cos(lean));
  return (FULL_VIEW ** 8 + ((over * 1.08) / across) ** 8) ** (1 / 8);
}
