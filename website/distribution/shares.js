// @ts-check
// How a share is rounded and written. Home's line reads it too, so that both say the same number.

/** A share in words: what it truly is, rounded once, or the `n` percent it has among pieces that add up. @param {number} value @param {number} whole @param {number} [n] */
export const percent = (value, whole, n = whole ? Math.round(value / whole * 100) : 0) => value && !n ? "<1%" : value < whole * (1 - 1e-9) && n === 100 ? ">99%" : `${n}%`;

/** Values as whole percents that add up to a hundred. @param {number[]} values @param {number} whole */
export function shares(values, whole) {
  const exact = values.map((v) => whole ? v / whole * 100 : 0), floors = exact.map(Math.floor), over = whole ? 100 - floors.reduce((a, b) => a + b, 0) : 0;
  exact.map((x, j) => [x - floors[j], j]).sort((a, b) => b[0] - a[0]).slice(0, over).forEach(([, j]) => floors[j]++); return floors;
}
