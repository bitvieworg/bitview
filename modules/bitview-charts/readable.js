/** Whether the page can read its own drawing back. Some browsers give noise instead unless the site's allowed (a privacy
 * setting, as Mullvad's and Tor's): asked each time, allowed since, it's given. (A file of its own, for the moment a
 * picture is asked for: no chart needs it to draw.) */
export function canvasReadable() {
  try {
    // Many pixels of many colors, as a chart's are: a randomizer spares a single pixel and a plain color.
    const size = 16, context = /** @type {CanvasRenderingContext2D} */ (Object.assign(document.createElement("canvas"), { width: size, height: size }).getContext("2d", { willReadFrequently: true }));
    for (let x = 0; x < size; x++) for (let y = 0; y < size; y++) {
      context.fillStyle = `rgb(${x * 16} ${y * 16} ${(x * 7 + y * 11) % 256})`;
      context.fillRect(x, y, 1, 1);
    }
    const data = context.getImageData(0, 0, size, size).data;
    for (let x = 0; x < size; x++) for (let y = 0; y < size; y++) {
      const at = (y * size + x) * 4;
      if (data[at] !== x * 16 || data[at + 1] !== y * 16 || data[at + 2] !== (x * 7 + y * 11) % 256) return false;
    }
    return true;
  } catch {
    return false;
  }
}
