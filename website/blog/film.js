// @ts-check
// A post's film, drawn on its page by its own code (website/blog/<slug>/film.js): no video. It plays once when half of it is in view, waits
// while none is, and stands on its last picture. A press stops it, plays it on, or plays it again. For somebody who
// asked for less motion it stands on its last picture until pressed. Its still, in the page's HTML, stands there until
// the film can be drawn, and stays where it can't: no WebGL in Lockdown Mode, a connection that fails. A film that has a
// sound is silent until its second button is pressed.
import { served } from "/blog/served.js";

/**
 * @param {HTMLElement} figure its still, and the button over it
 * @param {() => Promise<{ film: (c: CanvasRenderingContext2D, read: (id: string) => Promise<number[]>) => Promise<{ seconds: number, draw: (t: number) => void, sound?: (rate: number) => Promise<Float32Array<ArrayBuffer>[]> } | null> }>} load its code (null: this device can't draw it)
 */
export function film(figure, load) {
  const img = /** @type {HTMLImageElement} */ (figure.querySelector("img")), tall = Number(img.getAttribute("height")) / Number(img.getAttribute("width")); // (the film has its still's shape)
  const canvas = Object.assign(document.createElement("canvas"), { width: 1080, height: Math.round(1080 * tall), ariaHidden: "true" }), button = /** @type {HTMLButtonElement} */ (figure.querySelector("button"));
  const near = new IntersectionObserver(async (seen) => {
    if (!seen.some((s) => s.isIntersecting)) return;
    near.disconnect();
    // (Its series are the chart's, read once for both.)
    const made = await load().then((m) => m.film(/** @type {CanvasRenderingContext2D} */ (canvas.getContext("2d", { alpha: false })), async (id) => (await served(id, 0)).data));
    if (!made) return;
    const { seconds, draw, sound } = made;
    let plays = !matchMedia("(prefers-reduced-motion: reduce)").matches, t = plays ? 0 : seconds, inView = false, last = 0, frame = 0;
    /** Its sound, once asked for: heard while the film plays, from where the film is; from then on the film goes by its clock. @type {{ context: AudioContext, sides: AudioBuffer, on: boolean, now?: { source: AudioBufferSourceNode, from: number } } | undefined} */ let heard;
    const hear = () => {
      if (!heard) return;
      const { context, sides, on, now } = heard, wanted = on && plays && inView && !document.hidden && context.state === "running";
      if (now && !wanted) now.source.stop(), (heard.now = undefined);
      if (!wanted || now) return;
      // (Asked for in the middle, it comes up softly, never in the middle of a bang. What is heard now left the clock a little earlier, headphones' delay included.)
      const source = new AudioBufferSourceNode(context, { buffer: sides }), level = new GainNode(context, { gain: 0 }), at = context.currentTime;
      level.gain.setValueAtTime(0, at), level.gain.linearRampToValueAtTime(1, at + Math.min(0.4, t));
      source.connect(level).connect(context.destination), source.start(at, t), (heard.now = { source, from: at - t + (context.outputLatency || 0) });
    };
    const show = () => {
      draw(t), figure.toggleAttribute("data-plays", plays && inView), button.setAttribute("aria-label", plays && inView ? "Stop the film" : "Play the film"), hear();
    };
    const step = (/** @type {number} */ now) => {
      // (A page that was asleep goes on where it was; a frame's clock may be a little behind the one the film began by.)
      (t = Math.min(seconds, heard?.now ? Math.max(t, heard.context.currentTime - heard.now.from) : t + Math.max(0, Math.min(now - last, 100)) / 1000)), (last = now), (plays &&= t < seconds), show(), next();
    };
    const next = () => (frame = plays && inView ? requestAnimationFrame(step) : 0);
    const go = () => { if (!frame) (last = performance.now()), next(); };
    new ResizeObserver(() => {
      const wide = Math.round(canvas.clientWidth * devicePixelRatio);
      if (wide && wide !== canvas.width) (canvas.width = wide), (canvas.height = Math.round(wide * tall)), show();
    }).observe(canvas);
    new IntersectionObserver((seen) => {
      const at = /** @type {IntersectionObserverEntry} */ (seen.at(-1));
      (inView = at.intersectionRatio >= 0.5 || (inView && at.isIntersecting)), show(), go();
    }, { threshold: [0, 0.5] }).observe(canvas);
    button.addEventListener("click", () => ((plays = !(plays && inView)), (inView = true), plays && t === seconds && (t = 0), show(), go()));
    if (sound && "AudioContext" in window) {
      const speaker = Object.assign(document.createElement("button"), { type: "button", className: "sound", ariaLabel: "Sound", ariaPressed: "false" });
      speaker.innerHTML = '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 9v6h4l5 4.5v-15L8 9z"/><path class="on" d="M16 8.5a5 5 0 0 1 0 7M18.5 6a8.5 8.5 0 0 1 0 12"/><path class="off" d="m16.5 9.5 5 5m0-5-5 5"/></svg>';
      // (Asked for beside a film that stands still, it plays it.)
      /** @type {Promise<void> | undefined} */ let made;
      const make = async () => {
        // (An iPhone switched to silent plays only what counts as playback.)
        if ("audioSession" in navigator) /** @type {any} */ (navigator.audioSession).type = "playback";
        const context = new AudioContext(), both = await sound(context.sampleRate), sides = new AudioBuffer({ length: both[0].length, numberOfChannels: 2, sampleRate: context.sampleRate });
        both.forEach((side, i) => sides.copyToChannel(side, i)), (heard = { context, sides, on: false });
      };
      speaker.addEventListener("click", async () => {
        const on = speaker.ariaPressed !== "true";
        speaker.ariaPressed = String(on);
        if (on && !(plays && inView)) button.click();
        await (made ??= make()).catch((e) => (reportError(e), speaker.remove()));
        if (heard) (heard.on = speaker.ariaPressed === "true"), show();
      });
      document.addEventListener("visibilitychange", hear), button.after(speaker);
    }
    show(), button.before(canvas), (button.hidden = false);
  }, { rootMargin: "50% 0px" });
  near.observe(figure);
}
