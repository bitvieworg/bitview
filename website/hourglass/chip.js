// @ts-check
// The graphics chip, or nothing: Lockdown Mode, Mullvad Browser and old machines have none for a page, and get the film.

/** Set by the scripts that film the glass and take its pictures, before the page loads: how to stand and light it, as a query. */
export const ask = new URLSearchParams(/** @type {any} */ (globalThis).hourglassAsk);
const adapter = ask.has("film") ? null : await navigator.gpu?.requestAdapter({ powerPreference: "high-performance" }).catch(() => null);
export const gpu = (await adapter?.requestDevice().catch(() => null)) ?? null;
