// @ts-check
// Sound, only ever begun by a press.

/** Lockdown Mode has none: then no button offers it. */
export const audible = "AudioContext" in window;
/** What's open, and whether it has to be heard now. @type {Map<AudioContext, boolean>} */ const open = new Map();
/** An iPhone switched to silent plays only what counts as playback, and playback stops another app's music. So what is to be heard now counts as that, for as long as it's open; a bell that waits is ambient, and the music goes on. */
const tell = () => { if ("audioSession" in navigator) /** @type {any} */ (navigator.audioSession).type = [...open.values()].includes(true) ? "playback" : open.size ? "ambient" : "auto"; };
export function start(/** @type {boolean} */ heard) { const sound = new AudioContext(); open.set(sound, heard); tell(); return sound; }
export function hear(/** @type {AudioContext} */ sound) { open.set(sound, true); tell(); }
export function end(/** @type {AudioContext} */ sound) { open.delete(sound); sound.close(); tell(); }
