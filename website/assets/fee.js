// @ts-check
// What sending costs right now: one figure for every page that says it.
import { ceilRate } from "/modules/fee-rate/index.js";

/** A usual payment, in virtual bytes: one coin in, two out, at the commonest kind of address. */
export const USUAL = 141;

/** The fee of a usual payment that should be in the next block, in bitcoin, at the rate the server recommends. @param {{ fastestFee: number }} fees from /api/v1/fees/precise */
export const usualFee = ({ fastestFee }) => Math.ceil(ceilRate(fastestFee) * USUAL - 1e-9) / 1e8;
