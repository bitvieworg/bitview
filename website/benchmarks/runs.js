// The rules the page and scripts/benches.mjs share: which runs count, which one is drawn, how a curve is cut to the
// page's points and where indexing reached a height (the script on whole recordings, the page on the baked curves; the
// script alone also reads `lastIndexed`). The script reads benches/ and bakes what the page shows into data.js.

const POINTS = 400;
/** Rust's order (by bytes). */
export const order = (a, b) => (a < b ? -1 : a > b ? 1 : 0);
/** A full sync: a whole sync not left out. Only these are held to each other. */
export const isFull = (r) => !r.left_out;
/** The full syncs `run` is held to: its machine's (`runs`), of its profile. */
export const poolOf = (runs, run) => runs.filter((r) => isFull(r) && r.profile === run.profile);
/** The run a machine opens on, and the only ones whose curves are baked: its latest full sync, else its latest run. */
export const shown = (runs) => runs.findLast(isFull) ?? runs.at(-1);

/** As Rust rounds: half away from zero. */
export const round = (v, digits) => (Math.sign(v) * Math.round(Math.abs(v) * 10 ** digits)) / 10 ** digits;
function lowerBound(values, value, end = values.length) {
  let lo = 0, hi = end;
  while (lo < hi) {
    const mid = (lo + hi) >>> 1;
    if (values[mid] < value) lo = mid + 1;
    else hi = mid;
  }
  return lo;
}
/** Linear estimates between recorded samples; never extrapolate. */
function boundary(keys, values, value, end = keys.length) {
  const i = lowerBound(keys, value, end);
  if (i === end || (i === 0 && keys[i] !== value)) return null;
  if (keys[i] === value) return values[i];
  return values[i - 1] + (values[i] - values[i - 1]) * (value - keys[i - 1]) / (keys[i] - keys[i - 1]);
}
/** A series cut to at most POINTS [seconds, value] pairs, through `end` seconds when given. */
export function thin(series, end = null) {
  const { times, values } = series;
  let length = Math.min(times.length, values.length), last;
  if (end != null) {
    last = boundary(times, values, end, length);
    if (last == null) return [];
    length = lowerBound(times, end, length) + 1;
  }
  const count = Math.min(length, POINTS);
  return Array.from({ length: count }, (_, k) => {
    const i = length <= POINTS ? k : Math.floor((k * (length - 1) + (POINTS - 1) / 2) / (POINTS - 1));
    return i === length - 1 && end != null ? [round(end, 1), last] : [round(times[i], 1), values[i]];
  });
}
/** How many height samples initial indexing took; later catch-up includes compute work. */
const indexingCount = (height, indexingEnd_s) => lowerBound(height.times, indexingEnd_s);
/** When initial indexing reached `height`, in seconds; null past what it indexed. */
export const reached = (heights, indexingEnd_s, height) => boundary(heights.values, heights.times, height, indexingCount(heights, indexingEnd_s));
/** The run's indexed height series (`samples.height`): the whole recording in the script, the baked curve on the page. */
export const indexedAt = (run, height) => reached(run.samples.height, run.indexingEnd_s, height);
/** The height initial indexing reached by `indexingEnd_s`. */
export const lastIndexed = (heights, indexingEnd_s) => heights.values[indexingCount(heights, indexingEnd_s) - 1];
