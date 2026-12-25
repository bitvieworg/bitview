// @ts-check
/** The one table of the Catalog's colours. A subject's goes with it everywhere: the front, its folder, its numbers' charts, its picture, the search, and Studio where one opens a number there.
 * Of each, three shades, by which a folder tells its numbers apart, then the rims these have on white: a fill lighter than 3 to 1 against it (yellow, orange, red) gets its edge from a deeper one of the same hue. On black every fill stands by itself.
 * @type {Record<string, [fills: string[], rims: string[]]>} */
const TONES = {
  price: [["#ffb547", "#eba22e", "#d68f06"], ["#c88301", "#c88301", "#c88301"]],
  coins: [["#ff8b2b", "#ea7801", "#cf6a04"], ["#e67106", "#e67106", "#cf6a04"]],
  fees: [["#ff6547", "#e95133", "#d43b1d"], ["#fb5c3d", "#e95133", "#d43b1d"]],
  transactions: [["#f0508a", "#da3b78", "#c52267"], ["#f0508a", "#da3b78", "#c52267"]],
  addresses: [["#c257d8", "#ae43c4", "#9b2eb0"], ["#c257d8", "#ae43c4", "#9b2eb0"]],
  mining: [["#8f70ff", "#7e5dea", "#6d49d5"], ["#8f70ff", "#7e5dea", "#6d49d5"]],
  holders: [["#4b93ff", "#3880ea", "#256dd6"], ["#4b93ff", "#3880ea", "#256dd6"]],
};
/** The two properties everything drawn takes its colour from. @param {string} slug a subject's @param {number} [shade] any whole number: they take turns */
export const toneOf = (slug, shade = 0) => { const [fills, rims] = TONES[slug], fill = fills[shade % 3]; return `--line:${fill};--rim:light-dark(${rims[shade % 3]},${fill})`; };
/** The same as one colour, for a line on Studio's ground. @param {string} slug @param {number} shade */
export const lineOn = (slug, shade) => TONES[slug][matchMedia("(prefers-color-scheme: dark)").matches ? 0 : 1][shade % 3];
