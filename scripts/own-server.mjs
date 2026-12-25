// How the scripts that count a page's written-in figures read a Bitview of our own: this machine's, or SERVER's.
const SERVER = process.env.SERVER ?? "http://127.0.0.1:3110";
/** An answer's JSON, or its text; asked again when it fails, `tries` times in all. @param {string} path @param {number} [tries] @returns {Promise<any>} */
export async function get(path, tries = 5) {
  try {
    const r = await fetch(SERVER + path);
    if (!r.ok) throw new Error(`${path}: ${r.status}`);
    return r.headers.get("content-type")?.includes("json") ? await r.json() : (await r.text()).trim();
  } catch (error) {
    if (!--tries) throw error;
    await Bun.sleep(300);
    return get(path, tries);
  }
}
