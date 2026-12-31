// @ts-check
// The series the blog's charts and films read, apart from both: a post that only has a film reads no chart code.
import { json } from "/assets/read.js";
import { lessOf } from "/blog/format.js";

const cache = new Map();
/**
 * A served series by day from a day on (a date, or 0 for the chain's start), once each.
 * @param {string} id @param {string | number} from @returns {Promise<{ start: number, end: number, data: any[] }>}
 */
export const served = (id, from) => lessOf(id, (one) => {
  const path = `/api/series/${one}/day1?start=${from}`;
  return cache.get(path) ?? cache.set(path, json(path)).get(path);
});
