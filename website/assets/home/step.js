// @ts-check
// Which of Gain and loss's five pictures a day gets: hill and crater are drawn for a gain of 5, 1.6, 1, 1/1.6 and 1/5 times the loss, and a day takes the nearest.
/** From how many times the loss a gain gets its picture: halfway, as a proportion, to the one below. @type {[string, number][]} */
const FROM = [["gain-far", 2.83], ["gain", 1.265], ["even", 0.79], ["loss", 0.354], ["loss-far", 0]];
/** @param {number} gain @param {number} loss */
export const step = (gain, loss) => /** @type {[string, number]} */ (FROM.find(([, from]) => gain >= from * loss))[0];
